//! Vài hàm có sẵn của Python mà các API ghép dùng: `str()`, `date.fromisoformat`, `bool()`,
//! `format(x, "g")`.

use std::fmt::Write as _;

use khk_lich::thoi_gian::{Ngay, so_ngay};
use serde_json::Value;

use crate::api::repr_float;

/// `repr(s)` của một chuỗi Python (nháy đơn, trừ khi chuỗi có `'` mà không có `"`).
pub(crate) fn repr_chuoi(s: &str) -> String {
    let nhay = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(nhay);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == nhay => {
                out.push('\\');
                out.push(c);
            }
            c if u32::from(c) < 0x20 || (0x7f..0xa0).contains(&u32::from(c)) => {
                write!(out, "\\x{:02x}", u32::from(c)).expect("ghi vào String không lỗi");
            }
            c => out.push(c),
        }
    }
    out.push(nhay);
    out
}

fn repr(v: &Value) -> String {
    match v {
        Value::String(s) => repr_chuoi(s),
        _ => py_str(v),
    }
}

/// `str(v)` của Python cho một giá trị đọc từ JSON.
pub(crate) fn py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => {
            if n.is_f64() {
                n.as_f64().map_or_else(String::new, repr_float)
            } else {
                n.to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(a) => format!("[{}]", a.iter().map(repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!("{}: {}", repr_chuoi(k), repr(x)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Giá trị đúng theo `bool()` của Python.
pub(crate) fn dung(v: Option<&Value>) -> bool {
    crate::api::dung_py(v)
}

fn so(b: &[u8], tu: usize, n: usize) -> Option<i32> {
    let mut v = 0i32;
    for i in tu..tu + n {
        let c = *b.get(i)?;
        if !c.is_ascii_digit() {
            return None;
        }
        v = v * 10 + i32::from(c - b'0');
    }
    Some(v)
}

/// `date.fromisoformat` của Python 3.13: `YYYY-MM-DD`, `YYYYMMDD`, tuần ISO `YYYY-Www[-D]`,
/// `YYYYWww[D]`; độ dài UTF-8 phải là 7, 8 hoặc 10.
pub(crate) fn fromisoformat(s: &str) -> Option<Ngay> {
    let b = s.as_bytes();
    if !matches!(b.len(), 7 | 8 | 10) {
        return None;
    }
    let nam = so(b, 0, 4)?;
    let mut p = 4;
    let gach = b.get(p) == Some(&b'-');
    if gach {
        p += 1;
    }
    if b.get(p) == Some(&b'W') {
        p += 1;
        let tuan = so(b, p, 2)?;
        p += 2;
        let thu = if p < b.len() {
            if gach {
                if b.get(p) != Some(&b'-') {
                    return None;
                }
                p += 1;
            }
            so(b, p, 1)?
        } else {
            1
        };
        return tuan_iso(nam, tuan, thu);
    }
    let thang = so(b, p, 2)?;
    p += 2;
    if gach {
        if b.get(p) != Some(&b'-') {
            return None;
        }
        p += 1;
    }
    let ngay = so(b, p, 2)?;
    let thang = u32::try_from(thang).ok()?;
    let ngay = u32::try_from(ngay).ok()?;
    if nam < 1
        || !(1..=12).contains(&thang)
        || ngay < 1
        || ngay > khk_lich::thoi_gian::so_ngay_trong_thang(nam, thang)
    {
        return None;
    }
    Some(Ngay { nam, thang, ngay })
}

/// `iso_to_ymd` của `CPython`.
fn tuan_iso(nam: i32, tuan: i32, thu: i32) -> Option<Ngay> {
    if !(1..=9999).contains(&nam) {
        return None;
    }
    let mot_thang_mot = so_ngay(nam, 1, 1);
    // Thứ của 1/1: 0 = Thứ Hai.
    let thu_dau = (mot_thang_mot + 3).rem_euclid(7);
    if !(1..53).contains(&tuan) {
        let nhuan = (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0;
        if !(tuan == 53 && (thu_dau == 3 || (thu_dau == 2 && nhuan))) {
            return None;
        }
    }
    if !(1..8).contains(&thu) {
        return None;
    }
    let mut thu_hai = mot_thang_mot - thu_dau;
    if thu_dau > 3 {
        thu_hai += 7;
    }
    let so = thu_hai + i64::from(tuan - 1) * 7 + i64::from(thu - 1);
    let n = khk_lich::thoi_gian::ngay_cua(so);
    (1..=9999).contains(&n.nam).then_some(n)
}

/// `date.isoformat()`.
pub(crate) fn iso(n: Ngay) -> String {
    format!("{:04}-{:02}-{:02}", n.nam, n.thang, n.ngay)
}

/// `date.toordinal()`.
pub(crate) fn ordinal(n: Ngay) -> i64 {
    so_ngay(n.nam, n.thang, n.ngay) + 719_163
}

/// `format(x, "g")` của Python (6 chữ số có nghĩa, bỏ số 0 thừa).
pub(crate) fn dinh_dang_g(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.into();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0" } else { "0" }.into();
    }
    // Làm tròn tới 6 chữ số có nghĩa rồi xem số mũ.
    let khoa_hoc = format!("{x:.5e}");
    let (mant, mu) = khoa_hoc.split_once('e').unwrap_or((&khoa_hoc, "0"));
    let mu: i32 = mu.parse().unwrap_or(0);
    let bo_khong = |s: &str| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s.to_owned()
        }
    };
    if (-4..6).contains(&mu) {
        let le = usize::try_from(5 - mu).unwrap_or(0);
        bo_khong(&format!("{x:.le$}"))
    } else {
        let dau_mu = if mu < 0 { '-' } else { '+' };
        format!("{}e{dau_mu}{:02}", bo_khong(mant), mu.unsigned_abs())
    }
}

/// Số JSON đọc như `format(v, "g")`; giá trị không phải số in bằng `str()`.
pub(crate) fn g_cua(v: &Value) -> String {
    match v {
        Value::Number(n) if n.is_f64() => n.as_f64().map_or_else(String::new, dinh_dang_g),
        Value::Number(n) => {
            // `format(int, "g")` đổi sang float.
            #[expect(
                clippy::cast_precision_loss,
                reason = "như Python đổi int sang float khi in dạng g"
            )]
            let f = n
                .as_i64()
                .map(|i| i as f64)
                .or_else(|| n.as_u64().map(|u| u as f64))
                .unwrap_or_default();
            dinh_dang_g(f)
        }
        Value::Bool(b) => dinh_dang_g(if *b { 1.0 } else { 0.0 }),
        _ => py_str(v),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{dinh_dang_g, fromisoformat, iso, ordinal, py_str};

    #[test]
    fn str_nhu_python() {
        assert_eq!(py_str(&json!(null)), "None");
        assert_eq!(py_str(&json!(1.5)), "1.5");
        assert_eq!(py_str(&json!(2.0)), "2.0");
        assert_eq!(py_str(&json!([1, "a", true])), "[1, 'a', True]");
        assert_eq!(py_str(&json!({"a": "it's"})), "{'a': \"it's\"}");
    }

    #[test]
    fn ngay_iso() {
        let f = |s: &str| fromisoformat(s).map(iso);
        assert_eq!(f("2026-12-01").as_deref(), Some("2026-12-01"));
        assert_eq!(f("20261201").as_deref(), Some("2026-12-01"));
        assert_eq!(f("2026-W01-1").as_deref(), Some("2025-12-29"));
        assert_eq!(f("2026W01").as_deref(), Some("2025-12-29"));
        assert_eq!(f("2026-02-30"), None);
        assert_eq!(f("None"), None);
        assert_eq!(ordinal(fromisoformat("2000-01-01").unwrap()), 730_120);
    }

    #[test]
    fn g_nhu_python() {
        assert_eq!(dinh_dang_g(7.0), "7");
        assert_eq!(dinh_dang_g(5.5), "5.5");
        assert_eq!(dinh_dang_g(-3.25), "-3.25");
        assert_eq!(dinh_dang_g(1_234_567.0), "1.23457e+06");
        assert_eq!(dinh_dang_g(0.000_01), "1e-05");
        assert_eq!(dinh_dang_g(123_456.0), "123456");
    }
}
