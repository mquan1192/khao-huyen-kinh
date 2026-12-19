//! Lệnh `khk`: bản Rust của các CLI Python trong `skills/*/scripts`.
//!
//! ```text
//! khk <môn> --input <tệp|->   # một yêu cầu JSON, in JSON thụt lề như bản Python, mã thoát 0 / 2
//! khk <môn> --jsonl           # mỗi dòng stdin một yêu cầu, mỗi dòng stdout một kết quả (bộ ca mẫu)
//! ```
//!
//! Lỗi trả `{"ok": false, "error": {"code", "message"}}`, không đoán thay người dùng.

mod am_lich;
mod lich;
mod py;
mod tu_vi;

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
        "am-lich" => Some(am_lich::run),
        _ => None,
    }
}

/// Môn có dạng lỗi riêng (thêm trường như `schema`, `ask_user`): nhận chuỗi JSON, `Err` là JSON
/// lỗi đầy đủ.
type MonRieng = fn(&str) -> Result<KetQua, KetQua>;

fn mon_rieng(ten: &str) -> Option<MonRieng> {
    match ten {
        "tu-vi" => Some(tu_vi::run),
        _ => None,
    }
}

/// Bộ chạy một yêu cầu của môn `ten`; `Err` là JSON lỗi (mã thoát 2).
type BoChay = Box<dyn Fn(&str) -> Result<KetQua, KetQua>>;

fn bo_chay(ten: &str) -> Option<BoChay> {
    if let Some(g) = mon_rieng(ten) {
        return Some(Box::new(g));
    }
    let f = mon(ten)?;
    Some(Box::new(move |s| chay(f, s).map_err(|e| json_loi(&e))))
}

fn chay(f: Mon, dau_vao: &str) -> Result<KetQua, CliError> {
    let raw: Value = serde_json::from_str(dau_vao).map_err(|e| CliError::input(e.to_string()))?;
    let Value::Object(obj) = raw else {
        return Err(CliError::input("JSON đầu vào phải là object"));
    };
    f(&obj)
}

pub(crate) fn json_loi(e: &CliError) -> Value {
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
        "cách dùng: khk <môn> --input <tệp|-> | khk <môn> --jsonl\nmôn: lich"
    );
    ExitCode::from(64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(f) = args.first().and_then(|m| bo_chay(m)) else {
        return huong_dan();
    };
    let mut out = io::stdout().lock();
    match args.get(1).map(String::as_str) {
        Some("--jsonl") => {
            for dong in io::stdin().lock().lines() {
                let Ok(dong) = dong else {
                    return ExitCode::from(1);
                };
                let v = f(&dong).unwrap_or_else(|v| v);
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
                .map_err(|e| json_loi(&CliError::input(e.to_string())))
                .and_then(|s| f(&s))
            {
                Ok(v) => (v, 0),
                Err(v) => (v, 2),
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
