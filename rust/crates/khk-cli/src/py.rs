//! Đọc giá trị JSON theo đúng cách các CLI Python của KHK đọc (`float()`, `int()`, `strptime`).
//!
//! Mục đích là cùng đầu vào thì cùng kết quả hoặc cùng mã lỗi. Khác biệt đã biết, ghi trong
//! `docs/rust/KHAC_BIET.md`: chữ số không phải ASCII, số nguyên quá lớn, lời báo của `INPUT_INVALID`.

use serde_json::Value;

/// Lỗi kiểu `TypeError` / `ValueError` của Python; CLI báo `INPUT_INVALID`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoiDauVao(pub(crate) String);

/// `float(v)` của Python với `v` đọc từ JSON.
pub(crate) fn float(v: &Value) -> Result<f64, LoiDauVao> {
    match v {
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| LoiDauVao(format!("không đổi được {n} sang số thực"))),
        Value::String(s) => float_chuoi(s),
        _ => Err(LoiDauVao(format!("float() không nhận {}", ten_kieu(v)))),
    }
}

fn float_chuoi(s: &str) -> Result<f64, LoiDauVao> {
    let loi = || LoiDauVao(format!("could not convert string to float: {s:?}"));
    let t = s.trim();
    let bo_gach = bo_gach_duoi(t).ok_or_else(loi)?;
    let thuong = bo_gach.to_ascii_lowercase();
    let khong_dau = thuong.trim_start_matches(['+', '-']);
    if matches!(khong_dau, "inf" | "infinity" | "nan")
        || khong_dau.starts_with(|c: char| c.is_ascii_digit() || c == '.')
    {
        return bo_gach.parse::<f64>().map_err(|_| loi());
    }
    Err(loi())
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

/// `int(v)` của Python với `v` đọc từ JSON.
pub(crate) fn int(v: &Value) -> Result<i128, LoiDauVao> {
    match v {
        Value::Bool(b) => Ok(i128::from(*b)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i128::from(i))
            } else if let Some(u) = n.as_u64() {
                Ok(i128::from(u))
            } else {
                let f = n.as_f64().unwrap_or(f64::NAN);
                if !f.is_finite() || f.abs() > 1e30 {
                    return Err(LoiDauVao(format!("không đổi được {n} sang số nguyên")));
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "int() của Python cắt phần lẻ; đã kiểm độ lớn"
                )]
                Ok(f.trunc() as i128)
            }
        }
        Value::String(s) => {
            let loi = || LoiDauVao(format!("invalid literal for int() with base 10: {s:?}"));
            let t = bo_gach_duoi(s.trim()).ok_or_else(loi)?;
            let so = t.strip_prefix(['+', '-']).unwrap_or(&t);
            if so.is_empty() || !so.bytes().all(|b| b.is_ascii_digit()) {
                return Err(loi());
            }
            t.parse::<i128>().map_err(|_| loi())
        }
        _ => Err(LoiDauVao(format!("int() không nhận {}", ten_kieu(v)))),
    }
}

fn ten_kieu(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// Ngày giờ đọc được từ chuỗi `%Y-%m-%d %H:%M`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NgayGio {
    pub(crate) nam: i32,
    pub(crate) thang: u32,
    pub(crate) ngay: u32,
    pub(crate) gio: u32,
    pub(crate) phut: u32,
}

#[derive(Debug, Clone, Copy)]
enum Tok {
    Nam,
    Thang,
    Ngay,
    Gio,
    Phut,
    Chu(char),
    Trang,
}

const MAU_NGAY_GIO: [Tok; 9] = [
    Tok::Nam,
    Tok::Chu('-'),
    Tok::Thang,
    Tok::Chu('-'),
    Tok::Ngay,
    Tok::Trang,
    Tok::Gio,
    Tok::Chu(':'),
    Tok::Phut,
];

fn so(c: Option<&char>, tu: char, den: char) -> bool {
    c.is_some_and(|c| (tu..=den).contains(c))
}

