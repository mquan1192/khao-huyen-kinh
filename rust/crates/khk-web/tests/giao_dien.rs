//! Giao diện mới (`KHK_GIAO_DIEN=moi`) qua HTTP thật trên cổng loopback:
//!
//! - đủ mười hai trang, không mã nội tuyến, `ETag` và 304; đường dẫn tệp cũ trả 404; `/api/*` giữ nguyên;
//! - mặc định (`cu`) không mở trang mới;
//! - `KHK_BASE_PATH` áp cho mọi liên kết;
//! - tài sản `/a/*`: brotli, gzip hoặc bản gốc theo `Accept-Encoding`, `Vary`, `immutable`, 304;
//! - trang và đoạn `/phan/*` nén lúc gửi theo `Accept-Encoding`; `/` cuối, trang không có, 429 và
//!   `GET /phan/<ten>` khi trình duyệt xin HTML; mã truy cập không có JavaScript gửi bằng POST;
//! - (`--features test-hooks`) Trang chủ khớp `/api/hom-nay` và `/api/lich-ngay` ở một giờ thử cố định;
//!   mọi thuật ngữ trên trang có trong từ điển.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};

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
    "/mong-diem",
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
    gui(port, &format!("GET {duong_dan}"), them, "").await
}

/// `POST` biểu mẫu (không có JS: không có header `X-KHK-Phan`, trừ khi `them` có).
async fn post(
    port: u16,
    duong_dan: &str,
    them: &[(&str, &str)],
    than: &str,
) -> (u16, String, Vec<u8>) {
    let mut h = vec![("Content-Type", "application/x-www-form-urlencoded")];
    h.extend_from_slice(them);
    gui(port, &format!("POST {duong_dan}"), &h, than).await
}

