//! Đăng nhập chung qua HTTP thật, với một nơi đăng nhập không trả lời (cổng 1): khi tắt thì trang như cũ;
//! khi bật thì `/auth/*`, `/api/me` có đủ header bảo mật, giới hạn tần suất và kiểm nguồn yêu cầu; trang vẫn
//! mở được khi nơi đăng nhập hỏng. Đăng nhập trọn vòng thử bằng `qid-fake` của repo `qid`
//! (`docs/rust/GIAO_DIEN.md` mục 23).

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};

const QID: [(&str, &str); 4] = [
    ("QID_CLIENT_ID", "khk"),
    ("QID_CLIENT_SECRET", "thu"),
    ("QID_ISSUER", "http://localhost:1/"),
    ("QID_REDIRECT_URL", "http://localhost/auth/callback"),
];

fn mo(bien: &[&[(&str, &str)]]) -> u16 {
    let mut env: HashMap<String, String> = bien
        .concat()
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    env.insert("KHK_PORT".to_owned(), "0".to_owned());
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Trả (mã, header viết thường, thân).
async fn gui(port: u16, dong: &str, them: &str) -> (u16, String, String) {
    let yc = format!(
        "{dong} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 0\r\n{them}\r\n"
    );
    tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
        s.write_all(yc.as_bytes()).expect("gửi");
        let mut tra = String::new();
        s.read_to_string(&mut tra).expect("đọc");
        let (dau, than) = tra.split_once("\r\n\r\n").expect("hết header");
        let ma = dau[9..12].parse().expect("mã");
        (ma, dau.to_lowercase(), than.to_owned())
    })
    .await
    .expect("luồng")
}

#[tokio::test(flavor = "multi_thread")]
async fn tat_thi_nhu_cu() {
    let port = mo(&[]);
    let (_, dau, than) = gui(port, "GET /la-so", "").await;
    assert!(!than.contains("/auth/") && !than.contains("tai-khoan"));
    assert!(dau.contains("referrer-policy: no-referrer"));
    for d in ["/auth/login", "/auth/qid.js", "/api/me"] {
        assert_eq!(gui(port, &format!("GET {d}"), "").await.0, 404, "{d}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bat_ma_chua_moi_khach() {
    let port = mo(&[&QID]);
    let (_, dau, than) = gui(port, "GET /la-so", "").await;
    assert!(than.contains("<script src=\"/auth/qid.js\" defer></script>"));
    assert!(than.contains("popovertarget=\"tai-khoan\""));
    assert!(!than.contains("/auth/login"), "khách chưa thấy nút");
    assert!(dau.contains("referrer-policy: same-origin"));
    // HTML giữ trong bộ đệm được, nên phải giống nhau với mọi người xem.
    let co_cookie = gui(port, "GET /la-so", "Cookie: __Host-qid_session=x\r\n").await;
    assert_eq!(co_cookie.2, than);
}

#[tokio::test(flavor = "multi_thread")]
async fn duong_dan_dang_nhap_qua_lop_bao_ve() {
    let port = mo(&[&QID]);
    let (ma, dau, than) = gui(port, "GET /api/me", "").await;
    assert_eq!(ma, 200);
    assert!(than.contains("\"signed_in\":false"), "{than}");
    for h in [
        "cache-control: no-store",
        "x-content-type-options: nosniff",
        "content-security-policy: default-src 'self'",
        "x-robots-tag: noindex",
        "server: khk",
    ] {
        assert!(dau.contains(h), "thiếu {h}: {dau}");
    }
    // Nơi đăng nhập hỏng: báo 503, trang vẫn mở được.
    let (ma, dau, _) = gui(port, "GET /auth/login?next=/la-so", "").await;
    assert_eq!(ma, 503);
    assert_eq!(dau.matches("content-security-policy").count(), 1, "{dau}");
    assert_eq!(gui(port, "GET /", "").await.0, 200);
    // Đăng xuất chỉ nhận yêu cầu từ chính trang.
    for (goc, mong) in [
        ("http://localhost", 200),
        ("null", 403),
        ("https://khac.qhome.cloud", 403),
    ] {
        let (ma, _, _) = gui(port, "POST /auth/logout", &format!("Origin: {goc}\r\n")).await;
        assert_eq!(ma, mong, "{goc}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn nut_cho_khach_ve_dung_trang() {
    let port = mo(&[&QID, &[("KHK_LOGIN_BUTTON", "1")]]);
    for (d, next) in [
        ("/", "/"),
        ("/la-so", "/la-so"),
        ("/lich?nam=2027", "/lich"),
    ] {
        let (_, _, than) = gui(port, &format!("GET {d}"), "").await;
        assert!(
            than.contains(&format!("href=\"/auth/login?next={next}\"")),
            "{d}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn dem_vao_gioi_han_tan_suat() {
    let port = mo(&[&QID, &[("KHK_RATE_PER_MIN", "1")]]);
    assert_eq!(gui(port, "GET /api/me", "").await.0, 200);
    assert_eq!(gui(port, "GET /api/me", "").await.0, 429);
}
