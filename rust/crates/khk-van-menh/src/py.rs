//! Cách Python đọc và in giá trị JSON mà Sổ vận mệnh cần: `str()`, `repr()`, `bool()`, `strip()`,
//! `strptime(..., "%Y-%m-%d")`.

use std::fmt::Write as _;

use khk_lich::py_float;
use khk_lich::thoi_gian::{Ngay, so_ngay_trong_thang};
use serde_json::Value;

/// `bool(v)` của Python với giá trị JSON (`None` khi thiếu khóa).
pub(crate) fn dung(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_none_or(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

/// `str.strip()` của Python (khoảng trắng Unicode, gồm cả `\x1c`..`\x1f`).
pub(crate) fn strip(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// `repr(str)` của Python.
pub(crate) fn repr_chuoi(s: &str) -> String {
    let nhay = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::from(nhay);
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
            c if c.is_control() || (!c.is_ascii() && c.is_whitespace()) => {
                let n = u32::from(c);
                let _ = if n < 0x100 {
                    write!(out, "\\x{n:02x}")
                } else {
                    write!(out, "\\u{n:04x}")
                };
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
        _ => str_py(v),
    }
}

/// `str(v)` của Python với giá trị JSON (`None`, `True`, `1.0`, `['a']`).
///
/// Object in theo thứ tự khóa của `serde_json` (bảng chữ cái), xem `docs/rust/KHAC_BIET.md`.
pub(crate) fn str_py(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => n
            .as_i64()
            .map(|i| i.to_string())
            .or_else(|| n.as_u64().map(|u| u.to_string()))
            .unwrap_or_else(|| py_float(n.as_f64().unwrap_or(f64::NAN))),
        Value::String(s) => s.clone(),
        Value::Array(a) => format!("[{}]", a.iter().map(repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}: {}", repr_chuoi(k), repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// `str(v)` của giá trị có thể thiếu (`dict.get` trả `None`).
pub(crate) fn str_opt(v: Option<&Value>) -> String {
    v.map_or_else(|| "None".into(), str_py)
}

/// Các nhánh của `%m` trong regex của `_strptime` Python, đúng thứ tự thử.
fn thang(c: &[char]) -> Vec<usize> {
    let mut v = Vec::new();
    if c.first() == Some(&'1') && c.get(1).is_some_and(|x| ('0'..='2').contains(x)) {
        v.push(2);
    }
    if c.first() == Some(&'0') && c.get(1).is_some_and(|x| ('1'..='9').contains(x)) {
        v.push(2);
    }
    if c.first().is_some_and(|x| ('1'..='9').contains(x)) {
        v.push(1);
    }
    v
}

/// Nhánh đầu tiên khớp của `%d` (`3[01]|[12]\d|0[1-9]|[1-9]| [1-9]`).
fn ngay(c: &[char]) -> Option<usize> {
    let a = c.first().copied();
    let b = c.get(1).copied();
    let so = |x: Option<char>, tu: char, den: char| x.is_some_and(|x| (tu..=den).contains(&x));
    if (a == Some('3') && matches!(b, Some('0' | '1')))
        || ((a == Some('1') || a == Some('2')) && so(b, '0', '9'))
        || (a == Some('0') && so(b, '1', '9'))
    {
        Some(2)
    } else if so(a, '1', '9') {
        Some(1)
    } else if a == Some(' ') && so(b, '1', '9') {
        Some(2)
    } else {
        None
    }
}

fn doc_so(c: &[char]) -> u32 {
    c.iter()
        .filter_map(|x| x.to_digit(10))
        .fold(0, |n, d| n * 10 + d)
}

/// `datetime.strptime(s, "%Y-%m-%d").date()` của Python; `None` khi Python báo `ValueError`.
///
/// Regex của Python không neo ở cuối: lấy lần khớp đầu tiên (theo thứ tự nhánh, có quay lui),
/// rồi phần còn thừa là lỗi. Chỉ nhận chữ số ASCII (`KHAC_BIET.md` mục 4).
pub(crate) fn strptime_ngay(s: &str) -> Option<Ngay> {
    let c: Vec<char> = s.chars().collect();
    if c.len() < 5 || !c[..4].iter().all(char::is_ascii_digit) || c[4] != '-' {
        return None;
    }
    let nam = doc_so(&c[..4]);
    let sau_nam = &c[5..];
    for m in thang(sau_nam) {
        if sau_nam.get(m) != Some(&'-') {
            continue;
        }
        let sau_thang = &sau_nam[m + 1..];
        let Some(d) = ngay(sau_thang) else {
            continue;
        };
        if d != sau_thang.len() {
            return None;
        }
        let (nam, thang, ngay) = (
            i32::try_from(nam).ok()?,
            doc_so(&sau_nam[..m]),
            doc_so(&sau_thang[..d]),
        );
        let co_that = nam >= 1 && ngay <= so_ngay_trong_thang(nam, thang);
        return co_that.then_some(Ngay { nam, thang, ngay });
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{str_py, strptime_ngay};

    #[test]
    fn str_nhu_python() {
        assert_eq!(str_py(&json!(null)), "None");
        assert_eq!(str_py(&json!(1.0)), "1.0");
        assert_eq!(str_py(&json!(["a", 1, true])), "['a', 1, True]");
        assert_eq!(str_py(&json!({"k": "it's"})), "{'k': \"it's\"}");
    }

    #[test]
    fn strptime_nhu_python() {
        let n = |s| strptime_ngay(s).map(|n| (n.nam, n.thang, n.ngay));
        assert_eq!(n("2020-01-31"), Some((2020, 1, 31)));
        assert_eq!(n("2020-1-5"), Some((2020, 1, 5)));
        assert_eq!(n("2020-10-5"), Some((2020, 10, 5)));
        assert_eq!(n("2020-1-10"), Some((2020, 1, 10)));
        assert_eq!(n("2020-01- 5"), Some((2020, 1, 5)));
        assert_eq!(n("2020-02-30"), None);
        assert_eq!(n("2020-01-32"), None);
        assert_eq!(n("2020-13-01"), None);
        assert_eq!(n("0000-01-01"), None);
        assert_eq!(n("2020-01-01 "), None);
        assert_eq!(n("2020"), None);
        assert_eq!(n("20201-01-01"), None);
    }
}
