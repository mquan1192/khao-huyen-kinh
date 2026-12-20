//! Giao diện mới (`KHK_GIAO_DIEN=moi`) qua HTTP thật trên cổng loopback:
//!
//! - đủ mười trang, không mã nội tuyến, `ETag` và 304; đường dẫn tệp cũ trả 404; `/api/*` giữ nguyên;
//! - mặc định (`cu`) không mở trang mới;
//! - `KHK_BASE_PATH` áp cho mọi liên kết;
//! - tài sản `/a/*`: brotli, gzip hoặc bản gốc theo `Accept-Encoding`, `Vary`, `immutable`, 304;
//! - (`--features test-hooks`) Trang chủ khớp `/api/hom-nay` và `/api/lich-ngay` ở một giờ thử cố định;
//!   mọi thuật ngữ trên trang có trong từ điển.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};

const TRANG: [&str; 10] = [
    "/",
    "/la-so",
    "/chon-ngay",
    "/lich",
    "/van-khan",
    "/phong-thuy",
    "/tu-dien",
    "/hoi",
    "/cong-cu",
    "/ve",
];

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

/// Một yêu cầu GET; trả (mã, header viết thường, thân).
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

async fn trang(port: u16, duong_dan: &str, them: &[(&str, &str)]) -> String {
    let (ma, dau, than) = get(port, duong_dan, them).await;
    assert_eq!(ma, 200, "{duong_dan}");
    assert!(
        dau.contains("content-type: text/html; charset=utf-8"),
        "{duong_dan}"
    );
    String::from_utf8(than).expect("UTF-8")
}

fn header<'a>(dau: &'a str, ten: &str) -> Option<&'a str> {
    let mau = format!("{ten}: ");
    dau.lines().find_map(|l| l.strip_prefix(mau.as_str()))
}

/// Giá trị của mọi thuộc tính `ten="..."`.
fn gia_tri<'a>(html: &'a str, ten: &str) -> Vec<&'a str> {
    let mau = format!(" {ten}=\"");
    html.match_indices(&mau)
        .filter_map(|(i, _)| {
            let dau = i + mau.len();
            html[dau..].find('"').map(|j| &html[dau..dau + j])
        })
        .collect()
}

