//! Nhật ký: đọc (`_journal`) và đặt cạnh vận hạn đang chạy (`_align`), không chấm điểm.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use khk_lich::am_lich::{AmLichError, solar_to_lunar};
use khk_lich::thoi_gian::{Ngay, micro_cua_gio};
use serde_json::{Map, Value, json};

use crate::{LoiSo, NguonLaSo, chuoi, la_ok, py};

/// Một dòng nhật ký đã đọc.
#[derive(Debug, Clone)]
pub(crate) struct Muc {
    ngay: Ngay,
    text: String,
    tags: Vec<String>,
}

/// `[str(t) for t in tags]`: chuỗi lặp theo từng ký tự, object theo khóa; số, bool thì Python sập.
fn the_gan(v: Option<&Value>) -> Result<Vec<String>, LoiSo> {
    if !py::dung(v) {
        return Ok(Vec::new());
    }
    match v {
        Some(Value::Array(a)) => Ok(a.iter().map(py::str_py).collect()),
        Some(Value::String(s)) => Ok(s.chars().map(String::from).collect()),
        Some(Value::Object(o)) => Ok(o.keys().cloned().collect()),
        _ => Err(LoiSo::Sap("tags: object is not iterable".into())),
    }
}

/// Đọc và xếp nhật ký theo ngày (`_journal`), đúng thứ tự kiểm từng dòng.
pub(crate) fn doc(p: &Map<String, Value>) -> Result<Vec<Muc>, LoiSo> {
    let raw = p.get("journal");
    if !py::dung(raw) {
        return Ok(Vec::new());
    }
    let Some(Value::Array(raw)) = raw else {
        return Err(LoiSo::co_ma(
            "JOURNAL_INVALID",
            "journal phải là danh sách {date, text, tags}",
            &[],
        ));
    };
    let mut out = Vec::with_capacity(raw.len());
    for (i, e) in raw.iter().enumerate() {
        let Some(e) = e.as_object().filter(|e| py::dung(e.get("text"))) else {
            return Err(LoiSo::co_ma(
                "JOURNAL_INVALID",
                format!("journal[{i}] cần date (YYYY-MM-DD) và text"),
                &[],
            ));
        };
        let ngay = e
            .get("date")
            .and_then(Value::as_str)
            .and_then(py::strptime_ngay);
        let Some(ngay) = ngay else {
            return Err(LoiSo::CoMa {
                code: "JOURNAL_DATE_INVALID".into(),
                message: format!("journal[{i}].date phải dạng YYYY-MM-DD (dương lịch)"),
                ask_user: vec![Value::String(format!(
                    "Sự kiện \"{}\" xảy ra ngày nào (dương lịch)? Nếu chỉ nhớ tháng, ghi ngày 15.",
                    py::str_opt(e.get("text"))
                ))],
            });
        };
        let tags = the_gan(e.get("tags"))?;
        out.push(Muc {
            ngay,
            text: py::str_opt(e.get("text")),
            tags,
        });
    }
    out.sort_by_key(|m| m.ngay);
    Ok(out)
}

/// Những gì đã lập xong, dùng chung cho mọi dòng nhật ký.
pub(crate) struct NguCanh<'a> {
    pub(crate) chart_in: &'a Map<String, Value>,
    pub(crate) bazi: Option<&'a Value>,
    pub(crate) bazi_in: &'a Map<String, Value>,
}

/// Kết quả đã tính theo năm: (`b` Bát Tự / `t` Tử Vi, năm).
pub(crate) type BoNho = HashMap<(char, i64), Value>;

/// Năm Bát Tự của một ngày: trước Lập Xuân (giờ địa phương) là năm trước (`_bazi_year`).
fn nam_bat_tu(d: Ngay, offset: f64) -> Result<i64, LoiSo> {
    let tiet =
        khk_lich::terms_in_year(i128::from(d.nam)).map_err(|e| LoiSo::GiaTri(e.to_string()))?;
    let lap_xuan = tiet
        .iter()
        .find(|t| t.longitude == 315)
        .ok_or_else(|| LoiSo::Sap(format!("không có Lập Xuân năm {}", d.nam)))?;
    let lech = micro_cua_gio(offset).ok_or_else(|| LoiSo::GiaTri("utc_offset".into()))?;
    let ngay_lx = lap_xuan.utc.cong_micro(lech).ngay();
    Ok(i64::from(d.nam) - i64::from(d < ngay_lx))
}

