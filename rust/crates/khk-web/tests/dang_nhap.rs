//! Đăng nhập chung qua HTTP thật, với một nơi đăng nhập không trả lời (cổng 1): khi tắt thì trang như cũ;
//! khi bật thì `/auth/*`, `/api/me` có đủ header bảo mật, giới hạn tần suất và kiểm nguồn yêu cầu; trang vẫn
//! mở được khi nơi đăng nhập hỏng. Đăng nhập trọn vòng thử bằng `qid-fake` của repo `qid`
//! (`docs/rust/GIAO_DIEN.md` mục 23).

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};

const QID: [(&str, &str); 5] = [
    ("QID_CLIENT_ID", "khk"),
    ("QID_CLIENT_SECRET", "thu"),
    ("QID_ISSUER", "http://localhost:1/"),
    ("QID_REDIRECT_URL", "http://localhost/auth/callback"),
    (
        "KHK_STATE_DIR",
        concat!(env!("CARGO_TARGET_TMPDIR"), "/dang-nhap"),
    ),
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
    gui_than(port, dong, them, "").await
}

async fn gui_than(port: u16, dong: &str, them: &str, than: &str) -> (u16, String, String) {
    let yc = format!(
        "{dong} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: {}\r\n{them}\r\n{than}",
        than.len()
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
    assert!(!dau.contains("frame-src"));
    for d in [
        "/auth/login",
        "/auth/qid.js",
        "/api/me",
        "/so-cua-toi",
        "/api/so-cua-toi",
        "/hom-nay-cua-toi",
        "/api/hom-nay-cua-toi",
    ] {
        assert_eq!(gui(port, &format!("GET {d}"), "").await.0, 404, "{d}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bat_ma_chua_moi_khach() {
    let port = mo(&[&QID]);
    let (_, dau, than) = gui(port, "GET /la-so", "").await;
    assert!(than.contains("<script src=\"/auth/qid.js\" defer></script>"));
    assert!(than.contains("aria-controls=\"tai-khoan\""));
    assert!(!than.contains("/auth/login"), "khách chưa thấy nút");
    assert!(dau.contains("referrer-policy: same-origin"));
    assert!(dau.contains("; frame-src 'self' http://localhost:1; frame-ancestors"));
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
    // Khung ẩn của `qid.js` dừng ở đây: header của trang không được đè, nếu không khung bị chặn.
    let (ma, dau, _) = gui(port, "GET /auth/silent-done", "").await;
    assert_eq!(ma, 200);
    assert!(
        dau.contains("content-security-policy: default-src 'none'; frame-ancestors 'self'\r\n")
    );
    assert!(dau.contains("x-frame-options: sameorigin"));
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

const SO: &str = "/api/so-cua-toi";
const JSON: &str = "Content-Type: application/json\r\n";
const GOC: &str = "Origin: http://localhost\r\n";

#[tokio::test(flavor = "multi_thread")]
async fn so_can_dang_nhap_va_dung_nguon() {
    let port = mo(&[&QID, &[("KHK_SITE_URL", "https://a.vn")]]);
    let (ma, dau, than) = gui(port, &format!("GET {SO}"), "").await;
    assert_eq!(ma, 401);
    assert!(than.contains("SIGNED_OUT") && dau.contains("cache-control: no-store"));
    // Bản không có `test-hooks`, hoặc không bật đồng hồ thử, không nhận người thử.
    let gia = "X-KHK-Test-User: a\r\n";
    assert_eq!(gui(port, &format!("GET {SO}"), gia).await.0, 401);
    let xoa = r#"{"viec":"xoa-het"}"#;
    for (goc, mong) in [
        ("", 403),
        ("Origin: https://khac.qhome.cloud\r\n", 403),
        (GOC, 401),
    ] {
        let them = format!("{JSON}{goc}");
        let (ma, _, _) = gui_than(port, &format!("POST {SO}"), &them, xoa).await;
        assert_eq!(ma, mong, "{goc}");
    }
    // Trang không có dữ liệu của ai và không vào kết quả tìm kiếm, kể cả khi trang mở cho Google.
    let (ma, dau, than) = gui(port, "GET /so-cua-toi", "").await;
    assert_eq!(ma, 200);
    assert!(dau.contains("x-robots-tag: noindex"));
    assert!(than.contains("id=\"so-mau\""));
    assert!(!gui(port, "GET /la-so", "").await.1.contains("x-robots-tag"));
    assert!(
        !gui(port, "GET /sitemap.xml", "")
            .await
            .2
            .contains("so-cua-toi")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn ket_qua_la_so_co_nut_luu() {
    let form = "Content-Type: application/x-www-form-urlencoded\r\nX-KHK-Phan: 1\r\n";
    let gio = "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam";
    let khong_gio = "cal=solar&d=21&m=4&y=1990&kg=1&g=nam";
    let tre = "cal=solar&d=21&m=4&y=2020&t=14%3A00&g=nam";
    let co = mo(&[&QID]);
    for (than, luu) in [(gio, true), (khong_gio, true), (tre, false)] {
        let (ma, _, html) = gui_than(co, "POST /phan/la-so", form, than).await;
        assert_eq!(ma, 200);
        assert_eq!(html.contains("data-so="), luu, "{than}");
        assert_eq!(html.contains("dưới 16 tuổi"), !luu, "{than}");
        assert!(!html.contains("/auth/login"), "khách chưa thấy nút");
    }
    let tat = mo(&[]);
    let (_, _, html) = gui_than(tat, "POST /phan/la-so", form, gio).await;
    assert!(!html.contains("ls-luu"));
}

/// Người thử qua header `X-KHK-Test-User`, chỉ có ở bản build với `test-hooks`.
#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread")]
async fn luu_doc_tai_xoa() {
    let port = mo(&[&QID, &[("KHK_DEBUG_CLOCK", "1")]]);
    let ai = |a: &str| format!("{JSON}{GOC}X-KHK-Test-User: {a}\r\n");
    let gui_viec = format!("POST {SO}");
    let get = format!("GET {SO}");
    let het = r#"{"viec":"xoa-het"}"#;
    gui_than(port, &gui_viec, &ai("a"), het).await;
    let luu = r#"{"viec":"luu","ten":"<b>Mẹ</b>","nhap":{"cal":"solar","d":"21","m":"4","y":"1960","t":"23:10","late":"next_day","g":"nữ"}}"#;
    let (ma, dau, than) = gui_than(port, &gui_viec, &ai("a"), luu).await;
    assert_eq!(ma, 200, "{than}");
    assert!(dau.contains("cache-control: no-store"));
    let (_, _, than) = gui(port, &get, &ai("a")).await;
    let v: serde_json::Value = serde_json::from_str(&than).expect("JSON");
    assert_eq!(v["so"]["la_so"][0]["ten"], "<b>Mẹ</b>");
    assert_eq!(v["so"]["la_so"][0]["nhap"]["late"], "next_day");
    // Người khác không thấy.
    let (_, _, than) = gui(port, &get, &ai("b")).await;
    assert!(than.contains("\"la_so\":[]"), "{than}");
    let (_, dau, than) = gui(port, &format!("{get}?tai=1"), &ai("a")).await;
    assert!(dau.contains("content-disposition: attachment") && than.contains("Mẹ"));
    // Lịch sử và Nhắc ngày: ghi được, số bản cũ thì bị từ chối.
    let xem = r#"{"viec":"xem","muc":"la-so","la_so":1}"#;
    let (_, _, than) = gui_than(port, &gui_viec, &ai("a"), xem).await;
    assert!(than.contains(r#""lich_su":[]"#), "tắt sẵn: {than}");
    let bat = r#"{"viec":"ghi-lich-su","bat":true}"#;
    gui_than(port, &gui_viec, &ai("a"), bat).await;
    let (_, _, than) = gui_than(port, &gui_viec, &ai("a"), xem).await;
    assert!(than.contains(r#""muc":"la-so""#), "{than}");
    let nhac = r#"{"viec":"nhac","ban":0,"o":[["ram","1"],["gten","ông nội"]]}"#;
    assert_eq!(gui_than(port, &gui_viec, &ai("a"), nhac).await.0, 200);
    let (ma, _, than) = gui_than(port, &gui_viec, &ai("a"), nhac).await;
    assert!(ma == 409 && than.contains("STALE"), "{than}");
    for hong in [
        "",
        "{}",
        r#"{"viec":"la"}"#,
        r#"{"viec":"xoa","id":1,"sub":"b"}"#,
    ] {
        assert_eq!(
            gui_than(port, &gui_viec, &ai("a"), hong).await.0,
            400,
            "{hong}"
        );
    }
    assert_eq!(gui_than(port, &gui_viec, &ai("a"), het).await.0, 200);
    let (_, _, than) = gui(port, &get, &ai("a")).await;
    assert!(than.contains("\"la_so\":[]"));
}

#[tokio::test(flavor = "multi_thread")]
async fn hom_nay_cua_toi_trang_chung_va_phan_rieng() {
    let port = mo(&[&QID]);
    let (ma, dau, than) = gui(port, "GET /hom-nay-cua-toi", "").await;
    assert_eq!(ma, 200);
    assert!(dau.contains("x-robots-tag: noindex"));
    assert_eq!(than.matches("class=\"hn-ngay\"").count(), 14);
    let co_cookie = gui(
        port,
        "GET /hom-nay-cua-toi",
        "Cookie: __Host-qid_session=x\r\n",
    )
    .await;
    assert_eq!(co_cookie.2, than, "trang giống nhau với mọi người xem");
    let (ma, _, than) = gui(port, "GET /api/hom-nay-cua-toi", "").await;
    assert!(ma == 401 && than.contains("SIGNED_OUT"), "{than}");
}

#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread")]
async fn hom_nay_cua_toi_theo_so() {
    // 05/01/2027 là ngày Giáp Thân.
    let port = mo(&[
        &QID,
        &[
            ("KHK_DEBUG_CLOCK", "1"),
            ("KHK_TEST_NOW", "2027-01-05 08:00"),
        ],
    ]);
    let ai = |a: &str| format!("{JSON}{GOC}X-KHK-Test-User: {a}\r\n");
    let viec = format!("POST {SO}");
    let get = "GET /api/hom-nay-cua-toi";
    gui_than(port, &viec, &ai("hn"), r#"{"viec":"xoa-het"}"#).await;
    let (ma, dau, than) = gui(port, get, &ai("hn")).await;
    assert!(ma == 200 && dau.contains("cache-control: no-store"));
    assert!(than.contains("Sổ chưa có ai"), "{than}");
    for v in [
        r#"{"viec":"luu","ten":"<i>Vợ</i>","nhap":{"cal":"solar","d":"12","m":"8","y":"1986","t":"09:00","g":"nữ"}}"#,
        r#"{"viec":"luu","ten":"Ba","nhap":{"cal":"solar","d":"5","m":"5","y":"1964","kg":"1","g":"nam"}}"#,
        // Dòng giỗ thứ hai đang gõ dở: bỏ qua, không làm hỏng cả danh sách.
        r#"{"viec":"nhac","ban":0,"o":[["ram","1"],["gten","ông nội"],["gd","12"],["gm","12"],["gten","bà"],["gd","45"],["gm",""]]}"#,
    ] {
        let (ma, _, than) = gui_than(port, &viec, &ai("hn"), v).await;
        assert_eq!(ma, 200, "{than}");
    }
    let (_, _, than) = gui(port, get, &ai("hn")).await;
    for c in [
        "Hôm nay xung tuổi &lt;i&gt;Vợ&lt;/i&gt;",
        "Bính Dần · 41 tuổi mụ",
        "Hợp tuổi Ba",
        "Giỗ ông nội",
        "Rằm tháng Chạp",
        "không có giờ sinh nên không có đại hạn",
    ] {
        assert!(than.contains(c), "thiếu {c}: {than}");
    }
    assert!(!than.contains("<i>Vợ"));
    let (_, _, gon) = gui(port, &format!("{get}?gon=1"), &ai("hn")).await;
    assert!(gon.starts_with("<a class=\"hn-loi qid-in xau\""), "{gon}");
    let (_, _, khac) = gui(port, get, &ai("hn-khac")).await;
    assert!(!khac.contains("Vợ"));
    let en = format!("{}Cookie: qm_lang=en\r\n", ai("hn"));
    let (_, _, than) = gui(port, get, &en).await;
    assert!(
        than.contains("Today clashes with &lt;i&gt;Vợ&lt;/i&gt;"),
        "{than}"
    );
    gui_than(port, &viec, &ai("hn"), r#"{"viec":"xoa-het"}"#).await;
}