fn khong_noi_tuyen(html: &str, duong_dan: &str) {
    assert!(!html.contains("<style"), "{duong_dan}");
    assert!(!html.contains(" style="), "{duong_dan}");
    for (i, _) in html.match_indices("<script") {
        assert!(
            html[i..].starts_with("<script src=\""),
            "{duong_dan}: script nội tuyến"
        );
    }
    for ten in ["onclick=", "onload=", "onerror=", "javascript:"] {
        assert!(!html.contains(ten), "{duong_dan}: {ten}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn du_trang_moi() {
    let port = mo(&[("KHK_GIAO_DIEN", "moi")]);
    for duong_dan in TRANG {
        let (ma, dau, than) = get(port, duong_dan, &[]).await;
        assert_eq!(ma, 200, "{duong_dan}");
        assert_eq!(
            header(&dau, "cache-control"),
            Some("no-cache"),
            "{duong_dan}"
        );
        let html = String::from_utf8(than).expect("UTF-8");
        khong_noi_tuyen(&html, duong_dan);
        for muc in [
            "Trang chủ",
            "Lá số",
            "Chọn ngày",
            "Lịch",
            "Văn khấn",
            "Phong thủy",
            "Từ điển",
            "Hỏi một việc",
            "Công cụ khác",
            "Về QMystic",
            "Thêm",
        ] {
            assert!(
                html.contains(&format!(">{muc}<")),
                "{duong_dan}: thiếu mục {muc}"
            );
        }
        for dich in TRANG {
            assert!(
                gia_tri(&html, "href").contains(&dich),
                "{duong_dan}: thiếu liên kết {dich}"
            );
        }
        let etag = header(&dau, "etag").expect("etag").to_owned();
        assert_eq!(
            get(port, duong_dan, &[("If-None-Match", &etag)]).await.0,
            304,
            "{duong_dan}"
        );
    }
    let tc = trang(port, "/", &[]).await;
    assert!(tc.contains("class=\"tile fx-spot\""));
    assert_eq!(tc.matches("class=\"tile fx-spot\"").count(), 6);
    assert!(tc.contains("Trong ngày"));
    for cu in [
        "/index.html",
        "/app.js",
        "/hom-nay.html",
        "/glossary-data.js",
        "/nha-cua",
        "/tra-cuu",
        "/a/khong-co.0123456789.css",
    ] {
        assert_eq!(get(port, cu, &[]).await.0, 404, "{cu}");
    }
    let (ma, _, than) = get(port, "/api/health", &[]).await;
    assert_eq!(ma, 200);
    assert!(String::from_utf8_lossy(&than).contains("\"ok\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn mac_dinh_giao_dien_cu() {
    let port = mo(&[]);
    let tc = trang(port, "/", &[]).await;
    assert!(!tc.contains("class=\"tile fx-spot\""));
    assert_eq!(get(port, "/la-so", &[]).await.0, 404);
    // Tài sản của giao diện mới không phục vụ ở chế độ cũ.
    let moi = mo(&[("KHK_GIAO_DIEN", "moi")]);
    let html = trang(moi, "/", &[]).await;
    let css = gia_tri(&html, "href")
        .into_iter()
        .find(|h| h.starts_with("/a/"))
        .expect("tài sản")
        .to_owned();
    assert_eq!(get(port, &css, &[]).await.0, 404);
}

#[tokio::test(flavor = "multi_thread")]
async fn lien_ket_theo_khk_base_path() {
    let port = mo(&[("KHK_GIAO_DIEN", "moi"), ("KHK_BASE_PATH", "/khk/")]);
    let (ma, dau, _) = get(port, "/khk", &[]).await;
    assert_eq!(ma, 301);
    assert_eq!(header(&dau, "location"), Some("/khk/"));
    for duong_dan in TRANG {
        let url = format!("/khk{duong_dan}");
        let html = trang(port, &url, &[]).await;
        for gt in gia_tri(&html, "href")
            .into_iter()
            .chain(gia_tri(&html, "src"))
        {
            assert!(
                gt.starts_with("/khk/") || gt.starts_with('#') || gt.starts_with("https://"),
                "{url}: {gt}"
            );
        }
        assert!(html.contains("data-goc=\"/khk/\""));
        // Mọi tài sản trong trang mở được dưới tiền tố.
        for gt in gia_tri(&html, "href")
            .into_iter()
            .chain(gia_tri(&html, "src"))
        {
            if gt.starts_with("/khk/a/") {
                assert_eq!(get(port, gt, &[]).await.0, 200, "{gt}");
            }
        }
    }
    let tc = trang(port, "/khk/", &[]).await;
    for gt in gia_tri(&tc, "data-tu-dien")
        .into_iter()
        .chain(gia_tri(&tc, "data-chu-han"))
    {
        assert!(gt.starts_with("/khk/a/"), "{gt}");
        assert_eq!(get(port, gt, &[]).await.0, 200, "{gt}");
    }
    assert_eq!(get(port, "/khk/api/health", &[]).await.0, 200);
}

/// Đuôi tệp (sau dấu chấm cuối).
fn duoi(url: &str) -> &str {
    url.rsplit('.').next().unwrap_or_default()
}

fn giai_br(b: &[u8]) -> Vec<u8> {
    let mut ra = Vec::new();
    brotli::BrotliDecompress(&mut &b[..], &mut ra).expect("brotli");
    ra
}

fn giai_gz(b: &[u8]) -> Vec<u8> {
    let mut ra = Vec::new();
    flate2::read::GzDecoder::new(b)
        .read_to_end(&mut ra)
        .expect("gzip");
    ra
}

#[tokio::test(flavor = "multi_thread")]
async fn tai_san_nen_san() {
    let port = mo(&[("KHK_GIAO_DIEN", "moi")]);
    let html = trang(port, "/", &[]).await;
    let mut ds: Vec<String> = gia_tri(&html, "href")
        .into_iter()
        .chain(gia_tri(&html, "src"))
        .filter(|h| h.starts_with("/a/"))
        .map(str::to_owned)
        .collect();
    ds.sort();
    ds.dedup();
    assert!(ds.iter().any(|d| duoi(d) == "css") && ds.iter().any(|d| duoi(d) == "js"));
    for url in &ds {
        let ten = url.rsplit('/').next().expect("tên");
        let phan: Vec<&str> = ten.split('.').collect();
        assert!(
            phan.len() >= 3 && phan[phan.len() - 2].len() == 10,
            "tên băm: {ten}"
        );
        let (ma, dau, goc) = get(port, url, &[("Accept-Encoding", "identity")]).await;
        assert_eq!(ma, 200, "{url}");
        assert_eq!(
            header(&dau, "cache-control"),
            Some("public, max-age=31536000, immutable")
        );
        assert_eq!(header(&dau, "vary"), Some("accept-encoding"));
        assert_eq!(header(&dau, "content-encoding"), None);
        let etag_goc = header(&dau, "etag").expect("etag").to_owned();
        let anh = duoi(url) == "svg" && goc.len() < 1024;
        for (nhan, ma_hoa, giai) in [
            ("gzip, deflate, br", "br", giai_br as fn(&[u8]) -> Vec<u8>),
            ("gzip", "gzip", giai_gz as fn(&[u8]) -> Vec<u8>),
        ] {
            let (ma, dau, than) = get(port, url, &[("Accept-Encoding", nhan)]).await;
            assert_eq!(ma, 200, "{url}");
            match header(&dau, "content-encoding") {
                Some(e) => {
                    assert_eq!(e, ma_hoa, "{url} {nhan}");
                    assert_eq!(giai(&than), goc, "{url} {nhan}");
                    let etag = header(&dau, "etag").expect("etag");
                    assert_ne!(etag, etag_goc);
                    assert_eq!(
                        get(
                            port,
                            url,
                            &[("Accept-Encoding", nhan), ("If-None-Match", etag)]
                        )
                        .await
                        .0,
                        304
                    );
                }
                // Tệp rất nhỏ: bản nén không nhỏ hơn nên chỉ có bản gốc.
                None => assert!(anh, "{url}: không có bản {ma_hoa}"),
            }
        }
        assert_eq!(
            get(port, url, &[("If-None-Match", &etag_goc)]).await.0,
            304,
            "{url}"
        );
    }
    // Băm sai: 404.
    let sai = ds[0].replacen('.', ".x", 1);
    assert_eq!(get(port, &sai, &[]).await.0, 404);
}

/// Trang chủ ở giờ thử cố định: các trường chính khớp `/api/hom-nay` và `/api/lich-ngay`.
#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread")]
async fn trang_chu_khop_api() {
    use serde_json::Value;

    let gio = "2026-12-19 08:30";
    let port = mo(&[
        ("KHK_GIAO_DIEN", "moi"),
        ("KHK_DEBUG_CLOCK", "1"),
        ("KHK_TEST_NOW", gio),
    ]);
    let html = trang(port, "/", &[]).await;
    let (_, _, the) = get(port, "/api/hom-nay", &[]).await;
    let the: Value = serde_json::from_slice(&the).expect("JSON");
    let (_, _, lich) = get(port, "/api/lich-ngay?date=2026-12-19", &[]).await;
    let lich: Value = serde_json::from_slice(&lich).expect("JSON");
    let s = |v: &Value| v.as_str().expect("chuỗi").to_owned();
    let gz = &the["ganzhi"];
    let mut can: Vec<String> = Vec::new();
    for k in ["year", "month", "day", "hour"] {
        can.push(s(&gz[k]["vi"]));
        can.push(format!("data-h=\"{}\"", s(&gz[k]["han"])));
    }
    let lunar = &the["lunar"];
    can.push(format!("<b>{}/{}</b>", lunar["day"], lunar["month"]));
    can.push(format!("Giờ {}", s(&the["slot"]["branch_vi"])));
    let st = &the["solar_term"];
    can.push(s(&st["current"]["vi"]));
    can.push(s(&st["next"]["vi"]));
    let pt = (st["progress"].as_f64().expect("progress") * 100.0).round();
    can.push(format!("{pt}%"));
    let mh = &the["mai_hoa"];
    can.push(s(&mh["main"]["vi"]));
    can.push(format!(
        "biến {} · hào {}",
        s(&mh["changed"]["vi"]),
        mh["moving_line"]
    ));
    let qm = &the["qimen"];
    can.push(format!("{} {} cục", s(&qm["dun_vi"]), qm["ju"]));
    can.push(s(&the["boundaries"]["note"]));
    can.push(s(&lich["than"]["vi"]));
    can.push(format!("trực {}", s(&lich["truc"]["vi"])));
    for x in &can {
        assert!(html.contains(x.as_str()), "trang chủ thiếu {x:?}");
    }
    assert!(html.contains(">19<") && html.contains("Thứ Bảy") && html.contains("tháng 12 · 2026"));
    assert!(html.contains("href=\"/van-khan?bai=mung_mot_ram&amp;ngay=2026-12-23\""));
    // Mọi thuật ngữ có gạch chấm đều có trong từ điển (tên hoặc tên khác).
    let tu_dien: Value = serde_json::from_str(include_str!(
        "../../../../web/giao-dien/du-lieu/tu-dien.json"
    ))
    .expect("JSON");
    let mut ten: Vec<String> = Vec::new();
    for m in tu_dien["muc"].as_array().expect("muc") {
        ten.push(s(&m[1]).to_lowercase());
        ten.extend(
            m[5].as_array()
                .expect("aka")
                .iter()
                .map(|a| s(a).to_lowercase()),
        );
    }
    for t in gia_tri(&html, "data-t") {
        assert!(
            ten.contains(&t.to_lowercase()),
            "thuật ngữ không có trong từ điển: {t}"
        );
    }
}
