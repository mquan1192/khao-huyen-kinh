//! Đọc YAML thành [`Value`] giữ thứ tự khóa, lấy giá trị gọn, và ghi JSON đúng kiểu các tệp đã có.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_yaml_ng::Value;

/// Lỗi của công cụ: một câu nói rõ tệp nào, sai gì.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Loi(pub(crate) String);

impl std::fmt::Display for Loi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Loi {}

/// Gốc repo, tính từ chỗ của crate này lúc build.
pub(crate) fn goc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Đọc một tệp chữ theo đường dẫn tính từ gốc repo.
pub(crate) fn doc_chu(duong: &str) -> Result<String, Loi> {
    std::fs::read_to_string(goc().join(duong)).map_err(|e| Loi(format!("{duong}: {e}")))
}

/// Đọc một tệp YAML (hoặc JSON) theo đường dẫn tính từ gốc repo.
pub(crate) fn doc(duong: &str) -> Result<Value, Loi> {
    serde_yaml_ng::from_str(&doc_chu(duong)?).map_err(|e| Loi(format!("{duong}: {e}")))
}

/// Tên các tệp `.yaml` trong một thư mục, bỏ đuôi, theo thứ tự tên.
pub(crate) fn cac_tep_yaml(thu_muc: &str) -> Result<Vec<String>, Loi> {
    let loi = |e: std::io::Error| Loi(format!("{thu_muc}: {e}"));
    let mut ten = Vec::new();
    for muc in std::fs::read_dir(goc().join(thu_muc)).map_err(loi)? {
        let tep = muc.map_err(loi)?.file_name().to_string_lossy().into_owned();
        if let Some(t) = tep.strip_suffix(".yaml") {
            ten.push(t.to_owned());
        }
    }
    ten.sort();
    Ok(ten)
}

const RONG: Value = Value::Null;

/// Lấy giá trị gọn: thiếu khóa hoặc sai kiểu thì trả giá trị rỗng, bước kiểm báo lỗi sau.
pub(crate) trait Gia {
    /// Giá trị của khóa, `Null` khi không có.
    fn o(&self, khoa: &str) -> &Value;
    /// Chuỗi, rỗng khi không phải chuỗi.
    fn chu(&self) -> &str;
    /// Danh sách, rỗng khi không phải danh sách.
    fn ds(&self) -> &[Value];
    /// Số nguyên, 0 khi không phải số nguyên.
    fn so(&self) -> i64;
    /// Có nội dung: khác `Null`, `false`, 0, chuỗi rỗng, danh sách rỗng.
    fn co(&self) -> bool;
    /// Các cặp khóa (đổi ra chữ) và giá trị, theo thứ tự trong tệp.
    fn cap(&self) -> Vec<(String, &Value)>;
    /// Các chuỗi trong danh sách.
    fn cac_chu(&self) -> Vec<&str>;
    /// Có đủ nội dung ở mọi khóa.
    fn du(&self, khoa: &[&str]) -> bool {
        khoa.iter().all(|k| self.o(k).co())
    }
    /// Các khóa.
    fn cac_khoa(&self) -> Vec<String> {
        self.cap().into_iter().map(|(k, _)| k).collect()
    }
}

impl Gia for Value {
    fn o(&self, khoa: &str) -> &Value {
        self.get(khoa).unwrap_or(&RONG)
    }
    fn chu(&self) -> &str {
        self.as_str().unwrap_or_default()
    }
    fn ds(&self) -> &[Value] {
        self.as_sequence().map_or(&[], Vec::as_slice)
    }
    fn so(&self) -> i64 {
        self.as_i64().unwrap_or_default()
    }
    fn co(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64() != Some(0.0),
            Value::String(s) => !s.is_empty(),
            Value::Sequence(v) => !v.is_empty(),
            Value::Mapping(m) => !m.is_empty(),
            Value::Tagged(_) => true,
        }
    }
    fn cap(&self) -> Vec<(String, &Value)> {
        self.as_mapping()
            .into_iter()
            .flatten()
            .map(|(k, v)| (chu_cua(k), v))
            .collect()
    }
    fn cac_chu(&self) -> Vec<&str> {
        self.ds().iter().map(Gia::chu).collect()
    }
}

