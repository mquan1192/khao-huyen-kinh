//! Lệnh `khk`: bản Rust của các CLI Python trong `skills/*/scripts`.
//!
//! ```text
//! khk <môn> --input <tệp|->   # một yêu cầu JSON, in JSON thụt lề như bản Python, mã thoát 0 / 2
//! khk <môn> --jsonl           # mỗi dòng stdin một yêu cầu, mỗi dòng stdout một kết quả (bộ ca mẫu)
//! ```
//!
//! Lỗi trả `{"ok": false, "error": {"code", "message"}}`, không đoán thay người dùng.
//!
//! Thư viện này giữ bảng môn và cách chạy; `main.rs` chỉ đọc tham số dòng lệnh, còn máy chủ
//! `khk-web` gọi [`chay_mon`] ngay trong tiến trình.

mod am_lich;
mod bat_tu;
mod dich_chung;
mod lich;
mod luc_hao;
mod mai_hoa;
mod py;
mod tam_thuc;
mod tu_vi;

use serde::Serialize;
use serde_json::{Map, Value};

/// Lỗi trả cho người gọi, cùng dạng với bản Python.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct CliError {
    code: String,
    message: String,
}

impl CliError {
    fn input(message: impl Into<String>) -> Self {
        Self {
            code: "INPUT_INVALID".into(),
            message: message.into(),
        }
    }
}

/// Kết quả thành công, đã đổi sang JSON (giữ thứ tự khóa của struct).
pub(crate) type KetQua = Value;

#[derive(Serialize)]
struct Ok<'a, T: Serialize> {
    ok: bool,
    #[serde(flatten)]
    body: &'a T,
}

#[derive(Serialize)]
struct Fail<'a> {
    ok: bool,
    error: &'a CliError,
}

/// Gói kết quả thành `{"ok": true, ...}`.
pub(crate) fn ket_qua<T: Serialize>(body: &T) -> Result<KetQua, CliError> {
    serde_json::to_value(Ok { ok: true, body }).map_err(|e| CliError::input(e.to_string()))
}

type Mon = fn(&Map<String, Value>) -> Result<KetQua, CliError>;

fn mon(ten: &str) -> Option<Mon> {
    match ten {
        "lich" => Some(lich::run),
        "am-lich" => Some(am_lich::run),
        "bat-tu" => Some(bat_tu::run),
        _ => None,
    }
}

/// Môn tự đọc cả văn bản thô (mã lỗi, lời lỗi và kết quả lỗi riêng, như CLI Python của môn đó).
type MonTho = fn(Result<&str, String>) -> Value;

fn mon_tho(ten: &str) -> Option<MonTho> {
    match ten {
        "luc-hao" => Some(luc_hao::run_tho),
        "mai-hoa" => Some(mai_hoa::run_tho),
        "tu-vi" => Some(tu_vi_tho),
        "tam-thuc" => Some(tam_thuc::chay),
        _ => None,
    }
}

/// Câu trả lời riêng của môn khi JSON gốc đọc được nhưng không phải object (bản Python của
/// môn đó trả lỗi có vỏ `schema`, `ask_user` thay vì sập).
fn goc_khong_phai_object(ten: &str) -> Option<KetQua> {
    match ten {
        "bat-tu" => Some(bat_tu::khong_phai_object()),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Chay {
    Doi(Mon),
    Tho(MonTho),
}

fn chay(ten: &str, f: Mon, dau_vao: &str) -> Result<KetQua, CliError> {
    let raw: Value = serde_json::from_str(dau_vao).map_err(|e| CliError::input(e.to_string()))?;
    let Value::Object(obj) = raw else {
        return goc_khong_phai_object(ten)
            .ok_or_else(|| CliError::input("JSON đầu vào phải là object"));
    };
    f(&obj)
}

fn chay_dong(ten: &str, f: Chay, dau_vao: Result<&str, String>) -> Result<KetQua, CliError> {
    match f {
        Chay::Doi(f) => chay(ten, f, dau_vao.map_err(CliError::input)?),
        Chay::Tho(f) => Ok(f(dau_vao)),
    }
}

/// Tử Vi trả lỗi có vỏ riêng (`schema`, `ask_user`); không đọc được tệp vào thì báo `INPUT_INVALID`.
fn tu_vi_tho(dau_vao: Result<&str, String>) -> Value {
    match dau_vao {
        Ok(s) => tu_vi::run(s).unwrap_or_else(|v| v),
        Err(e) => json_loi(&CliError::input(e)),
    }
}

pub(crate) fn json_loi(e: &CliError) -> Value {
    serde_json::to_value(Fail {
        ok: false,
        error: e,
    })
    .unwrap_or(Value::Null)
}

/// Chạy một môn như `khk <ten> --input`: trả kết quả JSON và mã thoát (0 khi đạt, 2 khi lỗi).
///
/// `dau_vao` là văn bản đọc được, hoặc lời lỗi khi không đọc được tệp vào. Trả `None` khi
/// không có môn `ten`.
pub fn chay_dau_vao(ten: &str, dau_vao: Result<&str, String>) -> Option<(Value, u8)> {
    let f = mon(ten)
        .map(Chay::Doi)
        .or_else(|| mon_tho(ten).map(Chay::Tho))?;
    Some(match chay_dong(ten, f, dau_vao) {
        // Môn tự đọc văn bản thô báo lỗi bằng `"ok": false` trong kết quả; mã thoát vẫn là 2.
        Ok(v) => {
            let ma = if v.get("ok") == Some(&Value::Bool(false)) {
                2
            } else {
                0
            };
            (v, ma)
        }
        Err(e) => (json_loi(&e), 2),
    })
}

/// Chạy một môn với văn bản JSON `dau_vao`, đúng như `khk <ten> --input -` in ra: kết quả JSON
/// và mã thoát. Trả `None` khi không có môn `ten`.
pub fn chay_mon(ten: &str, dau_vao: &str) -> Option<(Value, u8)> {
    chay_dau_vao(ten, Ok(dau_vao))
}

/// Có môn `ten` trong lệnh `khk` hay không.
pub fn co_mon(ten: &str) -> bool {
    mon(ten).is_some() || mon_tho(ten).is_some()
}
