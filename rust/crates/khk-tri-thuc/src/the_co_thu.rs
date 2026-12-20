//! Thẻ tri thức cổ thư (`knowledge/cards.yaml`): tra theo sao, thập thần; kiểm cấu trúc.
//!
//! Bản Rust của `knowledge/tools/cards.py` (trừ `--verify-online`, cần mạng).

use std::collections::BTreeSet;

use serde_json::{Value, json};

const REQUIRED: [&str; 9] = [
    "id",
    "mon",
    "keys",
    "kind",
    "source_id",
    "page",
    "locator",
    "quote",
    "vi",
];

fn du_lieu() -> &'static Value {
    crate::du_lieu::the_co_thu()
}

fn doc() -> &'static Value {
    &du_lieu()["doc"]
}

fn cards() -> &'static [Value] {
    doc()["cards"].as_array().map_or(&[], Vec::as_slice)
}

/// `str(v)` của Python cho các giá trị trong thẻ (chuỗi, số, `None`).
fn str_py(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "None".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => if *b { "True" } else { "False" }.into(),
        Some(v) => v.to_string(),
    }
}

fn truthy(v: Option<&Value>) -> bool {
    crate::py::truthy(v)
}

/// `validate`: lỗi cấu trúc của bộ thẻ (rỗng là đạt).
pub fn validate() -> Vec<String> {
    let mut errs = Vec::new();
    let works: Vec<&str> = du_lieu()["works"]
        .as_array()
        .map_or_default(|a| a.iter().filter_map(Value::as_str).collect());
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for c in cards() {
        let cid = c
            .get("id")
            .map_or_else(|| "?".to_string(), |v| str_py(Some(v)));
        if seen.contains(&cid) {
            errs.push(format!("{cid}: id trùng"));
        }
        seen.insert(cid.clone());
        for k in REQUIRED {
            if !truthy(c.get(k)) {
                errs.push(format!("{cid}: thiếu {k}"));
            }
        }
        if !c
            .get("source_id")
            .and_then(Value::as_str)
            .is_some_and(|x| works.contains(&x))
        {
            errs.push(format!(
                "{cid}: source_id không có trong sources/works.yaml"
            ));
        }
        if !matches!(
            c.get("mon").and_then(Value::as_str),
            Some("tu_vi" | "bat_tu")
        ) {
            errs.push(format!("{cid}: mon lạ"));
        }
        if truthy(c.get("unpunctuated")) {
            if !str_py(Some(c.get("page").unwrap_or(&json!("")))).contains("四庫全書本") {
                errs.push(format!(
                    "{cid}: unpunctuated chỉ dùng cho bản Tứ Khố không chấm câu"
                ));
            }
        } else if !str_py(Some(c.get("quote").unwrap_or(&json!("")))).ends_with('。') {
            errs.push(format!("{cid}: quote phải là câu trọn vẹn"));
        }
    }
    let tr = doc().get("translation");
    let reviewed = tr.and_then(|t| t.get("reviewed")) == Some(&Value::Bool(true));
    let note = tr
        .and_then(|t| t.get("note"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !reviewed && !note.contains("chưa") {
        errs.push("translation: thiếu ghi chú trạng thái hiệu đính".into());
    }
    errs
}

/// `lookup`: các thẻ có ít nhất một khóa trong `keys`, theo thứ tự trong tệp.
pub fn lookup(keys: &[&str]) -> Vec<Value> {
    cards()
        .iter()
        .filter(|c| {
            c["keys"].as_array().is_some_and(|ks| {
                ks.iter()
                    .any(|k| k.as_str().is_some_and(|k| keys.contains(&k)))
            })
        })
        .cloned()
        .collect()
}

/// Khóa của mọi thẻ: cặp (môn, khóa), mỗi cặp một lần, theo thứ tự trong tệp (cho ô chọn của web).
pub fn cac_khoa() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = Vec::new();
    for c in cards() {
        let mon = c["mon"].as_str().unwrap_or_default();
        for k in c["keys"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !v.iter().any(|(m, x)| m == mon && x == k) {
                v.push((mon.to_owned(), k.to_owned()));
            }
        }
    }
    v
}

/// Kết quả `cards.py --key …`: bản dịch (trạng thái hiệu đính) và các thẻ khớp.
pub fn tra(keys: &[&str]) -> Value {
    json!({"translation": doc()["translation"], "cards": lookup(keys)})
}

/// Kết quả `cards.py --check`: `ok`, số thẻ, danh sách lỗi.
pub fn kiem() -> Value {
    let errs = validate();
    json!({"ok": errs.is_empty(), "cards": cards().len(), "errors": errs})
}

#[cfg(test)]
mod tests {
    use super::{kiem, lookup};

    #[test]
    fn bo_the_hop_le() {
        let r = kiem();
        assert_eq!(r["ok"], true, "{r}");
        assert_ne!(lookup(&["紫微"]).len(), 0);
        assert_eq!(lookup(&["không có"]).len(), 0);
    }
}
