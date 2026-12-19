//! Lệnh `khk`: bản Rust của các CLI Python trong `skills/*/scripts`.
//!
//! ```text
//! khk <môn> --input <tệp|->   # một yêu cầu JSON, in JSON thụt lề như bản Python, mã thoát 0 / 2
//! khk <môn> --jsonl           # mỗi dòng stdin một yêu cầu, mỗi dòng stdout một kết quả (bộ ca mẫu)
//! ```
//!
//! Bảng môn và cách chạy nằm ở thư viện `khk_cli` (`lib.rs`).

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    khk_cli::chay_lenh(&args)
}