/// Các độ dài khớp của một ký hiệu, theo thứ tự ưu tiên của regex trong `_strptime` của Python.
#[expect(
    clippy::many_single_char_names,
    reason = "a, b là hai ký tự đầu, giống cách viết regex"
)]
fn do_dai(tok: Tok, c: &[char]) -> Vec<usize> {
    let a = c.first();
    let b = c.get(1);
    let mut v = Vec::new();
    match tok {
        Tok::Nam => {
            if c.len() >= 4 && c[..4].iter().all(char::is_ascii_digit) {
                v.push(4);
            }
        }
        Tok::Thang => {
            if a == Some(&'1') && so(b, '0', '2') {
                v.push(2);
            }
            if a == Some(&'0') && so(b, '1', '9') {
                v.push(2);
            }
            if so(a, '1', '9') {
                v.push(1);
            }
        }
        Tok::Ngay => {
            if a == Some(&'3') && so(b, '0', '1') {
                v.push(2);
            }
            if so(a, '1', '2') && so(b, '0', '9') {
                v.push(2);
            }
            if a == Some(&'0') && so(b, '1', '9') {
                v.push(2);
            }
            if so(a, '1', '9') {
                v.push(1);
            }
            if a == Some(&' ') && so(b, '1', '9') {
                v.push(2);
            }
        }
        Tok::Gio => {
            if a == Some(&'2') && so(b, '0', '3') {
                v.push(2);
            }
            if so(a, '0', '1') && so(b, '0', '9') {
                v.push(2);
            }
            if so(a, '0', '9') {
                v.push(1);
            }
        }
        Tok::Phut => {
            if so(a, '0', '5') && so(b, '0', '9') {
                v.push(2);
            }
            if so(a, '0', '9') {
                v.push(1);
            }
        }
        Tok::Chu(ch) => {
            if a == Some(&ch) {
                v.push(1);
            }
        }
        Tok::Trang => {
            let n = c.iter().take_while(|c| c.is_whitespace()).count();
            v.extend((1..=n).rev());
        }
    }
    v
}

/// Khớp như `re.match`: đường khớp đầu tiên theo thứ tự ưu tiên; trả các đoạn đã khớp.
fn khop(toks: &[Tok], c: &[char], vt: usize, doan: &mut Vec<(usize, usize)>) -> Option<usize> {
    let Some((&tok, con)) = toks.split_first() else {
        return Some(vt);
    };
    for n in do_dai(tok, &c[vt..]) {
        doan.push((vt, vt + n));
        if let Some(het) = khop(con, c, vt + n, doan) {
            return Some(het);
        }
        doan.pop();
    }
    None
}

/// `datetime.strptime(s, "%Y-%m-%d %H:%M")`; `None` khi Python báo `ValueError`.
pub(crate) fn strptime_ngay_gio(s: &str) -> Option<NgayGio> {
    let c: Vec<char> = s.chars().collect();
    let mut doan = Vec::new();
    let het = khop(&MAU_NGAY_GIO, &c, 0, &mut doan)?;
    if het != c.len() {
        return None;
    }
    let lay = |i: usize| -> Option<u32> {
        let (a, z) = doan[i];
        c[a..z].iter().collect::<String>().trim().parse().ok()
    };
    let kq = NgayGio {
        nam: i32::try_from(lay(0)?).ok()?,
        thang: lay(2)?,
        ngay: lay(4)?,
        gio: lay(6)?,
        phut: lay(8)?,
    };
    khk_lich::thoi_gian::Moc::tu_ngay_gio(kq.nam, kq.thang, kq.ngay, kq.gio, kq.phut, 0).map(|_| kq)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{float, int, strptime_ngay_gio};

    #[test]
    fn doc_ngay_gio() {
        assert!(strptime_ngay_gio("1990-05-15 14:30").is_some());
        assert!(strptime_ngay_gio("1990-5-5 9:5").is_some());
        assert!(strptime_ngay_gio("1990-05-15   14:30").is_some());
        assert!(strptime_ngay_gio("1990-05- 5 14:30").is_some());
        assert!(strptime_ngay_gio("1990-02-30 14:30").is_none());
        assert!(strptime_ngay_gio("1990-05-15 14:305").is_none());
        assert!(strptime_ngay_gio(" 1990-05-15 14:30").is_none());
        assert!(strptime_ngay_gio("1990-05-15 24:00").is_none());
        assert!(strptime_ngay_gio("90-05-15 14:30").is_none());
    }

    #[test]
    fn doc_so() {
        assert_eq!(float(&json!("7")), Ok(7.0));
        assert_eq!(float(&json!(" 7.5 ")), Ok(7.5));
        assert_eq!(float(&json!("1_0")), Ok(10.0));
        assert!(float(&json!("1__0")).is_err());
        assert!(float(&json!("abc")).is_err());
        assert_eq!(float(&json!(true)), Ok(1.0));
        assert!(float(&json!([1])).is_err());
        assert_eq!(int(&json!("2026")), Ok(2026));
        assert_eq!(int(&json!(2026.9)), Ok(2026));
        assert!(int(&json!("2026.0")).is_err());
        assert!(int(&json!(null)).is_err());
    }
}
