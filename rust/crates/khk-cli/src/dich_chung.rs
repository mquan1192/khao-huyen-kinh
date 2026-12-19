//! Phần chung của `khk luc-hao` và `khk mai-hoa`: cách Python đổi giá trị JSON sang chuỗi,
//! kiểu lỗi của hai CLI (`DichError`, `ValueError` bắt ở `main()`, ngoại lệ không bắt) và tứ trụ từ `cast_time`.

use std::fmt::Write as _;

use khk_lich::thoi_gian::{Moc, micro_cua_gio};
use khk_lich::{FourPillars, LateZiRule, four_pillars, py_float};
use serde_json::{Map, Value, json};

use crate::py;

/// Lỗi của hai CLI Dịch.
#[derive(Debug)]
pub(crate) enum LoiDich {
    /// `DichError(code, message, ask_user)`.
    Dich {
        code: String,
        message: String,
        ask: Vec<String>,
    },
    /// `ValueError` thoát khỏi `build()`: `main()` báo `INVALID_INPUT` kèm lời của thư viện.
    GiaTri(String),
    /// Ngoại lệ Python không ai bắt (`TypeError`, `KeyError`, ...): bản Rust báo `INPUT_INVALID`.
    Sap(String),
}

impl LoiDich {
    pub(crate) fn dich(code: &str, message: impl Into<String>, ask: &[&str]) -> Self {
        Self::Dich {
            code: code.into(),
            message: message.into(),
            ask: ask.iter().map(|s| (*s).to_string()).collect(),
        }
    }
}

/// Kết quả dạng `{"ok": false, "schema", "error", "ask_user"}` như `run()` / `main()` của Python.
fn loi_json(schema: &str, code: &str, message: &str, ask: &[String]) -> Value {
    json!({"ok": false, "schema": schema, "error": {"code": code, "message": message}, "ask_user": ask})
}

/// Đổi kết quả `build()` thành JSON trả cho người gọi.
pub(crate) fn dong_goi(schema: &str, kq: Result<Value, LoiDich>) -> Value {
    match kq {
        Ok(v) => v,
        Err(LoiDich::Dich { code, message, ask }) => loi_json(schema, &code, &message, &ask),
        Err(LoiDich::GiaTri(m)) => loi_json(schema, "INVALID_INPUT", &m, &[]),
        Err(LoiDich::Sap(m)) => loi_json(schema, "INPUT_INVALID", &m, &[]),
    }
}

/// Một lượt chạy: đọc JSON, kiểm là object, gọi `build`.
pub(crate) fn chay_tho(
    schema: &str,
    dau_vao: Result<&str, String>,
    build: fn(&Map<String, Value>) -> Result<Value, LoiDich>,
) -> Value {
    let kq = dau_vao
        .map_err(LoiDich::GiaTri)
        .and_then(|s| serde_json::from_str::<Value>(s).map_err(|e| LoiDich::GiaTri(e.to_string())))
        .and_then(|v| match v {
            Value::Object(o) => build(&o),
            _ => Err(LoiDich::dich(
                "INVALID_INPUT",
                "input phải là JSON object",
                &[],
            )),
        });
    dong_goi(schema, kq)
}

/// Số nguyên Python sang JSON; ngoài khoảng 64 bit thì `serde_json` không giữ nguyên được
/// (`KHAC_BIET.md` mục 7), báo `INPUT_INVALID`.
pub(crate) fn so_json(n: i128) -> Result<Value, LoiDich> {
    if let Ok(i) = i64::try_from(n) {
        Ok(json!(i))
    } else if let Ok(u) = u64::try_from(n) {
        Ok(json!(u))
    } else {
        Err(LoiDich::Sap(format!("số nguyên {n} ngoài khoảng 64 bit")))
    }
}

/// `bool(v)` của Python với giá trị JSON.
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

