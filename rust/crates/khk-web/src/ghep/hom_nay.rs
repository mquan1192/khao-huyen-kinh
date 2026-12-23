//! "Hôm nay theo KHK" (`GET /api/hom-nay`), như `hom_nay.py`: can chi, tiết khí, bàn Kỳ Môn và quẻ
//! Mai Hoa của canh giờ hiện tại. Không có dữ liệu cá nhân. Kết quả giữ theo canh giờ; có thể đọc
//! từ tệp tính sẵn (`KHK_HOM_NAY_FILE`) nếu đúng canh giờ.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use khk_lich::am_lich;
use khk_lich::thoi_gian::{Moc, US_PER_DAY, US_PER_SEC};
use serde_json::{Map, Value, json};

use super::han_viet as v;
use super::py::{dung, iso, py_str};
use super::xem_ngay::{CHI, CHI_VI, year_ganzhi};
use super::{Chay, chuoi};
use crate::api::{ApiError, Loi};

const SCHEMA: &str = "KHK_HOM_NAY_V1";
const UTC_OFFSET: f64 = 7.0;
const LATE_ZI: &str = "next_day";
const US_PER_HOUR: i64 = 3600 * US_PER_SEC;

/// Canh giờ: (ngày, chỉ số chi); giờ 23 tính sang ngày mới.
fn slot_of(t: Moc) -> (String, i64) {
    let ngay = if t.gio() == 23 {
        t.ngay().cong(1)
    } else {
        t.ngay()
    };
    (iso(ngay), i64::from(t.gio().div_ceil(2) % 12))
}

fn slot_window(t: Moc) -> (Moc, Moc) {
    let start_hour = i64::from(t.gio().div_ceil(2) % 12) * 2 - 1;
    let dau_ngay = Moc::tu_micro(t.micro().div_euclid(US_PER_DAY) * US_PER_DAY);
    let start = if start_hour < 0 {
        let goc = if t.gio() == 23 {
            dau_ngay
        } else {
            dau_ngay.cong_micro(-US_PER_DAY)
        };
        goc.cong_micro(23 * US_PER_HOUR)
    } else {
        dau_ngay.cong_micro(start_hour * US_PER_HOUR)
    };
    (start, start.cong_micro(2 * US_PER_HOUR))
}

fn ok_hay_loi(r: Map<String, Value>, what: &str) -> Result<Map<String, Value>, ApiError> {
    if dung(r.get("ok")) {
        return Ok(r);
    }
    let msg = match r.get("error") {
        Some(Value::Object(e)) => e.get("message").map_or_else(|| "lỗi".to_owned(), py_str),
        // `r.get('error', {})`: khóa có mà không phải dict thì `.get` lỗi; engine không trả như vậy.
        _ => "lỗi".to_owned(),
    };
    Err(ApiError::new(
        500,
        "HOM_NAY_FAILED",
        format!("{what}: {msg}"),
    ))
}

/// Đọc `YYYY-MM-DD HH:MM:SS` thành mốc.
fn doc_moc(s: &str) -> Option<Moc> {
    let so = |a: usize, b: usize| s.get(a..b)?.parse::<u32>().ok();
    Moc::tu_ngay_gio(
        i32::try_from(so(0, 4)?).ok()?,
        so(5, 7)?,
        so(8, 10)?,
        so(11, 13)?,
        so(14, 16)?,
        so(17, 19)?,
    )
}

fn terms_around(t: Moc, run: Chay) -> Result<(Value, Value), Loi> {
    let mut terms: Vec<Value> = Vec::new();
    let nam = i64::from(t.ngay().nam);
    for y in [nam - 1, nam, nam + 1] {
        let r = ok_hay_loi(
            run.json(
                "lich",
                &json!({"action": "terms", "year": y, "utc_offset": UTC_OFFSET}),
            )?,
            "tiết khí",
        )?;
        if let Some(Value::Array(a)) = r.get("terms") {
            terms.extend(a.iter().cloned());
        }
    }
    terms.sort_by(|a, b| chuoi(&a["local"]).cmp(chuoi(&b["local"])));
    let stamp = t.ngay_gio_giay();
    let prev = terms
        .iter()
        .rfind(|x| chuoi(&x["local"]) <= stamp.as_str())
        .cloned();
    let nxt = terms
        .iter()
        .find(|x| chuoi(&x["local"]) > stamp.as_str())
        .cloned();
    match (prev, nxt) {
        (Some(p), Some(n)) => Ok((p, n)),
        _ => Err(Loi::NoiBo("IndexError")),
    }
}