/// Đại vận đã bắt đầu tới ngày `d` (`_dayun_at`).
fn dai_van_tai(bazi: &Value, d: Ngay) -> Result<Option<&Value>, LoiSo> {
    let mut cur = None;
    for p in bazi["dayun"]["pillars"].as_array().into_iter().flatten() {
        let s: String = chuoi(&p["approx_start_local"]).chars().take(10).collect();
        let bat_dau = py::strptime_ngay(&s)
            .ok_or_else(|| LoiSo::GiaTri(format!("approx_start_local không đọc được: {s}")))?;
        if bat_dau <= d {
            cur = Some(p);
        }
    }
    Ok(cur)
}

fn voi_nam(m: &Map<String, Value>, nam: i64) -> Map<String, Value> {
    let mut m = m.clone();
    m.insert("query_year".into(), Value::from(nam));
    m
}

/// Một dòng nhật ký kèm vận hạn Bát Tự và Tử Vi đang chạy lúc đó (`_align`).
pub(crate) fn dat_canh(
    e: &Muc,
    nc: &NguCanh<'_>,
    bo_nho: &mut BoNho,
    nguon: &impl NguonLaSo,
) -> Result<Value, LoiSo> {
    let d = e.ngay;
    let mut row = Map::new();
    row.insert(
        "date".into(),
        Value::String(format!("{:04}-{:02}-{:02}", d.nam, d.thang, d.ngay)),
    );
    row.insert("text".into(), Value::String(e.text.clone()));
    row.insert("tags".into(), json!(e.tags));
    if let Some(bazi) = nc.bazi {
        let offset = bazi["normalized_input"]["utc_offset"]
            .as_f64()
            .ok_or_else(|| LoiSo::Sap("utc_offset".into()))?;
        let by = nam_bat_tu(d, offset)?;
        if let Entry::Vacant(o) = bo_nho.entry(('b', by)) {
            o.insert(nguon.bat_tu(&voi_nam(nc.bazi_in, by))?);
        }
        let r = &bo_nho[&('b', by)];
        let liunian = if la_ok(r) {
            Value::String(format!(
                "{} ({})",
                py::str_py(&r["liunian"]["ganzhi"]),
                py::str_py(&r["liunian"]["stem_ten_god"]["vi"])
            ))
        } else {
            Value::Null
        };
        let dayun = match dai_van_tai(bazi, d)? {
            Some(dy) => format!(
                "{} ({})",
                py::str_py(&dy["vi"]),
                py::str_py(&dy["stem_ten_god"]["vi"])
            ),
            None => "chưa vào đại vận đầu".into(),
        };
        row.insert("bat_tu".into(), json!({"liunian": liunian, "dayun": dayun}));
    }
    let ly = match solar_to_lunar(i64::from(d.ngay), i64::from(d.thang), i64::from(d.nam)) {
        Ok(am) => Some(am.year),
        Err(AmLichError::NgoaiPhamVi(_)) => None,
        Err(AmLichError::KhongTonTai(m)) => return Err(LoiSo::GiaTri(m)),
    };
    if let Some(ly) = ly {
        if let Entry::Vacant(o) = bo_nho.entry(('t', ly)) {
            o.insert(nguon.tu_vi(&voi_nam(nc.chart_in, ly))?);
        }
        let r = &bo_nho[&('t', ly)];
        if la_ok(r) && py::dung(r.get("horoscope")) {
            let h = &r["horoscope"];
            let dh = h.get("dai_han").filter(|v| py::dung(Some(v)));
            let dai_han = dh.map_or(Value::Null, |dh| {
                Value::String(format!(
                    "{} ({}–{} tuổi)",
                    py::str_opt(dh.get("palace_vi")),
                    py::str_opt(dh.get("age_start")),
                    py::str_opt(dh.get("age_end"))
                ))
            });
            let Some(tieu_han) = h["tieu_han"].as_object() else {
                return Err(LoiSo::Sap(
                    "'NoneType' object is not subscriptable (tieu_han)".into(),
                ));
            };
            row.insert(
                "tu_vi".into(),
                json!({
                    "lunar_year": format!("{ly} {}", py::str_py(&h["year_can_chi_vi"])),
                    "tuoi_mu": h["nominal_age_tuoi_mu"],
                    "dai_han": dai_han,
                    "tieu_han": tieu_han.get("palace_vi"),
                    "thai_tue": h["luu_nien"]["thai_tue_palace_vi"],
                }),
            );
        }
    }
    Ok(Value::Object(row))
}
