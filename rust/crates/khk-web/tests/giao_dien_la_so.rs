//! Màn Lá số qua HTTP thật trên cổng loopback:
//!
//! - `POST /phan/la-so` với vài bộ nhập cố định (dương lịch, âm lịch tháng nhuận, giờ Tý muộn) cho đúng
//!   các trường chính của `/api/tu-vi` và `/api/bat-tu` cùng dữ liệu;
//! - `POST /phan/so` cho đủ các mục của `/api/van-menh?format=md`;
//! - sinh 23:00–23:59 tính sang hôm sau: tứ trụ của đoạn khớp `/api/bat-tu` với ngày giờ sinh thật
//!   (dương lịch và âm lịch);
//! - lỗi của phép tính (năm ngoài lịch đã kiểm) trả 422 như `/api/tu-vi`, không giữ trong bộ đệm;
//! - nhập sai trả 422 và lời dễ đọc; không có JS thì nhận cả trang; không mã nội tuyến; mọi thuật ngữ
//!   có gạch chấm có trong từ điển; dữ liệu sinh không nằm trong URL.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};
use serde_json::{Value, json};

fn mo() -> u16 {
    let mut env: HashMap<String, String> = HashMap::new();
    env.insert("KHK_HOST".to_owned(), "127.0.0.1".to_owned());
    env.insert("KHK_PORT".to_owned(), "0".to_owned());
    env.insert("KHK_RATE_PER_MIN".to_owned(), "10000".to_owned());
    env.insert("KHK_COMPUTE_PER_MIN".to_owned(), "10000".to_owned());
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Một yêu cầu HTTP; trả (mã, header viết thường, thân).
async fn gui(port: u16, dong: &str, them: &[(&str, &str)], than: &str) -> (u16, String, String) {
    let mut yc = format!("{dong} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for (k, v) in them {
        let _ = write!(yc, "{k}: {v}\r\n");
    }
    let _ = write!(yc, "Content-Length: {}\r\n\r\n{than}", than.len());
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
        (
            ma,
            dau,
            String::from_utf8(tra[cuoi + 4..].to_vec()).expect("UTF-8"),
        )
    })
    .await
    .expect("luồng")
}

/// `POST /phan/<ten>` như core.js gửi (biểu mẫu, header `X-KHK-Phan`).
async fn phan(port: u16, ten: &str, bm: &str) -> (u16, String) {
    let (ma, dau, than) = gui(
        port,
        &format!("POST /phan/{ten}"),
        &[
            ("Content-Type", "application/x-www-form-urlencoded"),
            ("X-KHK-Phan", "1"),
        ],
        bm,
    )
    .await;
    assert!(dau.contains("content-type: text/html"), "{ten}: {dau}");
    (ma, than)
}

async fn api(port: u16, duong_dan: &str, v: &Value) -> Value {
    let (ma, _, than) = gui(
        port,
        &format!("POST {duong_dan}"),
        &[("Content-Type", "application/json")],
        &v.to_string(),
    )
    .await;
    assert_eq!(ma, 200, "{duong_dan}: {than}");
    serde_json::from_str(&than).expect("JSON")
}

fn s(v: &Value) -> &str {
    v.as_str()
        .unwrap_or_else(|| panic!("không phải chuỗi: {v}"))
}