/// `repr(str)` của Python.
fn repr_chuoi(s: &str) -> String {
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

/// `repr(v)` của Python với giá trị JSON.
pub(crate) fn repr_py(v: &Value) -> String {
    match v {
        Value::String(s) => repr_chuoi(s),
        _ => str_py(v),
    }
}

/// `str(v)` của Python với giá trị JSON (`None`, `True`, `1.0`, `['a']`).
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
        Value::Array(a) => format!("[{}]", a.iter().map(repr_py).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}: {}", repr_chuoi(k), repr_py(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// `str.strip()` của Python (khoảng trắng Unicode, gồm cả `\x1c`..`\x1f`).
pub(crate) fn strip_py(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// `int(v)` của Python: `Ok` là số, `Err(true)` là `ValueError`, `Err(false)` là `TypeError` hay lỗi khác.
pub(crate) fn int_py(v: &Value) -> Result<i128, bool> {
    py::int(v).map_err(|_| matches!(v, Value::String(_)))
}

/// Tứ trụ từ giờ gieo, như `L.four_pillars(local, raw.get("utc_offset"), raw.get("late_zi_rule"))`.
pub(crate) struct ThoiDiem {
    pub(crate) tu_tru: FourPillars,
    /// `utc_offset` đúng kiểu đã nhận (`7` khác `7.0`), như Python.
    pub(crate) utc_offset: Value,
}

/// Tính tứ trụ; `hoi_gio_ty`, `hoi_mui_gio` là câu hỏi lại kèm các lỗi thiếu quy tắc giờ Tý, thiếu múi giờ.
pub(crate) fn tinh_tu_tru(
    raw: &Map<String, Value>,
    local: Moc,
    hoi_gio_ty: &str,
    hoi_mui_gio: &str,
) -> Result<ThoiDiem, LoiDich> {
    let lech = raw.get("utc_offset").filter(|v| !v.is_null());
    let so_lech = match lech {
        None => None,
        Some(Value::Bool(b)) => Some((f64::from(u8::from(*b)), str_py(&Value::Bool(*b)))),
        Some(Value::Number(n)) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            let chu = if n.is_f64() {
                py_float(f)
            } else {
                str_py(&Value::Number(n.clone()))
            };
            Some((f, chu))
        }
        // `-12 <= "7"` là TypeError trong Python.
        Some(v) => return Err(LoiDich::Sap(format!("utc_offset không so sánh được: {v}"))),
    };
    if let Some((f, chu)) = &so_lech {
        if !(-12.0..=14.0).contains(f) {
            return Err(LoiDich::dich(
                "UTC_OFFSET_INVALID",
                format!("UTC_OFFSET_INVALID: {chu}"),
                &[],
            ));
        }
        // `local - timedelta(hours=...)` tràn khỏi datetime là OverflowError, không ai bắt.
        let us = micro_cua_gio(*f).unwrap_or(0);
        let nam = local.cong_micro(-us).ngay().nam;
        if !(1..=9999).contains(&nam) {
            return Err(LoiDich::Sap("date value out of range".into()));
        }
    }
    let quy_tac = raw
        .get("late_zi_rule")
        .and_then(Value::as_str)
        .and_then(LateZiRule::parse);
    let tu_tru = four_pillars(local, so_lech.map(|(f, _)| f), quy_tac).map_err(|e| {
        let hoi: &[&str] = match e.code {
            "LATE_ZI_RULE_REQUIRED" => &[hoi_gio_ty],
            "UTC_OFFSET_REQUIRED" => &[hoi_mui_gio],
            _ => &[],
        };
        LoiDich::dich(e.code, e.to_string(), hoi)
    })?;
    Ok(ThoiDiem {
        tu_tru,
        utc_offset: lech.cloned().unwrap_or_else(|| json!(7.0)),
    })
}

/// Chuỗi hiển thị của một trường JSON trong f-string của Python (`{r['x']['y']}`).
pub(crate) fn chu(v: &Value) -> String {
    str_py(v)
}

/// Danh sách JSON thành danh sách chuỗi hiển thị (rỗng nếu không phải mảng).
pub(crate) fn ds_chu(v: &Value) -> Vec<String> {
    v.as_array()
        .map_or_else(Vec::new, |a| a.iter().map(chu).collect())
}

/// `f"{s:<n}"` của Python: đệm phải theo số điểm mã.
pub(crate) fn dem_phai(s: &str, n: usize) -> String {
    let dai = s.chars().count();
    format!("{s}{}", " ".repeat(n.saturating_sub(dai)))
}

/// Bản chữ của kết quả lỗi (`ok` sai): `Lỗi MÃ: lời` rồi mỗi câu hỏi lại một dòng `- ...`.
pub(crate) fn chu_loi(r: &Value) -> String {
    let mut out = format!(
        "Lỗi {}: {}\n",
        chu(&r["error"]["code"]),
        chu(&r["error"]["message"])
    );
    if let Some(ds) = r.get("ask_user").and_then(Value::as_array) {
        for q in ds {
            let _ = writeln!(out, "- {}", chu(q));
        }
    }
    out
}

/// `note_text` của `khk_dich.py`: bỏ mã `^[A-Z][A-Z0-9_]{2,}: ` ở đầu ghi chú.
pub(crate) fn noi_dung_ghi_chu(w: &str) -> &str {
    let b = w.as_bytes();
    if !b.first().is_some_and(u8::is_ascii_uppercase) {
        return w;
    }
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_uppercase() || b[i].is_ascii_digit() || b[i] == b'_') {
        i += 1;
    }
    if i >= 3 && w[i..].starts_with(": ") {
        &w[i + 2..]
    } else {
        w
    }
}

/// Các dòng `Ghi chú: ...` của `warnings`, mỗi dòng kết bằng `\n`.
pub(crate) fn dong_ghi_chu(r: &Value) -> String {
    let mut out = String::new();
    if let Some(ws) = r["warnings"].as_array() {
        for w in ws {
            let _ = writeln!(out, "Ghi chú: {}", noi_dung_ghi_chu(&chu(w)));
        }
    }
    out
}

/// Mã hành trong JSON sang tên Việt (`ELEMENT_VI`).
pub(crate) fn hanh_vi(ma: &str) -> &str {
    match ma {
        "WOOD" => "Mộc",
        "FIRE" => "Hỏa",
        "EARTH" => "Thổ",
        "METAL" => "Kim",
        "WATER" => "Thủy",
        x => x,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{dung, repr_py, so_json, str_py, strip_py};

    #[test]
    fn str_nhu_python() {
        assert_eq!(str_py(&json!(null)), "None");
        assert_eq!(str_py(&json!(true)), "True");
        assert_eq!(str_py(&json!(7.0)), "7.0");
        assert_eq!(str_py(&json!(7)), "7");
        assert_eq!(str_py(&json!([1, "a", null, 1.5])), "[1, 'a', None, 1.5]");
        assert_eq!(repr_py(&json!("it's")), "\"it's\"");
        assert_eq!(repr_py(&json!("a\nb")), "'a\\nb'");
    }

    #[test]
    fn strip_va_dung_nhu_python() {
        assert_eq!(strip_py("\u{1f} x\u{3000}"), "x");
        assert!(!dung(Some(&json!(0.0))));
        assert!(!dung(Some(&json!([]))));
        assert!(dung(Some(&json!("0"))));
        assert!(!dung(None));
    }

    #[test]
    fn so_nguyen_lon() {
        assert!(so_json(i128::from(u64::MAX)).is_ok());
        assert!(so_json(i128::from(u64::MAX) + 1).is_err());
    }
}