/// Ngày âm lịch Việt (UTC+7) của ngày dương `iso`, kèm tên năm âm lịch.
fn lunar_of(ngay: &str) -> Value {
    let so = |a: usize, b: usize| ngay.get(a..b).and_then(|x| x.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d)) = (so(0, 4), so(5, 7), so(8, 10)) else {
        return Value::Null;
    };
    let Ok(ld) = am_lich::solar_to_lunar(d, m, y) else {
        return Value::Null;
    };
    let gz = year_ganzhi(ld.year);
    json!({"day": ld.day, "month": ld.month, "is_leap": ld.is_leap, "year": ld.year,
           "year_ganzhi": gz, "year_vi": v::read(&gz)})
}

#[expect(
    clippy::cast_precision_loss,
    reason = "hiệu thời gian tính bằng giây nhỏ hơn 2^53, đổi chính xác như timedelta.total_seconds()"
)]
fn giay(a: Moc, b: Moc) -> f64 {
    (a.micro() - b.micro()) as f64 / 1e6
}

fn py_round(x: f64, n: usize) -> f64 {
    khk_bat_tu::py_round(x, n)
}

/// Khóa giữ lời báo trong `mai_hoa` khi không lập được quẻ của canh giờ.
const KHOA_LOI: &str = "loi";

/// Phần quẻ Mai Hoa của canh giờ, rút từ kết quả của môn.
fn tom_mai_hoa(mh: &Map<String, Value>) -> Value {
    let rel: Map<String, Value> = match mh.get("relations") {
        Some(Value::Object(o)) => o
            .iter()
            .filter(|(_, x)| x.is_object())
            .map(|(k, x)| {
                (
                    k.clone(),
                    x.get("relation_vi").cloned().unwrap_or(Value::Null),
                )
            })
            .collect(),
        _ => Map::new(),
    };
    let season_vi = mh
        .get("season")
        .and_then(|s| s.get("season_vi"))
        .cloned()
        .unwrap_or(Value::Null);
    let tom = |x: &Value| json!({"vi": x["vi"], "han": x["han"], "element_vi": x["element_vi"]});
    json!({
        "main": {"han": mh["main"]["name"], "vi": mh["main"]["name_vi"], "bits": mh["main"]["bits"]},
        "changed": {"han": mh["changed"]["name"], "vi": mh["changed"]["name_vi"], "bits": mh["changed"]["bits"]},
        "mutual": mh["mutual"]["name"], "moving_line": mh["moving_line"],
        "body": tom(&mh["body"]),
        "use": tom(&mh["use"]),
        "relations_vi": rel,
        "season_vi": season_vi,
    })
}

/// Lời báo khi không lập được quẻ Mai Hoa: `/api/hom-nay` trả lỗi như trước (tháng nhuận).
///
/// # Errors
///
/// `HOM_NAY_FAILED` (500).
pub(crate) fn can_du_mon(v: &Value) -> Result<(), ApiError> {
    match v["mai_hoa"][KHOA_LOI].as_str() {
        Some(loi) => Err(ApiError::new(500, "HOM_NAY_FAILED", loi)),
        None => Ok(()),
    }
}

