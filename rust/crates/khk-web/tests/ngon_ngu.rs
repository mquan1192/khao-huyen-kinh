//! Chọn ngôn ngữ qua HTTP thật: cookie `qm_lang` đổi trang, đoạn và tài sản; không có cookie thì vẫn là
//! tiếng Việt; bộ nhớ đệm không trộn các ngôn ngữ; mọi câu của trang và của các đoạn mẫu có bản dịch.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_ngon_ngu::{Ngu, dich_html, dich_html_ghi_thieu};
use khk_web::{CauHinh, May};

/// Trang có phần chữ được dịch hết. `/ve` có thư mục sách, để tiếng Việt.
const TRANG: [&str; 13] = [
    "/",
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
    "/mong-diem",
    "/cong-cu",
];

fn mo() -> u16 {
    let env = HashMap::from([
        ("KHK_HOST".to_owned(), "127.0.0.1".to_owned()),
        ("KHK_PORT".to_owned(), "0".to_owned()),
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

#[tokio::test(flavor = "multi_thread")]
async fn moi_cau_co_ban_dich() {
    let port = mo();
    let mut html = Vec::new();
    for t in TRANG {
        html.push((t, lay(port, t, "").await.2));
    }
    for (phan, than) in [
        ("la-so", "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026"),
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

/// Chữ La-tinh được đứng trong bản Nhật: tên riêng, đơn vị, mã báo lỗi viết hoa có gạch dưới.
const LA_TINH: &str = "KHK QMystic GitHub Google Android iPhone Safari Markdown Mermaid Obsidian Typora VS Code \
    md cm UTC Tokyo Wikisource iztro calendar google com Tiếng Việt English Khảo Huyền Kinh Nhật Nguyệt \
    Rust API JPL DE Apache Q Kit";

/// Từ tiếng Việt không dấu ("Xem", "Sao") lọt qua phép dò dấu, nên soát thêm bằng bản Nhật.
#[tokio::test(flavor = "multi_thread")]
async fn ban_nhat_khong_sot_chu_khong_dau() {
    let port = mo();
    let cho: Vec<&str> = LA_TINH.split_whitespace().collect();
    // Văn khấn, giải mộng và thư mục sách để tiếng Việt trong đợt này.
    for t in TRANG
        .iter()
        .filter(|t| !matches!(**t, "/van-khan" | "/ve" | "/mong-diem"))
    {
        let html = dich_html(&lay(port, t, "").await.2, Ngu::Ja);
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
        assert!(sot.is_empty(), "{t}: {sot:#?}");
    }
}
