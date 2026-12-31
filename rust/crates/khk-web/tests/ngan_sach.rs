//! Ngân sách của trang (`docs/rust/GIAO_DIEN.md` § 5), đo trên máy chủ chạy thật ở cổng loopback:
//!
//! - HTML, tổng JS và tổng CSS tải lúc mở trang, tính theo cỡ gzip mức 9 (dữ liệu giải nghĩa tải khi
//!   chạm nên không tính);
//! - lớp kính hiện cùng lúc: thanh điều hướng (thanh dưới và thanh trên không bao giờ cùng hiện: tính
//!   1), các phần tử lớp `lg` khác, và 1 nếu có bảng nổi (`popover`) bằng kính (mỗi lúc mở một bảng);
//! - hiệu ứng lặp vô hạn trong CSS, trừ huy hiệu trang chủ (ngoại lệ có chủ ý, `GIAO_DIEN.md` mục 4);
//! - không có script, style hay thuộc tính `on…`, `style` nội tuyến (CSP).
//!
//! In bảng số đo: `cargo test -p khk-web --test ngan_sach -- --nocapture`.

use std::collections::HashMap;
use std::io::{Read, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use flate2::Compression;
use flate2::write::GzEncoder;
use khk_web::{CauHinh, May};

const MAN: &[&str] = &[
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
    "/khuon-mat",
    "/khoa-hoc",
    "/cong-cu",
    "/ve",
    "/so-cua-toi",
    "/hom-nay-cua-toi",
];
const HTML_TOI_DA: usize = 60 * 1024;
const JS_TOI_DA: usize = 60 * 1024;
const CSS_TOI_DA: usize = 40 * 1024;
const KINH_TOI_DA: usize = 3;

fn mo() -> u16 {
    let env: HashMap<String, String> = [
        ("KHK_HOST", "127.0.0.1"),
        ("KHK_PORT", "0"),
        ("KHK_RATE_PER_MIN", "10000"),
        // Đo cả phần đăng nhập (nơi đăng nhập không có thật).
        ("QID_CLIENT_ID", "khk"),
        ("QID_CLIENT_SECRET", "thu"),
        ("QID_ISSUER", "http://localhost:1/"),
        ("QID_REDIRECT_URL", "http://localhost/auth/callback"),
        ("KHK_LOGIN_BUTTON", "1"),
        (
            "KHK_STATE_DIR",
            concat!(env!("CARGO_TARGET_TMPDIR"), "/ngan-sach"),
        ),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .into();
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Tải một đường dẫn, đòi mã 200, trả thân (không nén).
fn tai(port: u16, duong_dan: &str) -> Vec<u8> {
    let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
    write!(
        s,
        "GET {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .expect("gửi");
    let mut nhan = Vec::new();
    s.read_to_end(&mut nhan).expect("nhận");
    let i = nhan
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("hết phần đầu");
    assert!(nhan.starts_with(b"HTTP/1.1 200"), "{duong_dan}");
    nhan.split_off(i + 4)
}

fn gz(than: &[u8]) -> usize {
    let mut e = GzEncoder::new(Vec::new(), Compression::best());
    e.write_all(than).expect("gzip");
    e.finish().expect("gzip").len()
}

/// Một thẻ mở: tên và các thuộc tính (tên, giá trị).
struct The<'a> {
    ten: &'a str,
    thuoc_tinh: Vec<(&'a str, &'a str)>,
}

impl<'a> The<'a> {
    fn o(&self, ten: &str) -> Option<&'a str> {
        self.thuoc_tinh
            .iter()
            .find(|(k, _)| *k == ten)
            .map(|(_, v)| *v)
    }
}

/// Tách các thẻ mở của trang do `khk-giao-dien` dựng: giá trị thuộc tính luôn nằm trong `"`, chữ
/// luôn được thoát nên `<` chỉ mở thẻ.
fn cac_the(html: &str) -> Vec<The<'_>> {
    let mut ra = Vec::new();
    let mut con = html;
    while let Some(i) = con.find('<') {
        con = &con[i + 1..];
        if !con.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let het_ten = con
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .expect("hết tên thẻ");
        let ten = &con[..het_ten];
        con = &con[het_ten..];
        let mut thuoc_tinh = Vec::new();
        loop {
            con = con.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
            if let Some(sau) = con.strip_prefix('>') {
                con = sau;
                break;
            }
            let het = con
                .find(|c: char| c.is_whitespace() || "=>/".contains(c))
                .expect("hết tên thuộc tính");
            let k = &con[..het];
            con = &con[het..];
            let mut v = "";
            if let Some(sau) = con.strip_prefix("=\"") {
                let dong = sau.find('"').expect("đóng giá trị thuộc tính");
                v = &sau[..dong];
                con = &sau[dong + 1..];
            }
            thuoc_tinh.push((k, v));
        }
        ra.push(The { ten, thuoc_tinh });
    }
    ra
}

fn so_lop_kinh(the: &[The<'_>]) -> usize {
    let (mut thanh, mut bang, mut khac) = (0, 0, 0);
    for t in the {
        let lop: Vec<&str> = t
            .o("class")
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        if !lop.contains(&"lg") {
            continue;
        }
        if lop.contains(&"dock") || lop.contains(&"nav-tren") {
            thanh = 1;
        } else if t.o("popover").is_some() {
            bang = 1;
        } else {
            khac += 1;
        }
    }
    thanh + bang + khac
}

/// Số chỗ `infinite` trong các khối luật, bỏ qua chú thích và luật của huy hiệu trang chủ.
fn lap_vo_han(css: &str) -> usize {
    let mut sach = String::new();
    let mut con = css;
    while let Some((truoc, sau)) = con.split_once("/*") {
        sach.push_str(truoc);
        con = sau.split_once("*/").map_or("", |(_, s)| s);
    }
    sach.push_str(con);
    let mut n = 0;
    let mut bo_chon = "";
    for doan in sach.split_inclusive(['{', '}']) {
        if let Some(b) = doan.strip_suffix('{') {
            bo_chon = b;
        } else if !(bo_chon.contains("emblem") || bo_chon.contains("em-")) {
            n += doan.matches("infinite").count();
        }
    }
    n
}

fn noi_tuyen(the: &[The<'_>]) -> Vec<String> {
    let mut ra = Vec::new();
    for t in the {
        if t.ten == "style"
            || (t.ten == "script"
                && t.o("src").is_none()
                && t.o("type") != Some("application/ld+json"))
        {
            ra.push(format!("<{}> nội tuyến", t.ten));
        }
        for (k, _) in &t.thuoc_tinh {
            if *k == "style" || k.starts_with("on") {
                ra.push(format!("thuộc tính {k}= trên <{}>", t.ten));
            }
        }
    }
    ra
}

#[tokio::test(flavor = "multi_thread")]
async fn trang_trong_ngan_sach() {
    let port = mo();
    let vuot = tokio::task::spawn_blocking(move || {
        let mut vuot = Vec::new();
        println!("Trang          HTML gz    JS gz   CSS gz  Kính  Lặp");
        for man in MAN {
            let than = tai(port, man);
            let html = std::str::from_utf8(&than).expect("UTF-8");
            let the = cac_the(html);
            assert!(the.len() > 50, "{man}: chỉ tách được {} thẻ", the.len());
            let co_html = gz(&than);
            let co_js: usize = the
                .iter()
                .filter(|t| t.ten == "script")
                .filter_map(|t| t.o("src"))
                .map(|s| gz(&tai(port, s)))
                .sum();
            let css: Vec<Vec<u8>> = the
                .iter()
                .filter(|t| t.ten == "link" && t.o("rel") == Some("stylesheet"))
                .filter_map(|t| t.o("href"))
                .map(|s| tai(port, s))
                .collect();
            assert!(co_js > 0 && !css.is_empty(), "{man}: không thấy JS, CSS");
            let co_css: usize = css.iter().map(|c| gz(c)).sum();
            let lap: usize = css
                .iter()
                .map(|c| lap_vo_han(std::str::from_utf8(c).expect("UTF-8")))
                .sum();
            let kinh = so_lop_kinh(&the);
            println!("{man:<12}{co_html:>10}{co_js:>9}{co_css:>9}{kinh:>6}{lap:>5}");
            for (ten, do_duoc, nguong) in [
                ("HTML", co_html, HTML_TOI_DA),
                ("JS", co_js, JS_TOI_DA),
                ("CSS", co_css, CSS_TOI_DA),
                ("lớp kính", kinh, KINH_TOI_DA),
                ("lặp vô hạn", lap, 0),
            ] {
                if do_duoc > nguong {
                    vuot.push(format!("{man}: {ten} {do_duoc} > {nguong}"));
                }
            }
            vuot.extend(noi_tuyen(&the).into_iter().map(|x| format!("{man}: {x}")));
        }
        vuot
    })
    .await
    .expect("đo");
    assert!(vuot.is_empty(), "vượt ngân sách:\n  {}", vuot.join("\n  "));
}

#[test]
fn dem_lap_vo_han() {
    let css = "/* infinite */.a{animation:x 1s infinite}@media print{.b{animation:y 2s infinite}}\
               .emblem i{animation:z 9s infinite}.c{color:red}";
    assert_eq!(lap_vo_han(css), 2);
}

#[test]
fn dem_the_va_kinh() {
    let the = cac_the(
        "<!DOCTYPE html><nav class=\"dock lg\"></nav><nav class=\"nav-tren lg\"></nav>\
         <main><div class=\"lg the\" data-a></div></main><div class=\"lg\" popover id=\"p\"></div>\
         <p onclick=\"x\">a &lt; b</p>",
    );
    assert_eq!(the.len(), 6);
    assert_eq!(so_lop_kinh(&the), 3);
    assert_eq!(noi_tuyen(&the), ["thuộc tính onclick= trên <p>"]);
}