/// `build(t)` của `hom_nay.py`; `t` là giờ Việt Nam, đã bỏ giây.
///
/// # Errors
///
/// `HOM_NAY_FAILED` (500) khi một môn không tính được; lỗi nội bộ khi kết quả thiếu trường.
pub(crate) fn build(t: Moc, run: Chay) -> Result<Value, Loi> {
    let stamp = t.ngay_gio_phut();
    let lich = ok_hay_loi(
        run.json(
            "lich",
            &json!({"action": "pillars", "birth_time": stamp, "utc_offset": UTC_OFFSET,
                    "late_zi_rule": LATE_ZI}),
        )?,
        "tứ trụ",
    )?;
    let pillars = lich
        .get("pillars")
        .and_then(Value::as_object)
        .ok_or(Loi::NoiBo("KeyError"))?;
    let (prev, nxt) = terms_around(t, run)?;
    let p0 = doc_moc(chuoi(&prev["local"])).ok_or(Loi::NoiBo("ValueError"))?;
    let p1 = doc_moc(chuoi(&nxt["local"])).ok_or(Loi::NoiBo("ValueError"))?;
    let qimen = ok_hay_loi(
        run.json(
            "tam-thuc",
            &json!({"system": "qimen", "time": stamp, "utc_offset": UTC_OFFSET,
                    "late_zi_rule": LATE_ZI}),
        )?,
        "Kỳ Môn",
    )?;
    // Tháng nhuận Mai Hoa không lập được quẻ (sách không nói số tháng): giữ các phần khác để trang
    // chủ vẫn mở, ghi lời báo cho `/api/hom-nay`.
    let mai_hoa = match ok_hay_loi(
        run.json(
            "mai-hoa",
            &json!({"question": "Quẻ của canh giờ", "method": "time", "cast_time": stamp,
                    "utc_offset": UTC_OFFSET, "late_zi_rule": LATE_ZI}),
        )?,
        "Mai Hoa",
    ) {
        Ok(mh) => tom_mai_hoa(&mh),
        Err(e) => json!({ KHOA_LOI: e.message }),
    };
    let (day, idx) = slot_of(t);
    let (start, end) = slot_window(t);
    let i = usize::try_from(idx).unwrap_or(0);
    let ganzhi: Map<String, Value> = pillars
        .iter()
        .map(|(k, x)| (k.clone(), json!({"han": x["han"], "vi": x["vi"]})))
        .collect();
    let palaces: Vec<Value> = match qimen.get("palaces") {
        Some(Value::Array(a)) => a
            .iter()
            .map(|p| {
                json!({"palace": p["palace"], "palace_vi": p["palace_vi"],
                       "door_vi": p.get("door_vi").cloned().unwrap_or(Value::Null),
                       "stars_vi": p.get("stars_vi").cloned().unwrap_or_else(|| json!([])),
                       "spirit_vi": p.get("spirit_vi").cloned().unwrap_or(Value::Null)})
            })
            .collect(),
        _ => return Err(Loi::NoiBo("KeyError")),
    };
    Ok(json!({
        "ok": true, "schema": SCHEMA,
        "slot": {"date": day, "index": idx, "branch": CHI[i], "branch_vi": CHI_VI[i],
                 "start": start.ngay_gio_phut(), "end": end.ngay_gio_phut()},
        "computed_at": stamp, "utc_offset": UTC_OFFSET, "late_zi_rule": LATE_ZI,
        "ganzhi": ganzhi,
        "lunar": lunar_of(&day),
        "solar_term": {
            "current": {"han": prev["han"], "vi": prev["vi"], "since": &chuoi(&prev["local"])[..16]},
            "next": {"han": nxt["han"], "vi": nxt["vi"], "at": &chuoi(&nxt["local"])[..16],
                     "days_left": py_round(giay(p1, t) / 86400.0, 1)},
            "progress": py_round(giay(t, p0) / giay(p1, p0), 3),
        },
        "qimen": {
            "summary_vi": qimen["summary_vi"], "dun_vi": qimen["dun_vi"], "ju": qimen["ju"],
            "yuan_vi": qimen["yuan_vi"], "zhifu_vi": qimen["zhifu"]["vi"], "zhishi_vi": qimen["zhishi"]["vi"],
            "palaces": palaces,
        },
        "mai_hoa": mai_hoa,
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": false, "personal_data": false,
                       "note": "Trang chỉ lập bảng theo sách cho giờ hiện tại, không nói tốt hay xấu."},
    }))
}

