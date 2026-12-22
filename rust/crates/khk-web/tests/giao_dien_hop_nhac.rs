//! Hợp tuổi và Nhắc ngày qua HTTP thật: đoạn kết quả, trang khi gửi không có JavaScript, tệp `.ics`,
//! chữ người dùng nhập được thoát, lỗi nhập trả 422.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};

const DOAN: &str = "X-KHK-Phan: 1\r\n";
const HAI_NGUOI: &str = "ten1=An&lich1=duong&d1=21&m1=4&y1=1990&g1=nam\
    &ten2=%3Ci%3EB%C3%ACnh&lich2=am&d2=5&m2=2&y2=1992&g2=n%E1%BB%AF";

fn mo() -> u16 {
    let env: HashMap<String, String> = [
        ("KHK_HOST", "127.0.0.1"),
        ("KHK_PORT", "0"),
        ("KHK_SITE_URL", "https://vi.du"),
        ("KHK_RATE_PER_MIN", "10000"),
        ("KHK_COMPUTE_PER_MIN", "10000"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Trả (mã, header viết thường, thân).
async fn post(port: u16, duong_dan: &str, than: &str, them: &str) -> (u16, String, String) {
    let yc = format!(
        "POST {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
         Content-Type: application/x-www-form-urlencoded\r\n{them}Content-Length: {}\r\n\r\n{than}",
        than.len()
    );
    tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
        s.write_all(yc.as_bytes()).expect("gửi");
        let mut tra = Vec::new();
        s.read_to_end(&mut tra).expect("nhận");
        let tra = String::from_utf8(tra).expect("UTF-8");
        let (dau, than) = tra.split_once("\r\n\r\n").expect("hết header");
        let ma = dau
            .split(' ')
            .nth(1)
            .and_then(|m| m.parse().ok())
            .expect("mã");
        (ma, dau.to_lowercase(), than.to_owned())
    })
    .await
    .expect("luồng")
}

#[tokio::test(flavor = "multi_thread")]
async fn hop_tuoi() {
    let port = mo();
    let cuoi = format!("muc=cuoi&{HAI_NGUOI}");
    let (ma, dau, than) = post(port, "/phan/hop-tuoi", &cuoi, DOAN).await;
    assert_eq!(ma, 200, "{than}");
    assert!(dau.contains("cache-control: no-store"));
    // Mùng 5 tháng Hai là sao 畢 (ví dụ của 宿曜經).
    assert!(than.contains("data-h=\"畢\""));
    assert!(than.contains("Cung mệnh") && than.contains("Có sách không tin hợp hôn"));
    assert!(
        than.contains("&lt;i&gt;Bình") && !than.contains("<i>"),
        "{than}"
    );
    // Làm ăn: không có cung mệnh phối hôn.
    let (_, _, than) = post(
        port,
        "/phan/hop-tuoi",
        &format!("muc=lam-an&{HAI_NGUOI}"),
        DOAN,
    )
    .await;
    assert!(!than.contains("玉匣記") && than.contains("宿曜經"));
    // Không có JavaScript: cả trang.
    let (ma, _, than) = post(port, "/phan/hop-tuoi", &cuoi, "").await;
    assert_eq!(ma, 200);
    assert!(than.starts_with("<!doctype html>") && than.contains("Có sách không tin hợp hôn"));
    let (ma, _, than) = post(
        port,
        "/phan/hop-tuoi",
        "muc=cuoi&d1=31&m1=2&y1=1990&g1=nam&d2=1&m2=1&y2=1990&g2=nam",
        DOAN,
    )
    .await;
    assert_eq!(ma, 422);
    assert!(than.contains("không có trong lịch"), "{than}");
}

#[tokio::test(flavor = "multi_thread")]
async fn nhac_ngay_va_tep() {
    let port = mo();
    let f = "ram=1&le=1&gten=%C3%B4ng+n%E1%BB%99i&gd=10&gm=3&gten=&gd=&gm=&nten=&nngay=&nam=2&nhac=ca-hai&som=1";
    let (ma, _, than) = post(port, "/phan/nhac-ngay", f, DOAN).await;
    assert_eq!(ma, 200, "{than}");
    assert!(than.contains("ngày sẽ nhắc") && than.contains("Giỗ ông nội"));
    // Gửi hai lần: lần sau lấy từ bộ đệm, header vẫn đúng.
    for _ in 0..2 {
        let (ma, dau, than) = post(port, "/phan/nhac-ngay-tep", f, "").await;
        assert_eq!(ma, 200);
        assert!(
            dau.contains("content-type: text/calendar; charset=utf-8"),
            "{dau}"
        );
        assert!(dau.contains("filename=\"qmystic-nhac-ngay.ics\""));
        assert!(dau.contains("cache-control: no-store"));
        assert!(than.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(than.contains("URL:https://vi.du/van-khan?bai="));
        // Hai năm tới thường có hai ngày giỗ; chạy test sát ngày giỗ thì có khi một hoặc ba, vì năm âm dài
        // ngắn khác nhau.
        let so = than.matches("SUMMARY:Giỗ ông nội").count();
        assert!((1..=3).contains(&so), "{so}");
    }
    // Lỗi nhập khi tải tệp: cả trang có lời báo, không phải tệp hỏng.
    let (ma, dau, than) = post(port, "/phan/nhac-ngay-tep", "gten=a&gd=x&gm=1", "").await;
    assert_eq!(ma, 422);
    assert!(dau.contains("text/html") && than.contains("gõ đủ ngày và tháng"));
    assert_eq!(post(port, "/phan/nhac-ngay", "", DOAN).await.0, 422);
    let sai = "nten=a&nngay=2027-02-30";
    assert_eq!(post(port, "/phan/nhac-ngay", sai, DOAN).await.0, 422);
}

#[tokio::test(flavor = "multi_thread")]
async fn luc_nham() {
    let port = mo();
    let f = "question=%3Cu%3Eviec&cast_time=2026-12-22T09%3A30&noi=hcm&nam_sinh=1992&gioi_tinh=nam&buoi=&gio_ty=next_day";
    let (ma, dau, than) = post(port, "/phan/luc-nham", f, DOAN).await;
    assert_eq!(ma, 200, "{than}");
    assert!(dau.contains("cache-control: no-store"));
    assert!(than.contains("&lt;u&gt;viec") && !than.contains("<u>"));
    assert!(than.contains("ngày Canh Ngọ, giờ Tân Tỵ") && than.contains("Nguyệt tướng"));
    assert!(than.contains("35 tuổi mụ, hành niên ở Tý"));
    assert_eq!(than.matches("id=\"ln-c").count(), 12);
    // Không có JavaScript: cả trang, thẻ Lục Nhâm đang mở.
    let (ma, _, than) = post(port, "/phan/luc-nham", f, "").await;
    assert_eq!(ma, 200);
    assert!(than.starts_with("<!doctype html>"));
    assert!(than.contains("data-tab=\"luc-nham\" aria-pressed=\"true\""));
    for sai in [
        "question=&cast_time=2026-12-22T09%3A30",
        "question=x&cast_time=2026-13-22T09%3A30",
        "question=x&cast_time=2026-12-22T25%3A30",
        "question=x&cast_time=",
        "question=x&cast_time=99999-12-22T09%3A30",
        "question=x&cast_time=2026-12-22T09%3A30&nam_sinh=92",
    ] {
        let (ma, _, than) = post(port, "/phan/luc-nham", sai, DOAN).await;
        assert!((400..500).contains(&ma), "{sai}: {ma} {than}");
    }
}
