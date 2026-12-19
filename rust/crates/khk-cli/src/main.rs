//! Lệnh `khk`: bản Rust của các CLI Python trong `skills/*/scripts`.
//!
//! ```text
//! khk <môn> --input <tệp|->   # một yêu cầu JSON, in JSON thụt lề như bản Python, mã thoát 0 / 2
//! khk <môn> --jsonl           # mỗi dòng stdin một yêu cầu, mỗi dòng stdout một kết quả (bộ ca mẫu)
//! ```
//!
//! Bảng môn và cách chạy nằm ở thư viện `khk_cli` (`lib.rs`).

use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

fn huong_dan() -> ExitCode {
    let mut err = io::stderr().lock();
    // Không ghi được ra stderr thì cũng không còn cách báo nào khác.
    let _ = writeln!(
        err,
        "cách dùng: khk <môn> --input <tệp|-> | khk <môn> --jsonl\nmôn: lich, bat-tu, luc-hao, mai-hoa"
    );
    ExitCode::from(64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(ten) = args.first().filter(|m| khk_cli::co_mon(m)) else {
        return huong_dan();
    };
    let mut out = io::stdout().lock();
    match args.get(1).map(String::as_str) {
        Some("--jsonl") => {
            for dong in io::stdin().lock().lines() {
                let Ok(dong) = dong else {
                    return ExitCode::from(1);
                };
                let Some((v, _)) = khk_cli::chay_mon(ten, &dong) else {
                    return huong_dan();
                };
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
            let Some((v, ma)) =
                khk_cli::chay_dau_vao(ten, dau_vao.as_deref().map_err(ToString::to_string))
            else {
                return huong_dan();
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
