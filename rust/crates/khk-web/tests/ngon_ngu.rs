//! Chọn ngôn ngữ qua HTTP thật: cookie `qm_lang` đổi trang, đoạn và tài sản; không có cookie thì vẫn là
//! tiếng Việt; bộ nhớ đệm không trộn các ngôn ngữ; mọi câu của trang và của các đoạn mẫu có bản dịch.
//!
//! Trang chủ đổi theo canh giờ (quẻ giờ, Kỳ Môn, việc nên làm), nên phần soát bản dịch chạy bằng đồng hồ thử
//! (`--features test-hooks`): [`GIO_CO_DINH`] cho các trang, [`cac_gio`] cho Trang chủ. Kết quả không phụ thuộc
//! giờ chạy test.

#[cfg(feature = "test-hooks")]
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

#[cfg(feature = "test-hooks")]
use khk_ngon_ngu::{Ngu, dich_html, dich_html_ghi_thieu};
use khk_web::{CauHinh, May};

/// Giờ của đồng hồ thử cho các trang (không có `test-hooks` thì máy chủ bỏ qua).
const GIO_CO_DINH: &str = "2026-12-22 12:30";

/// Trang có phần chữ được dịch hết. `/ve` có thư mục sách, để tiếng Việt.
#[cfg(feature = "test-hooks")]
const TRANG: [&str; 15] = [
    "/la-so",
    "/chon-ngay",
    "/lich",
    "/van-khan",
    "/phong-thuy",
    "/tu-dien",
    "/hoi",
    "/hop-tuoi",
    "/nhac-ngay",
    "/khuon-mat",
    "/khoa-hoc",
    "/mong-diem",
    "/cong-cu",
    "/so-cua-toi",
    "/hom-nay-cua-toi",
];

fn mo() -> u16 {
    let env = HashMap::from([
        // Đăng nhập bật (nơi đăng nhập không có thật) để soát cả phần tài khoản trên thanh trên.
        ("QID_CLIENT_ID".to_owned(), "khk".to_owned()),
        ("QID_CLIENT_SECRET".to_owned(), "thu".to_owned()),
        ("QID_ISSUER".to_owned(), "http://localhost:1/".to_owned()),
        (
            "QID_REDIRECT_URL".to_owned(),
            "http://localhost/auth/callback".to_owned(),
        ),
        ("KHK_LOGIN_BUTTON".to_owned(), "1".to_owned()),
        (
            "KHK_STATE_DIR".to_owned(),
            concat!(env!("CARGO_TARGET_TMPDIR"), "/ngon-ngu").to_owned(),
        ),
        ("KHK_HOST".to_owned(), "127.0.0.1".to_owned()),
        ("KHK_PORT".to_owned(), "0".to_owned()),
        ("KHK_DEBUG_CLOCK".to_owned(), "1".to_owned()),
        ("KHK_TEST_NOW".to_owned(), GIO_CO_DINH.to_owned()),
        // Trang chủ được gọi vài trăm lần từ một địa chỉ.
        ("KHK_RATE_PER_MIN".to_owned(), "1000000".to_owned()),
    ]);
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Trả (mã, header viết thường, thân).
async fn gui(port: u16, dong: &str, them: &str, than: &str) -> (u16, String, String) {
    let yc = format!(
        "{dong} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Length: {}\r\n{them}\r\n{than}",
        than.len()
    );
    tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
        s.write_all(yc.as_bytes()).expect("gửi");
        let mut tra = Vec::new();
        s.read_to_end(&mut tra).expect("đọc");
        let tra = String::from_utf8(tra).expect("UTF-8");
        let (dau, than) = tra.split_once("\r\n\r\n").expect("hết header");
        let ma = dau[9..12].parse().expect("mã");
        (ma, dau.to_lowercase(), than.to_owned())
    })
    .await
    .expect("luồng")
}

async fn lay(port: u16, duong_dan: &str, cookie: &str) -> (u16, String, String) {
    gui(port, &format!("GET {duong_dan}"), cookie, "").await
}

fn etag(dau: &str) -> &str {
    dau.lines()
        .find_map(|d| d.strip_prefix("etag: "))
        .expect("etag")
}

