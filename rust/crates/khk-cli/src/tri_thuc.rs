//! `khk phong-thuy`, `khk van-khan`, `khk the-co-thu`: bản Rust của `web/phong_thuy_api.py`,
//! `web/van_khan_api.py` và `knowledge/tools/cards.py` (crate `khk-tri-thuc`).
//!
//! - `phong-thuy`, `van-khan`: đầu vào là thân JSON của `POST /api/phong-thuy`, `/api/van-khan`;
//!   kết quả hoặc thân lỗi (`{"ok": false, "error", "ask_user": []}`) như máy chủ Python trả.
//! - `van-khan` nhận thêm khóa `_today` (`YYYY-MM-DD`, chỉ ở lệnh này, không qua web) để cố định
//!   "hôm nay" khi so bộ ca mẫu; không có thì lấy ngày hiện tại theo giờ Việt Nam (UTC+7).
//! - `the-co-thu`: `{"key": ["紫微", …]}` như `cards.py --key`, `{}` hoặc `{"check": true}` như
//!   `cards.py --check`.

use std::time::{SystemTime, UNIX_EPOCH};

use khk_lich::thoi_gian::{Ngay, ngay_cua};
use khk_tri_thuc::api::{self, ApiLoi};
use serde_json::Value;

use crate::{CliError, json_loi};

fn doc(dau_vao: Result<&str, String>) -> Result<Value, Value> {
    dau_vao
        .and_then(|s| serde_json::from_str::<Value>(s).map_err(|e| e.to_string()))
        .map_err(|e| json_loi(&CliError::input(e)))
}

fn loi_api(e: &ApiLoi) -> Value {
    e.body()
        .unwrap_or_else(|| json_loi(&CliError::input(e.to_string())))
}

/// `khk phong-thuy`.
pub(crate) fn phong_thuy(dau_vao: Result<&str, String>) -> Value {
    match doc(dau_vao) {
        Ok(v) => api::phong_thuy(&v).unwrap_or_else(|e| loi_api(&e)),
        Err(e) => e,
    }
}

/// Ngày hôm nay theo giờ Việt Nam (UTC+7).
fn hom_nay() -> Ngay {
    let giay = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    ngay_cua((giay + 7 * 3600).div_euclid(86_400))
}

/// `khk van-khan`.
pub(crate) fn van_khan(dau_vao: Result<&str, String>) -> Value {
    let mut v = match doc(dau_vao) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let mut today = hom_nay();
    if let Some(t) = v.as_object_mut().and_then(|o| o.remove("_today")) {
        match t.as_str().and_then(khk_tri_thuc::van_khan::fromisoformat) {
            Some(d) => today = d,
            None => return json_loi(&CliError::input("_today theo dạng YYYY-MM-DD")),
        }
    }
    api::van_khan(&v, today).unwrap_or_else(|e| loi_api(&e))
}

/// `khk the-co-thu`.
pub(crate) fn the_co_thu(dau_vao: Result<&str, String>) -> Value {
    let v = match doc(dau_vao) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let sai = || {
        json_loi(&CliError::input(
            "đầu vào là {\"key\": [chuỗi…]} hoặc {\"check\": true}",
        ))
    };
    let Value::Object(o) = v else {
        return sai();
    };
    if o.keys().any(|k| k != "key" && k != "check") {
        return sai();
    }
    let keys: Option<Vec<&str>> = match o.get("key") {
        None => Some(Vec::new()),
        Some(Value::Array(a)) => a.iter().map(Value::as_str).collect(),
        Some(_) => None,
    };
    let Some(keys) = keys else {
        return sai();
    };
    if o.get("check").is_some_and(|c| !c.is_boolean()) {
        return sai();
    }
    if keys.is_empty() {
        khk_tri_thuc::the_co_thu::kiem()
    } else {
        khk_tri_thuc::the_co_thu::tra(&keys)
    }
}