/// Một yêu cầu HTTP; trả (mã, header viết thường, thân).
async fn gui(port: u16, dong: &str, them: &[(&str, &str)], than: &str) -> (u16, String, Vec<u8>) {
    let mut yc = format!("{dong} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for (k, v) in them {
        let _ = write!(yc, "{k}: {v}\r\n");
    }
    if dong.starts_with("POST") {
        let _ = write!(yc, "Content-Length: {}\r\n", than.len());
    }
    yc.push_str("\r\n");
    yc.push_str(than);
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
        // Kinh luân ở mọi trang: đúng hai canvas trang trí.
        assert_eq!(
            html.matches("<canvas class=\"kinh-luan ").count(),
            2,
            "{duong_dan}"
        );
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
    assert!(tc.contains("class=\"tile\""));
    assert_eq!(tc.matches("class=\"tile\"").count(), 6);
    assert!(tc.contains("Trong ngày"));
    // Tệp của web/static vẫn phục vụ (dashboard qhome.cloud dùng /assets/*, thẻ nhúng /hom-nay.html);
    // /index.html chuyển về Trang chủ mới.
    for tep in [
        "/app.js",
        "/hom-nay.html",
        "/glossary-data.js",
        "/assets/brand/pwa-192.png",
    ] {
        assert_eq!(get(port, tep, &[]).await.0, 200, "{tep}");
    }
    let (ma, dau, _) = get(port, "/index.html", &[]).await;
    assert_eq!(ma, 308);
    assert!(
        dau.contains("location: /\r\n") || dau.contains("location: /\n"),
        "{dau}"
    );
    let (_, dau, _) = get(port, "/assets/brand/pwa-192.png", &[]).await;
    assert!(dau.contains("access-control-allow-origin: *"));
    for khong in [
        "/nha-cua",
        "/tra-cuu",
        "/a/khong-co.0123456789.css",
        "/../server.py",
    ] {
        assert_eq!(get(port, khong, &[]).await.0, 404, "{khong}");
    }
    let (ma, _, than) = get(port, "/api/health", &[]).await;
    assert_eq!(ma, 200);
    assert!(String::from_utf8_lossy(&than).contains("\"ok\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn giao_dien_cu_khi_dat_cu() {
    // Mặc định là giao diện mới; KHK_GIAO_DIEN=cu phục vụ web/static như trước.
    let mac_dinh = mo(&[]);
    assert!(trang(mac_dinh, "/", &[]).await.contains("id=\"troi\""));
    assert_eq!(get(mac_dinh, "/la-so", &[]).await.0, 200);
    let port = mo(&[("KHK_GIAO_DIEN", "cu")]);
    let tc = trang(port, "/", &[]).await;
    assert!(!tc.contains("id=\"troi\""));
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

const HTML: (&str, &str) = ("Accept", "text/html,application/xhtml+xml,*/*;q=0.8");

#[tokio::test(flavor = "multi_thread")]
async fn trang_va_doan_nen_luc_gui() {
    let port = mo(&[("KHK_GIAO_DIEN", "moi")]);
    for duong_dan in ["/", "/lich", "/tu-dien"] {
        let goc = get(port, duong_dan, &[]).await;
        assert_eq!(goc.0, 200);
        assert!(header(&goc.1, "content-encoding").is_none(), "{duong_dan}");
        assert_eq!(header(&goc.1, "vary"), Some("accept-encoding"));
        for (nhan, ma, giai) in [
            ("gzip, deflate, br", "br", giai_br as fn(&[u8]) -> Vec<u8>),
            ("gzip", "gzip", giai_gz),
        ] {
            let (st, dau, than) = get(port, duong_dan, &[("Accept-Encoding", nhan)]).await;
            assert_eq!(st, 200, "{duong_dan} {nhan}");
            assert_eq!(header(&dau, "content-encoding"), Some(ma), "{duong_dan}");
            assert_eq!(header(&dau, "vary"), Some("accept-encoding"));
            assert_eq!(header(&dau, "cache-control"), Some("no-cache"));
            assert!(than.len() * 3 < goc.2.len(), "{duong_dan} {ma}: chưa nén");
            assert_eq!(giai(&than), goc.2, "{duong_dan} {ma}");
            // ETag riêng cho từng bản mã hóa; bản nào cũng cho 304.
            let etag = header(&dau, "etag").expect("etag").to_owned();
            assert_ne!(Some(etag.as_str()), header(&goc.1, "etag"));
            let (st, dau304, _) = get(
                port,
                duong_dan,
                &[("Accept-Encoding", nhan), ("If-None-Match", &etag)],
            )
            .await;
            assert_eq!(st, 304, "{duong_dan} {ma}");
            assert_eq!(header(&dau304, "etag"), Some(etag.as_str()));
        }
    }
    // Đoạn /phan/*: nén, vẫn no-store; đoạn nhỏ gửi nguyên.
    let bm = "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026";
    let doan = [("X-KHK-Phan", "1")];
    let (_, _, goc) = post(port, "/phan/la-so", &doan, bm).await;
    let (st, dau, than) = post(
        port,
        "/phan/la-so",
        &[("X-KHK-Phan", "1"), ("Accept-Encoding", "gzip")],
        bm,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(header(&dau, "content-encoding"), Some("gzip"));
    assert_eq!(header(&dau, "cache-control"), Some("no-store"));
    assert_eq!(header(&dau, "vary"), Some("accept-encoding"));
    assert_eq!(giai_gz(&than), goc);
    let (st, dau, _) = post(
        port,
        "/phan/la-so",
        &[("X-KHK-Phan", "1"), ("Accept-Encoding", "br")],
        "d=1",
    )
    .await;
    assert_eq!(st, 422);
    assert!(header(&dau, "content-encoding").is_none(), "đoạn lỗi nhỏ");
    // Trang có kết quả (không JS): nén, no-store.
    let (st, dau, than) = post(port, "/phan/la-so", &[("Accept-Encoding", "br")], bm).await;
    assert_eq!(st, 200);
    assert_eq!(header(&dau, "content-encoding"), Some("br"));
    assert_eq!(header(&dau, "cache-control"), Some("no-store"));
    assert!(
        String::from_utf8(giai_br(&than))
            .expect("UTF-8")
            .starts_with("<!doctype html>")
    );
    // /api/* không đổi.
    let (_, dau, _) = get(port, "/api/health", &[("Accept-Encoding", "br")]).await;
    assert!(header(&dau, "content-encoding").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn duong_dan_la_va_loi_html() {
    let port = mo(&[("KHK_GIAO_DIEN", "moi"), ("KHK_BASE_PATH", "/khk/")]);
    // `/` cuối: 308 sang đường dẫn chuẩn, giữ query string.
    let (st, dau, _) = get(port, "/khk/la-so/", &[]).await;
    assert_eq!(st, 308);
    assert_eq!(header(&dau, "location"), Some("/khk/la-so"));
    let (st, dau, _) = get(port, "/khk/lich/?thang=2027-01", &[]).await;
    assert_eq!(st, 308);
    assert_eq!(header(&dau, "location"), Some("/khk/lich?thang=2027-01"));
    assert_eq!(get(port, "/khk/", &[]).await.0, 200);
    // Địa chỉ của kết quả gửi không JS, mở lại bằng GET: về trang của màn.
    let (st, dau, _) = get(port, "/khk/phan/la-so", &[HTML]).await;
    assert_eq!(st, 303);
    assert_eq!(header(&dau, "location"), Some("/khk/la-so"));
    // Trang không có: trang HTML trong khung chung khi trình duyệt xin HTML, JSON khi không.
    let (st, dau, than) = get(port, "/khk/khong-co", &[HTML]).await;
    assert_eq!(st, 404);
    assert!(dau.contains("content-type: text/html; charset=utf-8"));
    assert_eq!(header(&dau, "cache-control"), Some("no-store"));
    let html = String::from_utf8(than).expect("UTF-8");
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("<h1 id=\"h-man\">Không có trang này</h1>"));
    assert!(html.contains("href=\"/khk/\""));
    khong_noi_tuyen(&html, "404");
    let (st, dau, _) = get(port, "/khk/khong-co", &[]).await;
    assert_eq!(st, 404);
    assert!(dau.contains("content-type: application/json"));
    let (st, dau, _) = get(port, "/khk/api/khong-co", &[HTML]).await;
    assert_eq!(st, 404);
    assert!(
        dau.contains("content-type: application/json"),
        "/api/* giữ JSON"
    );
    // Tên đoạn lạ gửi không JS: trang báo lỗi; có JS: đoạn lỗi.
    let (st, dau, than) = post(port, "/khk/phan/khong-co", &[HTML], "x=1").await;
    assert_eq!(st, 404);
    assert!(dau.contains("content-type: text/html"));
    assert!(String::from_utf8_lossy(&than).contains("Không có trang này"));
    let (st, _, than) = post(port, "/khk/phan/khong-co", &[("X-KHK-Phan", "1")], "x=1").await;
    assert_eq!(st, 404);
    assert!(String::from_utf8_lossy(&than).starts_with("<div class=\"loi\""));

    // Chế độ cũ giữ nguyên: JSON 404 cho cả hai.
    let cu = mo(&[("KHK_GIAO_DIEN", "cu")]);
    for duong_dan in ["/la-so/", "/khong-co"] {
        let (st, dau, _) = get(cu, duong_dan, &[HTML]).await;
        assert_eq!(st, 404, "{duong_dan}");
        assert!(
            dau.contains("content-type: application/json"),
            "{duong_dan}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn qua_nhieu_yeu_cau_la_trang_html() {
    let port = mo(&[("KHK_GIAO_DIEN", "moi"), ("KHK_RATE_PER_MIN", "2")]);
    assert_eq!(get(port, "/ve", &[HTML]).await.0, 200);
    assert_eq!(get(port, "/ve", &[HTML]).await.0, 200);
    let (st, dau, than) = get(port, "/ve", &[HTML]).await;
    assert_eq!(st, 429);
    assert!(dau.contains("content-type: text/html"));
    assert!(String::from_utf8_lossy(&than).contains("Gửi quá nhiều yêu cầu"));
    // Đoạn có JS: đoạn lỗi HTML; không JS: cả trang.
    let (st, dau, than) = post(port, "/phan/la-so", &[("X-KHK-Phan", "1")], "d=1").await;
    assert_eq!(st, 429);
    assert!(dau.contains("content-type: text/html"));
    assert!(String::from_utf8_lossy(&than).starts_with("<div class=\"loi\""));
    let (st, _, than) = post(port, "/phan/la-so", &[HTML], "d=1").await;
    assert_eq!(st, 429);
    assert!(String::from_utf8_lossy(&than).starts_with("<!doctype html>"));
    // /api/* giữ JSON.
    let (st, dau, _) = get(port, "/api/health", &[HTML]).await;
    assert_eq!(st, 429);
    assert!(dau.contains("content-type: application/json"));
}

/// Các ô ẩn `(tên, giá trị)` của biểu mẫu nhập mã.
fn o_an(html: &str) -> Vec<(String, String)> {
    let dau = html.find("<form class=\"ma-form\"").expect("biểu mẫu mã");
    let cuoi = dau + html[dau..].find("</form>").expect("hết biểu mẫu");
    html[dau..cuoi]
        .match_indices("<input type=\"hidden\" name=\"")
        .map(|(i, m)| {
            let x = &html[dau + i + m.len()..];
            let (ten, x) = x.split_once('"').expect("tên");
            let gt = x
                .strip_prefix(" value=\"")
                .and_then(|v| v.split_once('"'))
                .expect("giá trị")
                .0;
            (
                ten.to_owned(),
                gt.replace("&#39;", "'")
                    .replace("&quot;", "\"")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&"),
            )
        })
        .collect()
}

fn ma_hoa_url(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn ma_truy_cap_khong_js() {
    let port = mo(&[
        ("KHK_GIAO_DIEN", "moi"),
        ("KHK_BASE_PATH", "/khk/"),
        ("KHK_TOKEN", "246810"),
    ]);
    let bm = "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=n%E1%BB%AF&qy=2026";
    // Không JS, chưa có mã: 401, cả trang, ô mã nằm trong biểu mẫu POST về đúng đoạn, mang lại các ô đã nhập.
    let (st, _, than) = post(port, "/khk/phan/la-so", &[HTML], bm).await;
    assert_eq!(st, 401);
    let html = String::from_utf8(than).expect("UTF-8");
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains(
        "<form class=\"ma-form\" data-ma=\"1\" method=\"post\" action=\"/khk/phan/la-so\">"
    ));
    let o = o_an(&html);
    assert!(o.contains(&("g".to_owned(), "nữ".to_owned())), "{o:?}");
    assert!(o.contains(&("t".to_owned(), "14:00".to_owned())), "{o:?}");
    assert!(o.iter().all(|(k, _)| k != "ma"));
    // Gửi lại đúng biểu mẫu đó với mã: có kết quả, mã không nằm trong URL.
    let mut lai: Vec<String> = o
        .iter()
        .map(|(k, v)| format!("{}={}", ma_hoa_url(k), ma_hoa_url(v)))
        .collect();
    lai.push("ma=246810".to_owned());
    let (st, _, than) = post(port, "/khk/phan/la-so", &[HTML], &lai.join("&")).await;
    assert_eq!(st, 200);
    let html = String::from_utf8(than).expect("UTF-8");
    assert!(html.contains("<div class=\"ls-kq\""), "có kết quả");
    assert!(!html.contains("ma-form"));
    // Sai mã: lại 401 với biểu mẫu mã.
    let (st, _, than) = post(port, "/khk/phan/la-so", &[HTML], &format!("{bm}&ma=111111")).await;
    assert_eq!(st, 401);
    assert!(String::from_utf8_lossy(&than).contains("method=\"post\" action=\"/khk/phan/la-so\""));
    // Có JS: đoạn mã không mang các ô (core.js gửi lại biểu mẫu cũ).
    let (st, _, than) = post(port, "/khk/phan/la-so", &[("X-KHK-Phan", "1")], bm).await;
    assert_eq!(st, 401);
    let doan = String::from_utf8(than).expect("UTF-8");
    assert!(doan.contains("method=\"post\" action=\"/khk/phan/la-so\""));
    assert!(!doan.contains("type=\"hidden\""));
}

/// Hợp đồng trang của LXC web: `GET /healthz` trả 200 ở gốc `/` (cả hai giao diện), không tính
/// vào giới hạn yêu cầu; có `KHK_BASE_PATH` thì nằm dưới tiền tố như mọi đường dẫn khác.
#[tokio::test(flavor = "multi_thread")]
async fn healthz_o_goc_khong_tinh_gioi_han() {
    for gd in ["moi", "cu"] {
        let port = mo(&[("KHK_GIAO_DIEN", gd), ("KHK_RATE_PER_MIN", "1")]);
        for _ in 0..5 {
            let (ma, dau, than) = get(port, "/healthz", &[]).await;
            assert_eq!(ma, 200, "{gd}");
            assert_eq!(than, b"ok\n", "{gd}");
            assert!(dau.contains("cache-control: no-store"), "{gd}: {dau}");
            assert!(
                dau.contains("x-content-type-options: nosniff"),
                "{gd}: {dau}"
            );
        }
    }
    let port = mo(&[("KHK_BASE_PATH", "/khk")]);
    assert_eq!(get(port, "/khk/healthz", &[]).await.0, 200);
}

/// Có `QHOME_URL_KHK` thì trang HTML trả 200 kèm `Link: rel="canonical"` trỏ địa chỉ công khai;
/// API, tài sản, lỗi và `/healthz` không kèm; query giữ nguyên trừ `token`.
#[tokio::test(flavor = "multi_thread")]
async fn canonical_theo_dia_chi_trang() {
    let port = mo(&[("QHOME_URL_KHK", "https://qmystic.qhome.cloud")]);
    let (ma, dau, _) = get(port, "/", &[]).await;
    assert_eq!(ma, 200);
    assert!(
        dau.contains("link: <https://qmystic.qhome.cloud/>; rel=\"canonical\""),
        "{dau}"
    );
    let (_, dau, _) = get(port, "/van-khan?bai=ong_tao&token=x", &[]).await;
    assert!(
        dau.contains("link: <https://qmystic.qhome.cloud/van-khan?bai=ong_tao>; rel=\"canonical\""),
        "{dau}"
    );
    for khong in [
        "/healthz",
        "/api/health",
        "/assets/brand/pwa-192.png",
        "/khong-co",
    ] {
        let (_, dau, _) = get(port, khong, &[]).await;
        assert!(!dau.contains("rel=\"canonical\""), "{khong}: {dau}");
    }
    let port = mo(&[]);
    let (_, dau, _) = get(port, "/", &[]).await;
    assert!(!dau.contains("rel=\"canonical\""), "{dau}");
}