#[tokio::test(flavor = "multi_thread")]
async fn cookie_doi_ngon_ngu() {
    let port = mo();
    let goc = lay(port, "/tu-dien", "").await;
    assert!(goc.2.contains("<html lang=\"vi\""));
    assert!(goc.1.contains("vary: accept-encoding, cookie"), "{}", goc.1);
    // Mã lạ và `vi` cho đúng bản gốc, từng byte.
    for c in ["Cookie: qm_lang=vi\r\n", "Cookie: qm_lang=xx\r\n"] {
        assert_eq!(lay(port, "/tu-dien", c).await.2, goc.2);
    }
    let en = lay(port, "/tu-dien", "Cookie: a=1; qm_lang=en\r\n").await;
    let ja = lay(port, "/tu-dien", "Cookie: qm_lang=ja\r\n").await;
    assert!(en.2.contains("<html lang=\"en\"") && en.2.contains("Glossary"));
    assert!(ja.2.contains("<html lang=\"ja\"") && ja.2.contains("用語集"));
    assert!(etag(&goc.1) != etag(&en.1) && etag(&en.1) != etag(&ja.1));
    // Xin lại sau khi đã nhớ bản dịch: vẫn đúng ngôn ngữ.
    assert_eq!(lay(port, "/tu-dien", "").await.2, goc.2);
    // Ba nút giữ tên bằng chính ngôn ngữ đó ở mọi bản.
    for t in [&goc.2, &en.2, &ja.2] {
        for nut in ["Tiếng Việt", "English", "日本語"] {
            assert!(t.contains(nut), "thiếu nút {nut}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn tai_san_theo_ngon_ngu() {
    let port = mo();
    let en = lay(port, "/tu-dien", "Cookie: qm_lang=en\r\n").await.2;
    let url: Vec<&str> = en
        .split('"')
        .filter(|s| s.contains("/a/") && s.contains("?nn=en-"))
        .collect();
    assert!(url.iter().any(|u| u.contains(".js?")), "{url:?}");
    assert!(url.iter().any(|u| u.contains(".json?")), "{url:?}");
    for u in url {
        let (ma, dau, dich) = lay(port, u, "").await;
        assert_eq!(ma, 200, "{u}");
        assert!(dau.contains("immutable"), "{u}");
        let goc = lay(port, u.split('?').next().expect("đường dẫn"), "").await;
        assert_eq!(goc.0, 200);
        if u.contains("tu-dien") && u.contains(".json") {
            assert_ne!(dich, goc.2, "{u}");
        }
    }
}

/// Các canh giờ đủ để Trang chủ hiện mọi quẻ giờ và mọi dạng câu theo ngày: 30 ngày liền, mỗi ngày 12 canh
/// (số quẻ lặp theo 24 ngày); rồi cả năm, mỗi ngày một canh, canh lùi dần.
#[cfg(feature = "test-hooks")]
fn cac_gio() -> Vec<String> {
    let mut gio = Vec::new();
    let mut thu_tu = 0;
    for (thang, so_ngay) in (1..).zip([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
        for ngay in 1..=so_ngay {
            for canh in 0..12 {
                if thu_tu < 30 || canh == thu_tu % 12 {
                    gio.push(format!("2026-{thang:02}-{ngay:02} {:02}:30", canh * 2));
                }
            }
            thu_tu += 1;
        }
    }
    // Tháng nhuận: không có ô Quẻ giờ.
    gio.push("2028-06-30 08:30".to_owned());
    gio
}

/// Trang chủ ở mọi canh giờ của [`cac_gio`], tách theo ô; ô giống nhau chỉ giữ một.
#[cfg(feature = "test-hooks")]
async fn o_trang_chu(port: u16) -> BTreeSet<String> {
    let mut viec = tokio::task::JoinSet::new();
    let gio = cac_gio();
    for nhom in gio.chunks(gio.len().div_ceil(8)) {
        let nhom = nhom.to_vec();
        viec.spawn(async move {
            let mut o = BTreeSet::new();
            for g in nhom {
                let (ma, _, t) = lay(port, "/", &format!("X-KHK-Test-Now: {g}\r\n")).await;
                assert_eq!(ma, 200, "{g}");
                o.extend(t.split_inclusive("</article>").map(str::to_owned));
            }
            o
        });
    }
    viec.join_all().await.into_iter().flatten().collect()
}

#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread")]
async fn trang_chu_moi_canh_gio_co_ban_dich() {
    let o = o_trang_chu(mo()).await;
    let que: BTreeSet<&str> = o
        .iter()
        .flat_map(|h| h.split('"'))
        .filter(|s| s.starts_with("Quẻ ") && s.ends_with(" động"))
        .collect();
    // Hào động và quẻ dưới cùng lấy từ một tổng, nên quẻ giờ chỉ ra nửa số 64 × 6 cặp (quẻ, hào động).
    assert_eq!(que.len(), 64 * 6 / 2);
    for ngu in [Ngu::En, Ngu::Ja] {
        let mut thieu = BTreeSet::new();
        for h in &o {
            thieu.extend(dich_html_ghi_thieu(h, ngu).1);
        }
        assert!(thieu.is_empty(), "{}: {thieu:#?}", ngu.ma());
    }
    let sot: BTreeSet<String> = o
        .iter()
        .flat_map(|h| la_tinh_sot(&dich_html(h, Ngu::Ja)))
        .collect();
    assert!(sot.is_empty(), "{sot:#?}");
}

#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread")]
async fn moi_cau_co_ban_dich() {
    let port = mo();
    let mut html = Vec::new();
    for t in TRANG {
        html.push((t, lay(port, t, "").await.2));
    }
    for (phan, than) in [
        ("la-so", "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026"),
        // Sinh trước 1968 (lưu ý âm lịch UTC+8).
        ("la-so", "cal=solar&d=21&m=4&y=1964&t=14%3A00&g=nam&qy=2026"),
        // Đã hết 12 đại hạn; chưa tới tuổi khởi hạn; ngày mà lịch miền Nam trước 1975 ghi khác.
        ("la-so", "cal=solar&d=21&m=4&y=1902&t=14%3A00&g=nam&qy=2026"),
        ("la-so", "cal=solar&d=21&m=4&y=2026&t=14%3A00&g=nam&qy=2026"),
        ("la-so", "cal=solar&d=30&m=1&y=1968&t=14%3A00&g=nam&qy=2026"),
        // Người trên 80 tuổi, không rõ giờ sinh: dãy đại vận dài hơn tám vận.
        ("la-so", "cal=solar&d=21&m=4&y=1930&g=nam&kg=1&qy=2026"),
        // Không rõ giờ sinh: ngày thường và ngày giao tiết (Lập Hạ 06/05/1990).
        ("la-so", "cal=solar&d=21&m=4&y=1990&g=nam&kg=1"),
        ("la-so", "cal=solar&d=21&m=4&y=1990&g=n%E1%BB%AF&kg=1"),
        ("la-so", "cal=solar&d=6&m=5&y=1990&g=nam&kg=1"),
        // Dưới 16 tuổi: lời báo không lưu.
        ("la-so", "cal=solar&d=6&m=5&y=2020&g=nam&kg=1"),
        ("diem-la", ""),
    ] {
        let dong = format!("POST /phan/{phan}");
        let them = "X-KHK-Phan: 1\r\nContent-Type: application/x-www-form-urlencoded\r\n";
        let (ma, _, t) = gui(port, &dong, them, than).await;
        if phan == "la-so" {
            assert_eq!(ma, 200, "{phan}");
        }
        html.push((phan, t));
    }
    for ngu in [Ngu::En, Ngu::Ja] {
        for (ten, h) in &html {
            let (_, thieu, _) = dich_html_ghi_thieu(h, ngu);
            assert!(thieu.is_empty(), "{ten} ({}): {thieu:#?}", ngu.ma());
        }
    }
}

#[cfg(feature = "test-hooks")]
/// Chữ La-tinh được đứng trong bản Nhật: tên riêng, đơn vị, mã báo lỗi viết hoa có gạch dưới, mã ngôn ngữ.
const LA_TINH: &str = "KHK QMystic GitHub Google Android iPhone Safari Markdown Mermaid Obsidian Typora VS Code \
    md cm kWh dB UTC Tokyo Wikisource iztro calendar google com Tiếng Việt English Khảo Huyền Kinh Nhật Nguyệt \
    Rust API JPL DE Apache Q Kit JA";

/// Từ La-tinh ngoài [`LA_TINH`] còn trong phần chữ của trang tiếng Nhật.
#[cfg(feature = "test-hooks")]
fn la_tinh_sot(html: &str) -> Vec<String> {
    let cho: Vec<&str> = LA_TINH.split_whitespace().collect();
    let mut sot = Vec::new();
    let mut trong_script = false;
    for khuc in html.split('<').skip(1) {
        let (the, chu) = khuc.split_once('>').unwrap_or((khuc, ""));
        if the.starts_with("script") || the.starts_with("style") {
            trong_script = true;
        } else if the.starts_with('/') {
            trong_script = false;
        }
        if trong_script || the.contains("translate=\"no\"") {
            continue;
        }
        for tu in chu.split(|c: char| !c.is_alphabetic() || c > '\u{1eff}') {
            if tu.chars().count() > 1 && !cho.contains(&tu) && tu != "quot" && tu != "amp" {
                sot.push(format!("{tu} trong: {chu}"));
            }
        }
    }
    sot
}

/// Từ tiếng Việt không dấu ("Xem", "Sao") lọt qua phép dò dấu, nên soát thêm bằng bản Nhật.
#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread")]
async fn ban_nhat_khong_sot_chu_khong_dau() {
    let port = mo();
    // Văn khấn, giải mộng và thư mục sách để tiếng Việt trong đợt này.
    for t in TRANG
        .iter()
        .filter(|t| !matches!(**t, "/van-khan" | "/ve" | "/mong-diem"))
    {
        let sot = la_tinh_sot(&dich_html(&lay(port, t, "").await.2, Ngu::Ja));
        assert!(sot.is_empty(), "{t}: {sot:#?}");
    }
}