/// `(ngày, chỉ số)` của canh giờ trong tệp khớp `khoa` (phép so `==` của Python).
fn khop_slot(s: &Map<String, Value>, khoa: &(String, i64)) -> bool {
    let ngay_khop = s.get("date").and_then(Value::as_str) == Some(khoa.0.as_str());
    let chi_so_khop = match s.get("index") {
        Some(Value::Number(n)) => {
            n.as_i64() == Some(khoa.1)
                || (n.is_f64()
                    && n.as_f64().is_some_and(|f| {
                        #[expect(clippy::cast_precision_loss, reason = "chỉ số 0..12")]
                        let k = khoa.1 as f64;
                        #[expect(clippy::float_cmp, reason = "so bằng đúng như `==` của Python")]
                        let bang = f == k;
                        bang
                    }))
        }
        Some(Value::Bool(b)) => i64::from(*b) == khoa.1,
        _ => false,
    };
    ngay_khop && chi_so_khop
}

/// Bộ nhớ theo canh giờ (`Cache` của `hom_nay.py`).
#[derive(Debug)]
pub(crate) struct BoNho {
    tep: Option<PathBuf>,
    muc: Mutex<Option<((String, i64), Value)>>,
}

impl BoNho {
    pub(crate) fn new(tep: Option<PathBuf>) -> Self {
        Self {
            tep,
            muc: Mutex::new(None),
        }
    }

    /// Đọc tệp tính sẵn; `Ok(None)` khi không đọc được hoặc không đúng canh giờ.
    fn tu_tep(&self, khoa: &(String, i64)) -> Result<Option<Value>, Loi> {
        let Some(tep) = &self.tep else {
            return Ok(None);
        };
        let Ok(bytes) = std::fs::read(tep) else {
            return Ok(None);
        };
        let Ok(text) = String::from_utf8(bytes) else {
            return Ok(None);
        };
        let Ok(data) = serde_json::from_str::<Value>(&text) else {
            return Ok(None);
        };
        let Value::Object(o) = &data else {
            // `data.get(...)` trên list, số, chuỗi: AttributeError.
            return Err(Loi::NoiBo("AttributeError"));
        };
        if !dung(o.get("ok")) {
            return Ok(None);
        }
        let s = match o.get("slot") {
            Some(x) if dung(Some(x)) => x,
            _ => return Ok(None),
        };
        let Value::Object(s) = s else {
            return Err(Loi::NoiBo("AttributeError"));
        };
        Ok(khop_slot(s, khoa).then_some(data))
    }

    /// Kết quả của canh giờ chứa `t` (giờ Việt Nam, đã bỏ giây).
    ///
    /// # Errors
    ///
    /// Như `build`.
    pub(crate) fn lay(&self, t: Moc, run: Chay) -> Result<Value, Loi> {
        let khoa = slot_of(t);
        let mut muc = self.muc.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((k, v)) = muc.as_ref()
            && *k == khoa
            && dung(Some(v))
        {
            return Ok(v.clone());
        }
        let v = match self.tu_tep(&khoa)? {
            Some(v) => v,
            None => build(t, run)?,
        };
        *muc = Some((khoa, v.clone()));
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use khk_lich::thoi_gian::Moc;

    use super::{slot_of, slot_window};

    #[test]
    fn canh_gio() {
        let t = Moc::tu_ngay_gio(2026, 12, 19, 23, 30, 0).unwrap();
        assert_eq!(slot_of(t), ("2026-12-20".to_owned(), 0));
        let (a, b) = slot_window(t);
        assert_eq!(a.ngay_gio_phut(), "2026-12-19 23:00");
        assert_eq!(b.ngay_gio_phut(), "2026-12-20 01:00");
        let t = Moc::tu_ngay_gio(2026, 12, 19, 0, 30, 0).unwrap();
        assert_eq!(slot_window(t).0.ngay_gio_phut(), "2026-12-18 23:00");
        let t = Moc::tu_ngay_gio(2026, 12, 19, 8, 5, 0).unwrap();
        assert_eq!(slot_of(t).1, 4);
        assert_eq!(slot_window(t).0.ngay_gio_phut(), "2026-12-19 07:00");
    }
}