/// Thoát như khk-giao-dien (đủ cho chữ trong các phép so).
fn thoat(x: &str) -> String {
    x.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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

fn khong_noi_tuyen(html: &str) {
    assert!(!html.contains("<style") && !html.contains(" style="));
    for (i, _) in html.match_indices("<script") {
        assert!(html[i..].starts_with("<script src=\""), "script nội tuyến");
    }
    for ten in ["onclick=", "onload=", "onerror=", "javascript:"] {
        assert!(!html.contains(ten), "{ten}");
    }
}

fn thuat_ngu_co_trong_tu_dien(html: &str) {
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
    let mut thieu: Vec<&str> = gia_tri(html, "data-t")
        .into_iter()
        .filter(|t| !ten.contains(&t.replace("&quot;", "\"").to_lowercase()))
        .collect();
    thieu.dedup();
    assert!(
        thieu.is_empty(),
        "thuật ngữ không có trong từ điển: {thieu:?}"
    );
}

fn co(html: &str, x: &str, ngu_canh: &str) {
    assert!(html.contains(x), "{ngu_canh}: thiếu {x:?}");
}

/// Các trường chính của Tử Vi: 12 ô (tên, can chi, đại hạn, sao chính kèm độ sáng, sao phụ), cục, Mệnh chủ,
/// tứ hóa năm sinh và lưu niên, ngày âm lịch.
fn khop_tu_vi(html: &str, tv: &Value) {
    let ch = &tv["chart"];
    let o = ch["palaces"].as_array().expect("palaces");
    assert_eq!(o.len(), 12);
    for p in o {
        let ten = s(&p["name_vi"]);
        co(
            html,
            &format!("data-b=\"{}\" data-cung=\"{ten}\"", s(&p["branch"])),
            ten,
        );
        co(
            html,
            &format!("<small class=\"c-cc\">{}</small>", s(&p["can_chi_vi"])),
            ten,
        );
        let dh = &p["dai_han"];
        co(html, &format!("{}–{}", dh["age_start"], dh["age_end"]), ten);
        for sao in p["main_stars"].as_array().expect("main") {
            let mut x = thoat(s(&sao["vi"]));
            if let Some(sang) = sao["brightness"]["vi"].as_str() {
                let _ = write!(x, "<small class=\"sang\">{sang}</small>");
            }
            co(html, &x, ten);
        }
        for sao in p["aux_stars"].as_array().expect("aux") {
            co(html, &thoat(s(&sao["vi"])), ten);
        }
    }
    co(html, &thoat(s(&ch["cuc"]["name_vi"])), "cục");
    co(html, &thoat(s(&ch["menh_chu"]["vi"])), "Mệnh chủ");
    for h in ch["year_sihua"].as_array().expect("year_sihua") {
        co(
            html,
            &format!("<li>{}<i class=\"hoa ", s(&h["star_vi"])),
            "tứ hóa",
        );
    }
    let l = &tv["calendar"]["lunar"];
    co(
        html,
        &format!(
            "{}/{}{} {}",
            l["day"],
            l["month"],
            if l["is_leap_month"].as_bool() == Some(true) {
                " nhuận"
            } else {
                ""
            },
            s(&l["year_can_chi_vi"])
        ),
        "ngày âm",
    );
    let hs = &tv["horoscope"];
    co(
        html,
        &format!(
            "Năm {} · {} tuổi",
            hs["query_lunar_year"], hs["nominal_age_tuoi_mu"]
        ),
        "năm xem",
    );
}

/// Các trường chính của Bát Tự: bốn trụ (can chi, nạp âm, thập thần, tàng can), đại vận, lưu niên.
fn khop_bat_tu(html: &str, bt: &Value) {
    assert_eq!(bt["ok"], json!(true), "{bt}");
    for k in ["year", "month", "day", "hour"] {
        let tr = &bt["pillars"][k];
        co(html, &format!("<div class=\"pillar {k}\">"), k);
        co(
            html,
            &format!("<span class=\"vi\">{}</span>", s(&tr["vi"])),
            k,
        );
        // Nạp âm có thể mang `title` (cách đọc chữ Hán khác).
        let na = s(&tr["nap_am"]["vi"]);
        assert!(
            html.match_indices("<span class=\"na\"").any(|(i, _)| {
                let x = &html[i..];
                x.find('>')
                    .is_some_and(|j| x[j + 1..].starts_with(&format!("{na}</span>")))
            }),
            "{k}: thiếu nạp âm {na:?}"
        );
        co(html, &format!("data-h=\"{}\"", s(&tr["stem"])), k);
        co(html, &format!("data-h=\"{}\"", s(&tr["branch"])), k);
        if let Some(g) = tr["stem_ten_god"]["vi"].as_str() {
            co(html, &format!(">{g}</button>"), k);
        }
        for t in tr["hidden_stems"].as_array().expect("hidden") {
            co(html, &format!("data-h=\"{}\"", s(&t["stem"])), k);
        }
    }
    for d in bt["dayun"]["pillars"].as_array().expect("dayun") {
        co(
            html,
            &format!(
                "data-h=\"{g}\" lang=\"zh-Hant\">{g}</button><div>",
                g = s(&d["ganzhi"])
            ),
            "đại vận",
        );
    }
    let ln = &bt["liunian"];
    co(
        html,
        &format!("<p class=\"summary\">Năm {} ", ln["year"]),
        "lưu niên",
    );
    co(
        html,
        &format!("data-h=\"{}\"", s(&ln["ganzhi"])),
        "lưu niên",
    );
}

/// Dữ liệu `/api/tu-vi` như trang gửi; bộ âm lịch trong phép thử là tháng nhuận.
fn nhap_tu_vi(cal: &str, ngay: &str, gioi: &str) -> Value {
    let leap = cal == "lunar";
    json!({"gender": gioi, "query_year": 2026, "utc_offset": 7, "calendar_type": cal, "birth_time": ngay,
        "is_leap_month": leap, "secondary_aux_profiles": true, "vn_stars": true})
}

#[tokio::test(flavor = "multi_thread")]
async fn la_so_khop_api() {
    let port = mo();
    // (biểu mẫu, dữ liệu Tử Vi tương ứng, giờ Tý muộn)
    let bo = [
        (
            "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026",
            nhap_tu_vi("solar", "1990-04-21 14:00", "nam"),
            None,
        ),
        (
            "cal=lunar&d=15&m=4&y=2020&leap=1&t=08%3A10&g=n%E1%BB%AF&qy=2026",
            nhap_tu_vi("lunar", "2020-04-15 08:10", "nữ"),
            None,
        ),
        (
            "cal=solar&d=1&m=1&y=2000&t=23%3A30&g=nam&late=next_day&qy=2026",
            nhap_tu_vi("solar", "2000-01-01 23:30", "nam"),
            Some("next_day"),
        ),
    ];
    for (bm, mut tv_vao, muon) in bo {
        if let Some(m) = muon {
            tv_vao["late_zi_rule"] = json!(m);
        }
        let (ma, html) = phan(port, "la-so", bm).await;
        assert_eq!(ma, 200, "{bm}: {html}");
        let tv = api(port, "/api/tu-vi", &tv_vao).await;
        assert_eq!(tv["ok"], json!(true), "{tv}");
        khop_tu_vi(&html, &tv);
        // Bát Tự nhận ngày giờ sinh thật theo dương lịch (bộ giờ Tý muộn ở đây là dương lịch).
        let ngay_that = if muon.is_some() {
            s(&tv_vao["birth_time"]).to_owned()
        } else {
            format!(
                "{} {}",
                s(&tv["calendar"]["solar_date_used"]),
                &s(&tv_vao["birth_time"])[11..]
            )
        };
        let mut bt_vao = json!({"sex": tv_vao["gender"], "query_year": 2026, "utc_offset": 7,
            "birth_time": ngay_that});
        if let Some(m) = muon {
            bt_vao["late_zi_rule"] = json!(m);
        }
        let bt = api(port, "/api/bat-tu", &bt_vao).await;
        khop_bat_tu(&html, &bt);
        khong_noi_tuyen(&html);
        thuat_ngu_co_trong_tu_dien(&html);
        // ba thẻ, chỗ tải Sổ (dữ liệu trong trường ẩn, gửi bằng POST), thanh xuất Markdown
        for x in [
            "id=\"tab-tv\"",
            "id=\"tab-bt\"",
            "id=\"tab-so\"",
            "<form class=\"ls-so-form\" method=\"post\" action=\"/phan/so\"",
            "data-url=\"/api/xuat-md\"",
            "<template data-tour=\"tv-buoc\"",
            "<template data-tour=\"tv-doc\"",
            "<template data-tour=\"bt-doc\"",
            "<svg class=\"ls-lines\"",
            "class=\"cung r2 c4", // ô Dậu ở hàng 2, cột 4
        ] {
            co(&html, x, bm);
        }
        // đúng một ô được chọn sẵn (Mệnh) và đúng một tấm kính trong phần kết quả
        assert_eq!(html.matches("aria-pressed=\"true\"").count(), 1, "{bm}");
        assert_eq!(html.matches("class=\"lg ").count(), 1, "{bm}");
        assert!(
            !html.contains("action=\"/phan/so?"),
            "dữ liệu sinh lọt vào URL"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn so_van_menh_khop_api() {
    let port = mo();
    let (ma, html) = phan(
        port,
        "so",
        "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026",
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    let mut vao = nhap_tu_vi("solar", "1990-04-21 14:00", "nam");
    vao["label"] = json!("Lá số");
    let vm = api(port, "/api/van-menh?format=md", &vao).await;
    assert_eq!(vm["ok"], json!(true));
    let md = s(&vm["text"]);
    let mut muc = 0;
    for dong in md.lines() {
        if let Some(t) = dong.strip_prefix("## ") {
            co(&html, &format!("<summary>{}</summary>", thoat(t)), "mục Sổ");
            muc += 1;
        } else if let Some(t) = dong.strip_prefix("# ") {
            co(&html, &format!(">{}</h2>", thoat(t)), "tiêu đề Sổ");
        }
    }
    assert!(muc >= 5, "Sổ có ít mục: {muc}");
    khong_noi_tuyen(&html);
    thuat_ngu_co_trong_tu_dien(&html);
}

#[tokio::test(flavor = "multi_thread")]
async fn nhap_sai_va_khong_js() {
    let port = mo();
    for (bm, loi) in [
        (
            "cal=solar&d=31&m=2&y=1990&t=14%3A00&g=nam",
            "Ngày này không có trong lịch.",
        ),
        (
            "cal=solar&d=21&m=4&y=1990&t=23%3A30&g=nam",
            "Sinh từ 23:00 tới 23:59",
        ),
        ("cal=solar&d=21&m=4&y=1800&t=14%3A00&g=nam", "1900"),
        ("cal=solar&d=21&m=4&y=1990&t=&g=nam", "giờ"),
        (
            "cal=solar&d=%3Cb%3E&m=4&y=1990&t=14%3A00&g=nam",
            "class=\"loi\"",
        ),
    ] {
        let (ma, html) = phan(port, "la-so", bm).await;
        assert_eq!(ma, 422, "{bm}: {html}");
        co(&html, loi, bm);
        assert!(!html.contains("<b>"), "{bm}: chữ nhập không được thoát");
    }
    // Không có JS: biểu mẫu POST thẳng, nhận cả trang có kết quả ở #ket-qua.
    let (ma, dau, html) = gui(
        port,
        "POST /phan/la-so",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026",
    )
    .await;
    assert_eq!(ma, 200);
    assert!(dau.contains("content-type: text/html"));
    assert!(html.starts_with("<!doctype html>"));
    co(
        &html,
        "<div id=\"ket-qua\" class=\"ket-qua\"><div class=\"ls-kq\">",
        "trang",
    );
    co(
        &html,
        "<form class=\"wg ls-form\" method=\"post\" action=\"/phan/la-so\"",
        "trang",
    );
    co(&html, "href=\"/a/la-so.", "trang");
    khong_noi_tuyen(&html);
    // Trang trống: có biểu mẫu, chưa có kết quả.
    let (ma, _, trang) = gui(port, "GET /la-so", &[], "").await;
    assert_eq!(ma, 200);
    co(&trang, "name=\"cal\" value=\"lunar\"", "GET");
    co(&trang, "<select name=\"late\">", "GET");
    co(
        &trang,
        "<div id=\"ket-qua\" class=\"ket-qua\"></div>",
        "GET",
    );
    thuat_ngu_co_trong_tu_dien(&trang);
}

/// Bốn trụ (`Can Chi` tiếng Việt) theo thứ tự năm, tháng, ngày, giờ trong đoạn.
fn tru(html: &str) -> Vec<String> {
    ["year", "month", "day", "hour"]
        .iter()
        .map(|k| {
            let dau = html
                .find(&format!("<div class=\"pillar {k}\">"))
                .unwrap_or_else(|| panic!("thiếu trụ {k}"));
            let x = &html[dau..];
            let mau = "<span class=\"vi\">";
            let i = x.find(mau).expect("tên trụ") + mau.len();
            x[i..i + x[i..].find('<').expect("hết tên")].to_owned()
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn khong_ro_gio_sinh() {
    let port = mo();
    let (ma, html) = phan(
        port,
        "la-so",
        "cal=solar&d=21&m=4&y=1990&g=nam&kg=1&qy=2026",
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    co(&html, "không rõ giờ", "đầu kết quả");
    co(&html, "<div class=\"pillar hour thieu\">", "trụ giờ");
    co(&html, "Tử Vi cần giờ sinh", "Tử Vi");
    // Ba trụ đã biết đúng như khi có giờ.
    let (_, du) = phan(
        port,
        "la-so",
        "cal=solar&d=21&m=4&y=1990&t=14%3A00&g=nam&qy=2026",
    )
    .await;
    for ten in &tru(&du)[..3] {
        co(&html, &format!("<span class=\"vi\">{ten}</span>"), "trụ");
    }
    // Cùng ngày nhập theo âm lịch (26/3 Canh Ngọ) cho cùng ngày dương.
    let (ma, am) = phan(
        port,
        "la-so",
        "cal=lunar&d=26&m=3&y=1990&g=nam&kg=1&qy=2026",
    )
    .await;
    assert_eq!(ma, 200, "{am}");
    co(
        &am,
        &format!("<span class=\"vi\">{}</span>", tru(&du)[2]),
        "trụ ngày",
    );
    // Ngày Lập Hạ: trụ tháng tùy giờ nên ghi hai khả năng, không chọn thay người xem.
    let (ma, giao) = phan(port, "la-so", "cal=solar&d=6&m=5&y=1990&g=nam&kg=1&qy=2026").await;
    assert_eq!(ma, 200, "{giao}");
    co(
        &giao,
        "<div class=\"pillar month thieu\">",
        "ngày giao tiết",
    );
    co(&giao, "phải có giờ sinh mới tính được", "đại vận");
    // Ngày không có thật vẫn bị từ chối.
    for bm in [
        "cal=solar&d=31&m=2&y=1990&g=nam&kg=1",
        "cal=lunar&d=30&m=2&y=1991&leap=1&g=nam&kg=1",
    ] {
        assert_eq!(phan(port, "la-so", bm).await.0, 422, "{bm}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bat_tu_gio_ty_muon_khop_api() {
    let port = mo();
    // (biểu mẫu, dữ liệu Tử Vi để tìm ngày dương thật, giới tính)
    let bo = [
        (
            "cal=solar&d=29&m=2&y=2000&t=23%3A59&g=n%E1%BB%AF&late=next_day&qy=2026",
            nhap_tu_vi("solar", "2000-02-29 23:59", "nữ"),
        ),
        (
            "cal=lunar&d=15&m=8&y=1995&t=23%3A15&g=nam&late=next_day&qy=2026",
            json!({"gender": "nam", "query_year": 2026, "utc_offset": 7, "calendar_type": "lunar",
                "birth_time": "1995-08-15 23:15", "is_leap_month": false,
                "secondary_aux_profiles": true, "vn_stars": true}),
        ),
    ];
    for (bm, mut tv_vao) in bo {
        let (ma, html) = phan(port, "la-so", bm).await;
        assert_eq!(ma, 200, "{bm}: {html}");
        // Ngày dương thật: Tử Vi giữ ngày cũ thì `solar_date_used` là ngày sinh thật.
        tv_vao["late_zi_rule"] = json!("same_day");
        let tv = api(port, "/api/tu-vi", &tv_vao).await;
        assert_eq!(tv["calendar"]["late_zi_applied"], json!(false));
        let gio = &s(&tv_vao["birth_time"])[11..];
        let that = format!("{} {gio}", s(&tv["calendar"]["solar_date_used"]));
        let bt = api(
            port,
            "/api/bat-tu",
            &json!({"sex": tv_vao["gender"], "query_year": 2026, "utc_offset": 7,
                "birth_time": that, "late_zi_rule": "next_day"}),
        )
        .await;
        khop_bat_tu(&html, &bt);
        let mong: Vec<String> = ["year", "month", "day", "hour"]
            .iter()
            .map(|k| s(&bt["pillars"][*k]["vi"]).to_owned())
            .collect();
        assert_eq!(tru(&html), mong, "{bm}");
    }
    // Ca trong báo cáo rà soát: 29/02/2000 23:59, nữ, tính sang hôm sau.
    let (_, html) = phan(
        port,
        "la-so",
        "cal=solar&d=29&m=2&y=2000&t=23%3A59&g=n%E1%BB%AF&late=next_day&qy=2026",
    )
    .await;
    let t = tru(&html);
    assert_eq!((t[2].as_str(), t[3].as_str()), ("Mậu Ngọ", "Nhâm Tý"));
}

#[tokio::test(flavor = "multi_thread")]
async fn sinh_truoc_1968_va_tre_nho() {
    // Người sinh 1964, 1965 xem được cả ba thẻ bằng ngày dương, ngày âm và giờ Tý muộn; trẻ chưa vào đại
    // hạn đầu mở được Sổ.
    let port = mo();
    for bm in [
        "cal=solar&d=15&m=6&y=1964&t=08%3A00&g=nam&qy=2026",
        "cal=lunar&d=6&m=5&y=1964&t=08%3A00&g=nam&qy=2026",
        "cal=solar&d=14&m=6&y=1965&t=23%3A30&g=n%E1%BB%AF&late=next_day&qy=2026",
        "cal=lunar&d=15&m=5&y=1965&t=23%3A30&g=n%E1%BB%AF&late=next_day&qy=2026",
        "cal=solar&d=15&m=6&y=2025&t=08%3A00&g=nam&qy=2026",
    ] {
        for ten in ["la-so", "so", "thu-mu"] {
            let (ma, html) = phan(port, ten, bm).await;
            assert_eq!(ma, 200, "{ten} {bm}: {html}");
            assert!(!html.contains("Chưa tính được"), "{ten} {bm}");
        }
    }
    let (_, duong) = phan(
        port,
        "la-so",
        "cal=solar&d=15&m=6&y=1964&t=08%3A00&g=nam&qy=2026",
    )
    .await;
    let (_, am) = phan(
        port,
        "la-so",
        "cal=lunar&d=6&m=5&y=1964&t=08%3A00&g=nam&qy=2026",
    )
    .await;
    assert_eq!(tru(&duong), tru(&am));
    assert_eq!(tru(&duong)[0], "Giáp Thìn");
}

#[tokio::test(flavor = "multi_thread")]
async fn loi_phep_tinh_tra_422() {
    let port = mo();
    let vao = nhap_tu_vi("solar", "1899-01-01 08:00", "nam");
    let (ma, _, than) = gui(
        port,
        "POST /api/tu-vi",
        &[("Content-Type", "application/json")],
        &vao.to_string(),
    )
    .await;
    assert_eq!(ma, 422, "{than}");
    let api_loi: Value = serde_json::from_str(&than).expect("JSON");
    assert_eq!(
        api_loi["error"]["code"],
        json!("CALENDAR_HISTORICAL_BLOCKED")
    );
    for bm in [
        "cal=solar&d=1&m=1&y=1901&t=08%3A00&g=nam&qy=2026",
        "cal=lunar&d=1&m=1&y=1901&t=23%3A10&g=nam&late=next_day&qy=2026",
    ] {
        // Hai lần: lần sau cũng 422 (đoạn lỗi không vào bộ đệm).
        for _ in 0..2 {
            let (ma, html) = phan(port, "la-so", bm).await;
            assert_eq!(ma, 422, "{bm}: {html}");
            co(&html, "class=\"loi", bm);
            assert!(!html.contains("class=\"ls-kq\""), "{bm}");
        }
    }
}