/// Khóa hoặc giá trị đơn ra chữ.
pub(crate) fn chu_cua(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// Chuỗi JSON, chữ Việt và chữ Hán để nguyên.
pub(crate) fn chuoi_json(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

/// JSON thụt một dấu cách mỗi cấp, xuống dòng ở cuối (dạng của mọi tệp dữ liệu trong repo).
pub(crate) fn json_thut(v: &Value) -> Result<String, Loi> {
    let mut ra = String::new();
    ghi(&mut ra, v, Some(1))?;
    ra.push('\n');
    Ok(ra)
}

/// JSON một dòng, không dấu cách thừa, xuống dòng ở cuối.
pub(crate) fn json_gon(v: &Value) -> Result<String, Loi> {
    let mut ra = String::new();
    ghi(&mut ra, v, None)?;
    ra.push('\n');
    Ok(ra)
}

/// `cap`: số cấp thụt của phần tử bên trong; `None` là ghi gọn.
fn ghi(ra: &mut String, v: &Value, cap: Option<usize>) -> Result<(), Loi> {
    let xuong = |ra: &mut String, bot: usize| {
        if let Some(n) = cap {
            let _ = write!(ra, "\n{:1$}", "", n - bot);
        }
    };
    match v {
        Value::Null => ra.push_str("null"),
        Value::Bool(b) => ra.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) if n.as_f64().is_some_and(f64::is_finite) => {
            let _ = write!(ra, "{n}");
        }
        Value::String(s) => ra.push_str(&chuoi_json(s)),
        Value::Sequence(ds) if ds.is_empty() => ra.push_str("[]"),
        Value::Mapping(m) if m.is_empty() => ra.push_str("{}"),
        Value::Sequence(ds) => {
            ra.push('[');
            for (i, x) in ds.iter().enumerate() {
                if i > 0 {
                    ra.push(',');
                }
                xuong(ra, 0);
                ghi(ra, x, cap.map(|n| n + 1))?;
            }
            xuong(ra, 1);
            ra.push(']');
        }
        Value::Mapping(m) => {
            ra.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    ra.push(',');
                }
                xuong(ra, 0);
                ra.push_str(&chuoi_json(&chu_cua(k)));
                ra.push_str(if cap.is_some() { ": " } else { ":" });
                ghi(ra, x, cap.map(|n| n + 1))?;
            }
            xuong(ra, 1);
            ra.push('}');
        }
        Value::Number(_) | Value::Tagged(_) => {
            return Err(Loi(format!("giá trị không ghi được ra JSON: {v:?}")));
        }
    }
    Ok(())
}

/// Dựng một object giữ thứ tự khóa.
pub(crate) fn vat<const N: usize>(cap: [(&str, Value); N]) -> Value {
    Value::Mapping(cap.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

/// Chuỗi hoặc `Null`.
pub(crate) fn chu_hoac_rong(s: Option<&str>) -> Value {
    s.map_or(Value::Null, Value::from)
}

#[cfg(test)]
mod tests {
    use super::{json_gon, json_thut};

    #[test]
    fn ghi_json() {
        let v = serde_yaml_ng::from_str("{b: [1, 2.5, {}], a: \"x\\n\\\"字\", 3: null}").unwrap();
        assert_eq!(
            json_gon(&v).unwrap(),
            "{\"b\":[1,2.5,{}],\"a\":\"x\\n\\\"字\",\"3\":null}\n"
        );
        assert_eq!(
            json_thut(&v).unwrap(),
            "{\n \"b\": [\n  1,\n  2.5,\n  {}\n ],\n \"a\": \"x\\n\\\"字\",\n \"3\": null\n}\n"
        );
    }
}
