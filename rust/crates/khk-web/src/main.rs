//! `khk-web`: máy chủ web + API của KHK (thay `web/server.py`).
//!
//! ```text
//! khk-web                         # http://127.0.0.1:8787
//! KHK_TOKEN=bi-mat khk-web        # bắt buộc mã truy cập cho /api/*
//! ```
//!
//! Biến môi trường như `web/server.py` (`KHK_HOST`, `KHK_PORT`, `KHK_TOKEN`, ...), thêm
//! `KHK_STATIC_DIR` (đọc trang tĩnh từ thư mục này thay cho bản `web/static` nhúng lúc build, để
//! sửa giao diện không cần build lại). Tệp chạy không cần thư mục repo.

use std::collections::HashMap;
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Arc;

use khk_web::{CauHinh, May};

fn bao(dong: &str) {
    let _ = writeln!(std::io::stderr().lock(), "{dong}");
}

fn main() -> ExitCode {
    let env: HashMap<String, String> = std::env::vars_os()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.to_string_lossy().into_owned(),
            )
        })
        .collect();
    let cfg = match CauHinh::tu_env(&env).and_then(|c| c.kiem().map(|()| c)) {
        Ok(c) => c,
        Err(e) => {
            bao(&e.to_string());
            return ExitCode::from(1);
        }
    };
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            bao(&format!("không khởi động được tokio: {e}"));
            return ExitCode::from(1);
        }
    };
    rt.block_on(async move {
        let cong = match khk_web::dia_chi(&cfg).and_then(khk_web::mo_cong) {
            Ok(c) => c,
            Err(e) => {
                bao(&format!(
                    "không mở được cổng {}:{}: {e}",
                    cfg.host, cfg.port
                ));
                return ExitCode::from(1);
            }
        };
        let (host, port) = cong.local_addr().map_or_else(
            |_| (cfg.host.clone(), cfg.port),
            |a| (a.ip().to_string(), a.port()),
        );
        let can_ma = if cfg.token.is_some() {
            "  [cần KHK_TOKEN]"
        } else {
            ""
        };
        bao(&format!(
            "KHK web/API đang chạy: http://{host}:{port}  (Ctrl+C để dừng){can_ma}"
        ));
        #[cfg(feature = "test-hooks")]
        if cfg.dong_ho_thu.is_some() {
            bao(
                "CẢNH BÁO: đồng hồ thử đang bật (bản build có test-hooks, không dùng để phát hành)",
            );
        }
        match khk_web::chay(cong, Arc::new(May::new(cfg))).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                bao(&format!("máy chủ dừng vì lỗi: {e}"));
                ExitCode::from(1)
            }
        }
    })
}
