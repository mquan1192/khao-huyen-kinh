//! Lệnh `khk`: bản Rust của các CLI Python trong `skills/*/scripts`.
//!
//! ```text
//! khk <môn> --input <tệp|->   # một yêu cầu JSON, in JSON thụt lề như bản Python, mã thoát 0 / 2
//! khk <môn> --jsonl           # mỗi dòng stdin một yêu cầu, mỗi dòng stdout một kết quả (bộ ca mẫu)
//! ```
//!
//! Lỗi trả `{"ok": false, "error": {"code", "message"}}`, không đoán thay người dùng.

mod bat_tu;
mod lich;
mod py;

use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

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
        "bat-tu" => Some(bat_tu::run),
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

fn chay(ten: &str, f: Mon, dau_vao: &str) -> Result<KetQua, CliError> {
    let raw: Value = serde_json::from_str(dau_vao).map_err(|e| CliError::input(e.to_string()))?;
    let Value::Object(obj) = raw else {
        return goc_khong_phai_object(ten)
            .ok_or_else(|| CliError::input("JSON đầu vào phải là object"));
    };
    f(&obj)
}

fn json_loi(e: &CliError) -> Value {
    serde_json::to_value(Fail {
        ok: false,
        error: e,
    })
    .unwrap_or(Value::Null)
}

fn huong_dan() -> ExitCode {
    let mut err = io::stderr().lock();
    // Không ghi được ra stderr thì cũng không còn cách báo nào khác.
    let _ = writeln!(
        err,
        "cách dùng: khk <môn> --input <tệp|-> | khk <môn> --jsonl\nmôn: lich, bat-tu"
    );
    ExitCode::from(64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(f) = args.first().and_then(|m| mon(m)) else {
        return huong_dan();
    };
    let mut out = io::stdout().lock();
    match args.get(1).map(String::as_str) {
        Some("--jsonl") => {
            for dong in io::stdin().lock().lines() {
                let Ok(dong) = dong else {
                    return ExitCode::from(1);
                };
                let v = chay(&args[0], f, &dong).unwrap_or_else(|e| json_loi(&e));
                if writeln!(out, "{v}").is_err() {
                    return ExitCode::from(1);
                }
            }
            ExitCode::SUCCESS
        }
        Some("--input") => {
            let Some(nguon) = args.get(2) else {
                return huong_dan();
            };
            let dau_vao = if nguon == "-" {
                let mut s = String::new();
                io::stdin().read_to_string(&mut s).map(|_| s)
            } else {
                std::fs::read_to_string(nguon)
            };
            let (v, ma) = match dau_vao
                .map_err(|e| CliError::input(e.to_string()))
                .and_then(|s| chay(&args[0], f, &s))
            {
                // Môn có vỏ lỗi riêng (schema, ask_user) trả `ok: false` qua nhánh `Ok`.
                Ok(v) => {
                    let ma = if v.get("ok") == Some(&Value::Bool(false)) {
                        2
                    } else {
                        0
                    };
                    (v, ma)
                }
                Err(e) => (json_loi(&e), 2),
            };
            let text = serde_json::to_string_pretty(&v).unwrap_or_default();
            if writeln!(out, "{text}").is_err() {
                return ExitCode::from(1);
            }
            ExitCode::from(ma)
        }
        _ => huong_dan(),
    }
}
