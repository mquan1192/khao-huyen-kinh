//! Hành vi của bản phát hành, qua HTTP thật trên cổng loopback:
//!
//! - Không có tính năng `test-hooks` (bản phát hành, `cargo test` mặc định): `KHK_DEBUG_CLOCK`,
//!   `KHK_TEST_NOW` và header `X-KHK-Test-Now` bị bỏ qua, "bây giờ" là đồng hồ máy.
//! - Có `test-hooks` (`cargo test --features test-hooks`): đồng hồ thử có hiệu lực.
//! - Trang tĩnh nhúng trả đúng byte của `web/static`; `KHK_STATIC_DIR` đè được.
//! - `/api/health` báo `release` bằng nội dung `skills/khao-huyen-kinh/VERSION` lúc build.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};

/// Ngày thử, xa hôm nay để không thể trùng đồng hồ máy.
const NGAY_THU: &str = "2001-02-03";

/// Mở máy chủ với các biến cho trước trên một cổng trống (trong runtime tokio của test); trả số
/// cổng.
fn mo(bien: &[(&str, &str)]) -> u16 {
    let mut env: HashMap<String, String> = bien
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    env.insert("KHK_HOST".to_owned(), "127.0.0.1".to_owned());
    env.insert("KHK_PORT".to_owned(), "0".to_owned());
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Một yêu cầu GET (HTTP/1.1, `Connection: close`); trả (mã, header viết thường, thân).
async fn get(port: u16, duong_dan: &str, them: &[(&str, &str)]) -> (u16, String, Vec<u8>) {
    let mut yc = format!("GET {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for (k, v) in them {
        let _ = write!(yc, "{k}: {v}\r\n");
    }
    yc.push_str("\r\n");
    tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
        s.write_all(yc.as_bytes()).expect("gửi");
        let mut tra = Vec::new();
        s.read_to_end(&mut tra).expect("nhận");
        let cuoi = tra
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("hết header");
        let dau = String::from_utf8_lossy(&tra[..cuoi]).to_lowercase();
        let ma = dau
            .split(' ')
            .nth(1)
            .and_then(|m| m.parse().ok())
            .expect("mã");
        (ma, dau, tra[cuoi + 4..].to_vec())
    })
    .await
    .expect("luồng")
}

fn ngay_cua_the(than: &[u8]) -> String {
    let v: serde_json::Value = serde_json::from_slice(than).expect("JSON");
    v["slot"]["date"].as_str().expect("slot.date").to_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn dong_ho_thu() {
    let gio = format!("{NGAY_THU} 10:30");
    let port = mo(&[("KHK_DEBUG_CLOCK", "1"), ("KHK_TEST_NOW", &gio)]);
    let (ma, _, theo_env) = get(port, "/api/hom-nay", &[]).await;
    assert_eq!(ma, 200);
    let (ma, _, theo_header) = get(port, "/api/hom-nay", &[("X-KHK-Test-Now", &gio)]).await;
    assert_eq!(ma, 200);
    if cfg!(feature = "test-hooks") {
        assert_eq!(ngay_cua_the(&theo_env), NGAY_THU);
        assert_eq!(ngay_cua_the(&theo_header), NGAY_THU);
    } else {
        // Bản phát hành: đồng hồ máy, bỏ qua cả biến môi trường lẫn header.
        assert_ne!(ngay_cua_the(&theo_env), NGAY_THU);
        assert_ne!(ngay_cua_the(&theo_header), NGAY_THU);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn trang_tinh_nhung_va_ghi_de() {
    let tep = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../web/static/index.html"
    );
    let goc = std::fs::read(tep).expect("web/static/index.html");

    // Giao diện cũ (web/static) chỉ phục vụ ở KHK_GIAO_DIEN=cu; mặc định là giao diện mới.
    let port = mo(&[("KHK_GIAO_DIEN", "cu")]);
    let (ma, dau, than) = get(port, "/", &[]).await;
    assert_eq!(ma, 200);
    assert_eq!(than, goc);
    assert!(dau.contains("content-type: text/html; charset=utf-8"));
    assert!(dau.contains("cache-control: no-cache"));
    let etag = dau
        .lines()
        .find_map(|l| l.strip_prefix("etag: "))
        .expect("etag")
        .to_owned();
    let (ma, _, than) = get(port, "/index.html", &[("If-None-Match", &etag)]).await;
    assert_eq!(ma, 304);
    assert_eq!(than, b"");
    assert_eq!(get(port, "/../server.py", &[]).await.0, 404);
    assert_eq!(get(port, "/khong-co", &[]).await.0, 404);

    // KHK_STATIC_DIR: đọc từ thư mục khác trên đĩa.
    let thu_muc = std::env::temp_dir().join(format!("khk-web-tinh-{}", std::process::id()));
    std::fs::create_dir_all(&thu_muc).expect("thư mục tạm");
    std::fs::write(thu_muc.join("index.html"), b"<p>thu</p>").expect("ghi");
    let port = mo(&[
        ("KHK_GIAO_DIEN", "cu"),
        ("KHK_STATIC_DIR", thu_muc.to_str().expect("UTF-8")),
    ]);
    let (ma, _, than) = get(port, "/", &[]).await;
    assert_eq!(ma, 200);
    assert_eq!(than, b"<p>thu</p>");
    assert_eq!(get(port, "/app.js", &[]).await.0, 404);
    let _ = std::fs::remove_dir_all(&thu_muc);
}

#[tokio::test(flavor = "multi_thread")]
async fn health_bao_release() {
    let version = include_str!("../../../../skills/khao-huyen-kinh/VERSION").trim();
    let port = mo(&[]);
    let (ma, _, than) = get(port, "/api/health", &[]).await;
    assert_eq!(ma, 200);
    let v: serde_json::Value = serde_json::from_slice(&than).expect("JSON");
    assert_eq!(v["release"], version);
    assert_eq!(v["ok"], true);
}
