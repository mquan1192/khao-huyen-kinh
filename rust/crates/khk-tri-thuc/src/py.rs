//! Phép tính và cách in theo đúng Python, để kết quả trùng từng bit với bản gốc.

use std::fmt::Write as _;

use serde_json::Value;

/// `a % b` của Python với số thực (dấu theo số chia).
pub(crate) fn py_mod(a: f64, b: f64) -> f64 {
    div_mod(a, b).1
}

/// `a // b` của Python với số thực.
pub(crate) fn py_floordiv(a: f64, b: f64) -> f64 {
    div_mod(a, b).0
}

/// `_float_div_mod` của `CPython` (`Objects/floatobject.c`).
fn div_mod(vx: f64, wx: f64) -> (f64, f64) {
    let mut m = vx % wx;
    let mut div = (vx - m) / wx;
    if m == 0.0 {
        m = 0.0_f64.copysign(wx);
    } else if (wx < 0.0) != (m < 0.0) {
        m += wx;
        div -= 1.0;
    }
    let floordiv = if div == 0.0 {
        0.0_f64.copysign(vx / wx)
    } else {
        let mut f = div.floor();
        if div - f > 0.5 {
            f += 1.0;
        }
        f
    };
    (floordiv, m)
}

/// `round(x, n)` của Python: làm tròn đúng theo giá trị nhị phân, nửa về chẵn.
pub(crate) fn round_n(x: f64, n: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.n$}").parse().unwrap_or(x)
}

/// `str(float)` / `repr(float)` của Python.
pub(crate) fn repr_float(x: f64) -> String {
    khk_lich::py_float(x)
}

/// `repr(str)` của Python. Ký tự không in được theo Python (`str.isprintable`) được thoát;
/// bảng Unicode đầy đủ không có trong thư viện chuẩn của Rust nên chỉ xét ký tự điều khiển,
/// khoảng trắng ngoài ASCII và các ký tự định dạng hay gặp.
pub(crate) fn repr_str(s: &str) -> String {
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
            c if !in_duoc(c) => {
                let n = u32::from(c);
                let _ = if n < 0x100 {
                    write!(out, "\\x{n:02x}")
                } else if n < 0x1_0000 {
                    write!(out, "\\u{n:04x}")
                } else {
                    write!(out, "\\U{n:08x}")
                };
            }
            c => out.push(c),
        }
    }
    out.push(nhay);
    out
}

fn in_duoc(c: char) -> bool {
    if c == ' ' {
        return true;
    }
    let n = u32::from(c);
    !(c.is_control()
        || c.is_whitespace()
        || matches!(n, 0xAD | 0x600..=0x605 | 0x61C | 0x6DD | 0x70F | 0x200B..=0x200F)
        || matches!(n, 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF)
        || matches!(n, 0xFFF9..=0xFFFB | 0xD800..=0xDFFF | 0xE000..=0xF8FF)
        || n >= 0xF_0000)
}

/// `float(v)` của Python với `v` đọc từ JSON; `None` khi Python báo `TypeError` / `ValueError`.
pub(crate) fn float(v: &Value) -> Option<f64> {
    match v {
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::Number(n) => n.as_f64(),
        Value::String(s) => float_chuoi(s),
        _ => None,
    }
}

fn float_chuoi(s: &str) -> Option<f64> {
    let t = s.trim();
    let bo_gach = bo_gach_duoi(t)?;
    let thuong = bo_gach.to_ascii_lowercase();
    let khong_dau = thuong.strip_prefix(['+', '-']).unwrap_or(&thuong);
    if matches!(khong_dau, "inf" | "infinity" | "nan")
        || khong_dau.starts_with(|c: char| c.is_ascii_digit() || c == '.')
    {
        return bo_gach.parse::<f64>().ok();
    }
    None
}

/// Bỏ dấu `_` nằm giữa hai chữ số (cú pháp số của Python); dấu `_` ở chỗ khác là lỗi.
fn bo_gach_duoi(s: &str) -> Option<String> {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, ch) in c.iter().enumerate() {
        if *ch == '_' {
            let truoc = i > 0 && c[i - 1].is_ascii_digit();
            let sau = c.get(i + 1).is_some_and(char::is_ascii_digit);
            if !(truoc && sau) {
                return None;
            }
        } else {
            out.push(*ch);
        }
    }
    Some(out)
}

/// Số nguyên Python (`isinstance(v, int)` và không phải `bool`).
pub(crate) fn int(v: &Value) -> Option<i128> {
    let Value::Number(n) = v else {
        return None;
    };
    n.as_i64()
        .map(i128::from)
        .or_else(|| n.as_u64().map(i128::from))
}

/// Độ thật của giá trị theo Python (`if x:`).
pub(crate) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::{py_floordiv, py_mod, repr_str, round_n};

    #[test]
    fn chia_lay_du_nhu_python() {
        assert!((py_mod(-10.0, 360.0) - 350.0).abs() < 1e-12);
        assert!((py_mod(-1e-20, 360.0) - 360.0).abs() < 1e-12);
        assert!((py_floordiv(-7.5, 15.0) + 1.0).abs() < 1e-12);
        assert!((py_floordiv(359.9, 15.0) - 23.0).abs() < 1e-12);
    }

    #[test]
    fn lam_tron_nua_ve_chan() {
        assert!((round_n(0.125, 2) - 0.12).abs() < 1e-12);
        assert!((round_n(2.675, 2) - 2.67).abs() < 1e-12);
        assert!((round_n(0.375, 2) - 0.38).abs() < 1e-12);
    }

    #[test]
    fn repr_chuoi() {
        assert_eq!(repr_str("abc"), "'abc'");
        assert_eq!(repr_str("a'b"), "\"a'b\"");
        assert_eq!(repr_str("lễ\n"), "'lễ\\n'");
    }
}
