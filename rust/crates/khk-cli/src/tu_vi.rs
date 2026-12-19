//! `khk tu-vi`: cùng hợp đồng với `skills/khk-tu-vi/scripts/tuvi_cli.py`.
//!
//! Lỗi của môn này có thêm `schema` và `ask_user`, và JSON hỏng báo mã `INVALID_INPUT` (không phải
//! `INPUT_INVALID`), nên môn tự đọc chuỗi đầu vào và tự dựng JSON lỗi. Ca bản Python sập (ngoại lệ
//! chưa bắt) trả `INPUT_INVALID` như các môn khác.

use khk_tu_vi::{DauVao, GioTyMuon, GioiTinh, LoaiLich, Loi, LoiTuVi, SCHEMA, TuyChon, lap_la_so};
use serde_json::{Map, Value, json};

use crate::{CliError, KetQua, json_loi, py};

const HOI_NGAY_GIO: &str =
    "Anh/chị sinh ngày nào (ghi rõ dương lịch hay âm lịch), lúc mấy giờ mấy phút?";

/// `str.isspace()` của Python (thêm U+001C..U+001F so với Rust).
fn khoang_trang(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Giá trị đúng/sai theo `bool(x)` của Python.
fn dung(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

/// `str(raw.get(k, "")).strip().lower()`; giá trị không phải chuỗi không khớp tên nào nên trả rỗng.
fn chu_thuong(raw: &Map<String, Value>, k: &str) -> String {
    match raw.get(k) {
        Some(Value::String(s)) => s.trim_matches(khoang_trang).to_lowercase(),
        Some(_) => "\u{0}".into(),
        None => String::new(),
    }
}

/// Regex `^\s*(\d{4})-(\d{1,2})-(\d{1,2})[ T](\d{1,2}):(\d{2})\s*$` (chỉ nhận chữ số ASCII).
fn doc_ngay_gio(s: &str) -> Option<[i64; 5]> {
    // (ký tự đứng trước, số chữ số tối thiểu, tối đa) của năm, tháng, ngày, giờ, phút.
    const MAU: [(&[char], usize, usize); 5] = [
        (&[], 4, 4),
        (&['-'], 1, 2),
        (&['-'], 1, 2),
        (&[' ', 'T'], 1, 2),
        (&[':'], 2, 2),
    ];
    let c: Vec<char> = s.chars().collect();
    let mut i = c.iter().take_while(|&&ch| khoang_trang(ch)).count();
    let mut kq = [0_i64; 5];
    for (k, (truoc, it, nhieu)) in MAU.iter().enumerate() {
        if !truoc.is_empty() {
            if !c.get(i).is_some_and(|ch| truoc.contains(ch)) {
                return None;
            }
            i += 1;
        }
        let n = c[i..]
            .iter()
            .take(*nhieu)
            .take_while(|ch| ch.is_ascii_digit())
            .count();
        if n < *it {
            return None;
        }
        kq[k] = c[i..i + n].iter().collect::<String>().parse().ok()?;
        i += n;
    }
    c[i..].iter().all(|&ch| khoang_trang(ch)).then_some(kq)
}

fn loi(code: &'static str, message: impl Into<String>, ask_user: &[&'static str]) -> LoiTuVi {
    LoiTuVi::CoMa(Loi::new(code, message, ask_user))
}

fn sap(e: py::LoiDauVao) -> LoiTuVi {
    LoiTuVi::Sap(e.0)
}

fn ngay_duong_co_that(y: i64, m: i64, d: i64) -> bool {
    let (Ok(y), Ok(m)) = (i32::try_from(y), u32::try_from(m)) else {
        return false;
    };
    (1..=9999).contains(&y)
        && (1..=12).contains(&m)
        && d >= 1
        && d <= i64::from(khk_lich::thoi_gian::so_ngay_trong_thang(y, m))
}

fn co_bat_tat(raw: &Map<String, Value>, k: &str) -> Result<bool, LoiTuVi> {
    match raw.get(k) {
        None => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(loi(
            "INVALID_INPUT",
            format!("{k} phải là true hoặc false"),
            &[],
        )),
    }
}

/// `int(query_year)`; số thực quá lớn được kẹp lại (cùng dấu) vì chỉ dùng để so tuổi.
fn nam_xem(v: &Value) -> Result<i128, py::LoiDauVao> {
    if let Value::Number(n) = v
        && let Some(f) = n.as_f64().filter(|f| f.is_finite() && f.abs() > 1e30)
    {
        return Ok(if f > 0.0 {
            10_i128.pow(30)
        } else {
            -(10_i128.pow(30))
        });
    }
    py::int(v)
}

/// `late_zi_rule` khi sinh lúc 23 giờ (`late_zi not in {...}`; list, dict làm Python sập).
fn gio_ty_muon(raw: &Map<String, Value>) -> Result<GioTyMuon, LoiTuVi> {
    match raw.get("late_zi_rule") {
        Some(Value::String(s)) if s == "next_day" => Ok(GioTyMuon::SangHomSau),
        Some(Value::String(s)) if s == "same_day" => Ok(GioTyMuon::GiuNgay),
        Some(Value::Array(_) | Value::Object(_)) => Err(LoiTuVi::Sap("unhashable type".into())),
        _ => Err(loi(
            "LATE_ZI_RULE_REQUIRED",
            "sinh từ 23:00 tới 23:59: sách Tử Vi chưa nói rõ ngày mới bắt đầu lúc nào, nên cần chọn tính sang hôm sau (next_day) hoặc giữ ngày cũ (same_day)",
            &[
                "Sinh sau 23 giờ: anh/chị muốn tính sang ngày hôm sau (phổ biến) hay vẫn giữ ngày cũ? \
               Nếu đã quen dùng một phần mềm/thầy nào thì theo cách đó.",
            ],
        )),
    }
}

/// `_utc_offset`: mặc định 7; bool, chuỗi lạ, NaN, ngoài -12..=14 đều báo lỗi.
fn utc_offset(raw: &Map<String, Value>) -> Result<f64, LoiTuVi> {
    let off = match raw.get("utc_offset") {
        None | Some(Value::Null) => 7.0,
        Some(Value::Bool(_)) => f64::NAN,
        Some(v) => py::float(v).unwrap_or(f64::NAN),
    };
    if (-12.0..=14.0).contains(&off) {
        return Ok(off);
    }
    Err(loi(
        "UTC_OFFSET_INVALID",
        "múi giờ (utc_offset) phải là số từ -12 đến +14, ví dụ 7 cho giờ Việt Nam",
        &["Lúc sinh, nơi sinh dùng múi giờ UTC+ mấy? (Việt Nam hiện nay là 7)"],
    ))
}

/// `gender` qua `SEX_MAP`.
fn gioi_tinh(raw: &Map<String, Value>) -> Result<GioiTinh, LoiTuVi> {
    match chu_thuong(raw, "gender").as_str() {
        "nam" | "male" | "m" => Ok(GioiTinh::Nam),
        "nữ" | "nu" | "female" | "f" => Ok(GioiTinh::Nu),
        _ => Err(loi(
            "MISSING_GENDER",
            "thiếu giới tính (gender: nam/nữ); giới tính định chiều đại hạn",
            &["Giới tính khi sinh là nam hay nữ? (ảnh hưởng chiều đại hạn)"],
        )),
    }
}

/// `calendar_type`: `solar` hoặc `lunar`.
fn loai_lich(raw: &Map<String, Value>) -> Result<LoaiLich, LoiTuVi> {
    match chu_thuong(raw, "calendar_type").as_str() {
        "solar" => Ok(LoaiLich::Duong),
        "lunar" => Ok(LoaiLich::Am),
        _ => Err(loi(
            "MISSING_CALENDAR_TYPE",
            "calendar_type phải là 'solar' (dương lịch) hoặc 'lunar' (âm lịch)",
            &["Ngày sinh anh/chị đưa là dương lịch hay âm lịch?"],
        )),
    }
}

/// `normalize()` của bản Python: đúng thứ tự kiểm, đúng mã và lời báo.
fn chuan_hoa(raw: &Value) -> Result<DauVao, LoiTuVi> {
    let Value::Object(raw) = raw else {
        return Err(loi(
            "INVALID_INPUT",
            "đầu vào phải là một đối tượng JSON",
            &[],
        ));
    };
    if !dung(raw.get("birth_time")) {
        return Err(loi(
            "MISSING_BIRTH_TIME",
            "thiếu ngày giờ sinh (birth_time); không tự điền thay",
            &[
                "Ngày giờ sinh (dương lịch hoặc âm lịch) là gì? Nếu không nhớ chính xác giờ, cho em khoảng giờ.",
            ],
        ));
    }
    let gioi_tinh = gioi_tinh(raw)?;
    let lich = loai_lich(raw)?;
    let [y, mo, d, h, mi] = raw
        .get("birth_time")
        .and_then(Value::as_str)
        .and_then(doc_ngay_gio)
        .ok_or_else(|| {
            loi(
                "INVALID_BIRTH_TIME",
                "birth_time phải có dạng 'YYYY-MM-DD HH:MM' (giờ địa phương nơi sinh)",
                &[HOI_NGAY_GIO],
            )
        })?;
    if !(0..=23).contains(&h) || !(0..=59).contains(&mi) {
        return Err(loi(
            "INVALID_BIRTH_TIME",
            "giờ phải từ 0 đến 23, phút từ 0 đến 59",
            &[],
        ));
    }
    let thang_nhuan = dung(raw.get("is_leap_month"));
    if lich == LoaiLich::Duong && thang_nhuan {
        return Err(loi(
            "INVALID_INPUT",
            "is_leap_month (tháng nhuận) chỉ dùng khi nhập ngày âm lịch",
            &[],
        ));
    }
    if lich == LoaiLich::Duong && !ngay_duong_co_that(y, mo, d) {
        return Err(loi(
            "INVALID_BIRTH_TIME",
            format!("ngày dương lịch {d:02}/{mo:02}/{y:04} không có trong lịch"),
            &[
                "Anh/chị kiểm lại ngày sinh dương lịch giúp em (tháng 2 chỉ có 28 hoặc 29 ngày; \
               tháng 4, 6, 9, 11 có 30 ngày).",
            ],
        ));
    }
    let gio_ty_muon = if h == 23 {
        Some(gio_ty_muon(raw)?)
    } else {
        None
    };
    let utc_offset = utc_offset(raw)?;
    let nam_xem = match raw.get("query_year") {
        None | Some(Value::Null) => None,
        Some(v) => Some(nam_xem(v).map_err(|_| {
            loi(
                "INVALID_INPUT",
                "query_year (năm xem) phải là số nguyên, tính theo năm âm lịch",
                &[],
            )
        })?),
    };
    let sai_so = raw.get("birth_time_uncertainty_minutes");
    let sai_so_phut = if dung(sai_so) {
        let v = py::int(sai_so.unwrap_or(&Value::Null)).map_err(sap)?;
        i64::try_from(v).map_err(|_| LoiTuVi::Sap("số phút quá lớn".into()))?
    } else {
        0
    };
    let tuy_chon = TuyChon {
        phu_tinh_thu_cap: co_bat_tat(raw, "secondary_aux_profiles")?,
        sao_sach_viet: co_bat_tat(raw, "vn_stars")?,
    };
    Ok(DauVao {
        lich,
        nam: y,
        thang: mo,
        ngay: d,
        gio: h,
        phut: mi,
        thang_nhuan,
        gioi_tinh,
        gio_ty_muon,
        utc_offset,
        nam_xem,
        sai_so_phut,
        tuy_chon,
    })
}

fn json_loi_co_ma(l: &Loi) -> KetQua {
    json!({"ok": false, "schema": SCHEMA, "error": {"code": l.code, "message": l.message},
           "ask_user": l.ask_user})
}

/// Chạy một yêu cầu (chuỗi JSON); `Err` là JSON lỗi đầy đủ (mã thoát 2).
pub(crate) fn run(dau_vao: &str) -> Result<KetQua, KetQua> {
    let raw: Value = serde_json::from_str(dau_vao)
        .map_err(|e| json_loi_co_ma(&Loi::new("INVALID_INPUT", e.to_string(), &[])))?;
    chuan_hoa(&raw)
        .and_then(|n| lap_la_so(&n))
        .map_err(|e| match e {
            LoiTuVi::CoMa(l) => json_loi_co_ma(&l),
            LoiTuVi::Sap(m) => json_loi(&CliError::input(m)),
        })
}

/// `TV.run(dict)` của bản Python (Sổ vận mệnh gọi): lỗi có mã thành JSON `ok: false`; `Err` là
/// lời của ngoại lệ mà `run()` bản Python không bắt.
pub(crate) fn run_dict(raw: &Value) -> Result<KetQua, String> {
    match chuan_hoa(raw).and_then(|n| lap_la_so(&n)) {
        Ok(v) => Ok(v),
        Err(LoiTuVi::CoMa(l)) => Ok(json_loi_co_ma(&l)),
        Err(LoiTuVi::Sap(m)) => Err(m),
    }
}

#[cfg(test)]
mod tests {
    use super::{doc_ngay_gio, run};

    #[test]
    fn doc_ngay_gio_nhu_regex() {
        assert_eq!(
            doc_ngay_gio("1990-05-15 14:30"),
            Some([1990, 5, 15, 14, 30])
        );
        assert_eq!(doc_ngay_gio(" 1990-5-5T9:05\n"), Some([1990, 5, 5, 9, 5]));
        assert_eq!(
            doc_ngay_gio("\u{1c}1990-05-15 14:30"),
            Some([1990, 5, 15, 14, 30])
        );
        assert_eq!(doc_ngay_gio("1990-05-15 14:3"), None);
        assert_eq!(doc_ngay_gio("1990-05-15 14:305"), None);
        assert_eq!(doc_ngay_gio("19900-05-15 14:30"), None);
        assert_eq!(doc_ngay_gio("1990-05-15  14:30"), None);
    }

    #[test]
    fn loi_co_schema_va_ask_user() {
        let e = run(r#"{"birth_time": "1990-05-15 14:30", "calendar_type": "solar"}"#)
            .expect_err("thiếu giới tính");
        assert_eq!(e["error"]["code"], "MISSING_GENDER");
        assert_eq!(e["schema"], "KHK_TUVI_CLI_V1");
        assert_eq!(e["ask_user"].as_array().map(Vec::len), Some(1));
        let e = run("{").expect_err("JSON hỏng");
        assert_eq!(e["error"]["code"], "INVALID_INPUT");
    }

    #[test]
    fn la_so_mau() {
        let v = run(r#"{"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "query_year": 2026}"#)
            .expect("lập được");
        assert_eq!(v["ok"], true);
        assert_eq!(v["normalized_input"]["utc_offset"], 7.0);
        assert_eq!(v["horoscope"]["year_can_chi_vi"], "Bính Ngọ");
    }
}
