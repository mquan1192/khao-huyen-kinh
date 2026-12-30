//! Máy chủ `khk-web`: cùng API và trang tĩnh với `server.py` + `khk_api.py`, nhưng tính
//! ngay trong tiến trình bằng các crate Rust (qua `khk_cli::chay_mon`) thay vì chạy CLI Python.
//! Các API ghép (`xem-ngay`, `lich-thang`, `bat-trach`, `xuat-md`, `van-khan`, `phong-thuy`), thẻ
//! "Hôm nay" và lịch ngày ở module `ghep`, port từ các tệp cùng tên trong `web/`.
//!
//! Các lớp phòng vệ giữ như bản Python: mã truy cập và khóa khi dò mã, giới hạn tần suất theo IP và
//! trần chung, trần kết nối, thời gian chờ socket, trần phép tính chạy cùng lúc, bộ đệm kết quả,
//! CORS, header bảo mật (CSP không có mã nội tuyến), log không có query string hay thân yêu cầu.

mod api;
mod bo_dem;
pub mod cau_hinh;
mod ghep;
pub mod ket_noi;
mod phong_ve;
mod so;
mod tai_san;
mod tinh;
mod xu_ly;

use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tokio::net::TcpSocket;

pub use cau_hinh::CauHinh;
pub use ket_noi::{KetNoi, NhanKetNoi};
pub use xu_ly::May;

/// Bộ định tuyến: một hàm xử lý cho mọi đường dẫn và phương thức; có khai báo đăng nhập thì thêm các đường
/// dẫn của `qid-client`.
pub fn ung_dung(may: Arc<May>) -> Router {
    let app = Router::new().fallback(xu_ly::xu_ly);
    let app = match &may.cau_hinh().dang_nhap {
        // `/auth/*` và `/api/me` của qid-client, đi qua cùng giới hạn, header bảo mật và log của trang.
        Some(d) => app.merge(
            d.qid
                .routes()
                .layer(from_fn_with_state(Arc::clone(&may), xu_ly::xu_ly_dang_nhap)),
        ),
        None => app,
    };
    app.with_state(may)
}

/// Địa chỉ lắng nghe cho `KHK_HOST`, `KHK_PORT`: ưu tiên IPv4 như `HTTPServer` (`AF_INET`) của
/// Python; `""` là mọi địa chỉ IPv4.
///
/// # Errors
///
/// Lỗi phân giải tên máy.
pub fn dia_chi(cfg: &CauHinh) -> std::io::Result<SocketAddr> {
    let host = if cfg.host.is_empty() {
        "0.0.0.0"
    } else {
        cfg.host.as_str()
    };
    let cac: Vec<SocketAddr> = (host, cfg.port).to_socket_addrs()?.collect();
    cac.iter()
        .find(|a| a.is_ipv4())
        .or_else(|| cac.first())
        .copied()
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "không phân giải được KHK_HOST",
            )
        })
}

/// Mở cổng nghe (hàng chờ 64 như `request_queue_size` của bản Python).
///
/// # Errors
///
/// Lỗi mở socket hoặc cổng đã bận.
pub fn mo_cong(dia_chi: SocketAddr) -> std::io::Result<tokio::net::TcpListener> {
    let s = if dia_chi.is_ipv4() {
        TcpSocket::new_v4()?
    } else {
        TcpSocket::new_v6()?
    };
    s.set_reuseaddr(true)?;
    s.bind(dia_chi)?;
    s.listen(64)
}

/// Chạy máy chủ trên cổng đã mở cho tới khi nhận Ctrl+C hoặc SIGTERM.
///
/// # Errors
///
/// Lỗi vào / ra của máy chủ.
pub async fn chay(cong: tokio::net::TcpListener, may: Arc<May>) -> std::io::Result<()> {
    let cfg = may.cau_hinh();
    let sao_luu = cfg
        .dang_nhap
        .as_ref()
        .map(|d| tokio::spawn(sao_luu_hang_ngay(Arc::clone(&d.so))));
    let nhan = NhanKetNoi::new(
        cong,
        cfg.ket_noi_toi_da,
        Duration::try_from_secs_f64(cfg.cho_doc_ghi).unwrap_or(Duration::MAX),
    );
    let app = ung_dung(may).into_make_service_with_connect_info::<KetNoi>();
    let kq = axum::serve(nhan, app)
        .with_graceful_shutdown(tin_hieu_dung())
        .await;
    if let Some(s) = sao_luu {
        s.abort();
    }
    kq
}

/// Mỗi giờ xem đã có bản sao của ngày hôm nay chưa; chưa có thì chép sổ của mọi người.
async fn sao_luu_hang_ngay(so: Arc<so::KhoSo>) {
    let mut nhip = tokio::time::interval(Duration::from_secs(3600));
    loop {
        nhip.tick().await;
        let so = Arc::clone(&so);
        let kq = tokio::task::spawn_blocking(move || so.sao_luu(xu_ly::ngay_viet_nam())).await;
        if let Ok(Err(e)) = kq {
            xu_ly::log(&format!("ERROR sao lưu sổ: {}", e.kind()));
        }
    }
}

async fn tin_hieu_dung() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = term => {},
    }
}
