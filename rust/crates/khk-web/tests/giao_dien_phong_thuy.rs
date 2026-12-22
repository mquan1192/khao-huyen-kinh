//! Màn Phong thủy của giao diện mới (`KHK_GIAO_DIEN=moi`) qua HTTP thật trên cổng loopback:
//!
//! - `GET /phong-thuy`: đủ năm bước, vòng 24 sơn, danh mục thế đất / trong nhà / sông rạch / bồi bổ, Thước
//!   Lỗ Ban; mọi thuật ngữ có trong từ điển;
//! - `POST /phan/phong-thuy` (có `X-KHK-Phan`): số liệu khớp `POST /api/bat-trach` và `POST /api/phong-thuy`
//!   (`toa_huong`, `van`, `phi_tinh`, `xem_nha`) cho cùng đầu vào; không có header thì trả cả trang;
//! - `POST /phan/phong-thuy-thuoc`: cung của Thước Lỗ Ban khớp `thuoc_lo_ban`;
//! - chữ lạ trong biểu mẫu không lọt ra HTML.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};
use serde_json::{Value, json};

fn mo() -> u16 {
    let mut env: HashMap<String, String> = HashMap::new();
    for (k, v) in [
        ("KHK_HOST", "127.0.0.1"),
        ("KHK_PORT", "0"),
        ("KHK_GIAO_DIEN", "moi"),
        ("KHK_COMPUTE_PER_MIN", "10000"),
        ("KHK_RATE_PER_MIN", "10000"),
    ] {
        env.insert(k.to_owned(), v.to_owned());
    }
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Gửi một yêu cầu; trả (mã, thân).
async fn gui(port: u16, yc: String) -> (u16, String) {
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
        (ma, than.to_owned())
    })
    .await
    .expect("luồng")
}

async fn get(port: u16, duong_dan: &str) -> String {
    let (ma, than) = gui(
        port,
        format!("GET {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"),
    )
    .await;
    assert_eq!(ma, 200, "{duong_dan}");
    than
}

/// `them`: các dòng header thêm, như `"X-KHK-Phan: 1"`.
async fn post(port: u16, duong_dan: &str, ctype: &str, than: &str, them: &[&str]) -> (u16, String) {
    let mut yc = format!(
        "POST {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
         Content-Type: {ctype}\r\nContent-Length: {}\r\n",
        than.len()
    );
    for dong in them {
        yc.push_str(dong);
        yc.push_str("\r\n");
    }
    yc.push_str("\r\n");
    yc.push_str(than);
    gui(port, yc).await
}

/// Mã hóa một biểu mẫu `application/x-www-form-urlencoded`.
fn bieu_mau(cap: &[(&str, &str)]) -> String {
    let mut o = String::new();
    for (i, (k, v)) in cap.iter().enumerate() {
        if i > 0 {
            o.push('&');
        }
        for (j, x) in [k, v].into_iter().enumerate() {
            if j == 1 {
                o.push('=');
            }
            for b in x.bytes() {
                if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
                    o.push(char::from(b));
                } else {
                    let _ = write!(o, "%{b:02X}");
                }
            }
        }
    }
    o
}

async fn doan(port: u16, ten: &str, cap: &[(&str, &str)]) -> String {
    let (ma, than) = post(
        port,
        &format!("/phan/{ten}"),
        "application/x-www-form-urlencoded",
        &bieu_mau(cap),
        &["X-KHK-Phan: 1"],
    )
    .await;
    assert_eq!(ma, 200, "{ten}: {than}");
    than
}

async fn api(port: u16, duong_dan: &str, than: &Value) -> Value {
    let (ma, tra) = post(port, duong_dan, "application/json", &than.to_string(), &[]).await;
    assert_eq!(ma, 200, "{duong_dan} {than}: {tra}");
    serde_json::from_str(&tra).expect("JSON")
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}

/// Chữ như trong HTML (`&`, `<`, `>`, `"` đã thoát).
fn thoat(x: &str) -> String {
    x.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn co(html: &str, chu: &str, ngu_canh: &str) {
    assert!(
        html.contains(&thoat(chu)),
        "{ngu_canh}: thiếu {chu:?} trong đoạn HTML"
    );
}

/// Phần `data-o="<cho>"` của đoạn kết quả (đến phần kế tiếp).
fn phan<'a>(html: &'a str, cho: &str) -> &'a str {
    let mo = format!("data-o=\"{cho}\"");
    let i = html
        .find(&mo)
        .unwrap_or_else(|| panic!("không có phần {cho}"));
    let r = &html[i..];
    let j = r[mo.len()..]
        .find("class=\"pt-phan\" data-o=")
        .map_or(r.len(), |j| j + mo.len());
    &r[..j]
}

const NHA: [(&str, &str); 17] = [
    ("che_do", "o"),
    ("nam1", "1990"),
    ("gioi1", "nam"),
    ("nam2", "1992"),
    ("gioi2", "nu"),
    ("so_can", "1"),
    ("can", "1"),
    ("c1_kieu", "nha"),
    ("c1_huong", "183"),
    ("c1_cua", "離"),
    ("c1_bep", "震"),
    ("c1_phong", "坎"),
    ("c1_xay", "2015"),
    ("c1_dat", "thanh_long"),
    ("c1_noi", "xuyen_tam"),
    ("nam_xem", "2026"),
    ("thang", "3"),
];

#[tokio::test(flavor = "multi_thread")]
async fn trang_du_buoc_va_danh_muc() {
    let port = mo();
    let html = get(port, "/phong-thuy").await;
    for buoc in 1..=5 {
        assert!(html.contains(&format!("id=\"pt-b{buoc}\"")), "bước {buoc}");
    }
    assert!(html.contains("action=\"/phan/phong-thuy\""));
    assert!(html.contains("action=\"/phan/phong-thuy-thuoc\""));
    assert_eq!(html.matches("class=\"pt-son").count(), 24, "24 sơn");
    let main = &html[html.find("<main").expect("main")..html.find("</main>").expect("/main")];
    let kinh = main.matches("class=\"lg ").count() + main.matches("class=\"lg\"").count();
    assert_eq!(kinh, 1, "một tấm kính trong <main>");
    // Danh mục thế đất, trong nhà, sông rạch: mỗi mục một ô chọn với đúng id của API.
    for (hanh_dong, ten) in [
        ("the_dat", "c1_dat"),
        ("noi_hinh", "c1_noi"),
        ("the_nuoc", "c1_nuoc"),
    ] {
        let dm = api(port, "/api/phong-thuy", &json!({"action": hanh_dong})).await;
        let muc = dm["muc"].as_array().expect("muc");
        assert!(!muc.is_empty(), "{hanh_dong}");
        for m in muc {
            let o = format!("name=\"{ten}\" value=\"{}\"", s(m, "id"));
            assert!(html.contains(&o), "{hanh_dong}: thiếu ô {o}");
            co(&html, s(m, "viec"), hanh_dong);
        }
    }
    // Bồi bổ, giữ mạch và Thước Lỗ Ban.
    let bm = api(port, "/api/phong-thuy", &json!({"action": "boi_mach"})).await;
    for m in bm["muc"].as_array().expect("muc") {
        co(&html, s(m, "ten"), "boi_mach");
    }
    co(&html, "Truyền thuyết, chưa có sách", "trấn mạch");
    let tlb = api(port, "/api/phong-thuy", &json!({"action": "thuoc_lo_ban"})).await;
    for c in tlb["cung"].as_array().expect("cung") {
        co(&html, s(c, "nghia"), "thuoc_lo_ban");
    }
    // Mọi thuật ngữ (data-t) có trong từ điển.
    let tu: Value = serde_json::from_str(include_str!(
        "../../../../web/giao-dien/du-lieu/tu-dien.json"
    ))
    .expect("tu-dien.json");
    let mut co_ten = HashSet::new();
    for r in tu["muc"].as_array().expect("muc") {
        if let Some(t) = r[1].as_str() {
            co_ten.insert(t.to_lowercase());
        }
        for a in r[5]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            co_ten.insert(a.to_lowercase());
        }
    }
    let trang_ket_qua = doan(port, "phong-thuy", &NHA).await;
    for nguon in [&html, &trang_ket_qua] {
        for khuc in nguon.split("data-t=\"").skip(1) {
            let ten = &khuc[..khuc.find('"').expect("data-t")];
            let ten = ten.replace("&amp;", "&").to_lowercase();
            assert!(
                co_ten.contains(&ten),
                "thuật ngữ không có trong từ điển: {ten}"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn buoc_1_2_khop_api() {
    let port = mo();
    let html = doan(port, "phong-thuy", &NHA).await;
    assert!(!html.contains("<!doctype"), "chỉ đoạn");

    // Bước 1: Bát Trạch của hai người.
    let mut cung = Vec::new();
    for (nam, gioi) in [(1990, "nam"), (1992, "nu")] {
        let bt = api(
            port,
            "/api/bat-trach",
            &json!({"year": nam, "gender": gioi}),
        )
        .await;
        let m = &bt["menh"];
        let o = format!(
            "</button> {} <button type=\"button\" class=\"han pt-han\" data-h=\"{}\"",
            s(m, "vi"),
            s(m, "gua")
        );
        assert!(phan(&html, "s1").contains(&o), "bat-trach: thiếu {o}");
        co(phan(&html, "s1"), s(m, "ganzhi_vi"), "bat-trach");
        cung.push(s(m, "gua").to_owned());
        if nam == 1990 {
            for d in bt["directions"].as_array().expect("directions") {
                co(phan(&html, "s1"), s(&d["star"], "vi"), "sao Bát Trạch");
            }
        }
    }
    assert!(html.contains("Chủ nhà 1990 · Khảm · Người thứ hai 1992 · Đoài"));

    // Bước 2: tọa hướng.
    let toa = api(
        port,
        "/api/phong-thuy",
        &json!({"action": "toa_huong", "huong": 183.0}),
    )
    .await;
    co(&html, s(&toa, "goi"), "toa_huong");
    co(
        phan(&html, "s2"),
        &format!("lệch 3° về phía {}", s(&toa["huong"]["ke"], "vi")),
        "lech",
    );

    // Không JavaScript: cả trang, kết quả ở #pt-kq.
    let (ma, trang) = post(
        port,
        "/phan/phong-thuy",
        "application/x-www-form-urlencoded",
        &bieu_mau(&NHA),
        &[],
    )
    .await;
    assert_eq!(ma, 200);
    assert!(trang.starts_with("<!doctype html>"));
    let kq = &trang[trang.find("id=\"pt-kq\"").expect("#pt-kq")..];
    co(kq, s(&toa, "goi"), "trang không JS");
}

#[tokio::test(flavor = "multi_thread")]
async fn buoc_4_khop_api() {
    let port = mo();
    let html = doan(port, "phong-thuy", &NHA).await;
    // Bước 4: vận, sao năm, phi tinh.
    let van = api(
        port,
        "/api/phong-thuy",
        &json!({"action": "van", "nam": 2026}),
    )
    .await;
    let v = van["van"]["so"].as_i64().expect("van.so");
    let o = format!("Vận {v}</button>, sao {}</h3>", s(&van["van"], "sao"));
    assert!(phan(&html, "van").contains(&o), "van: thiếu {o}");
    let nien = van["nien"]["cung"].as_array().expect("nien.cung");
    let giua = nien.iter().find(|c| s(c, "cung") == "中").expect("giữa");
    co(
        phan(&html, "nien"),
        &format!("Sao năm 2026: {} vào giữa", s(giua, "sao")),
        "sao năm",
    );
    for c in nien {
        co(phan(&html, "nien"), s(c, "sao"), "sao năm");
    }
    let phi = api(
        port,
        "/api/phong-thuy",
        &json!({"action": "phi_tinh", "huong": 183.0, "nam": 2015, "nam_xem": 2026, "thang_xem": 3}),
    )
    .await;
    let hk = phan(&html, "hk");
    for x in phi["cung"].as_array().expect("cung") {
        let nhan = match s(x, "la") {
            "son" => "Sau lưng",
            "huong" => "Trước mặt",
            _ if s(x, "cung") == "中" => "Giữa",
            _ => s(x, "phuong"),
        };
        let aria = format!(
            "{nhan}: sơn {}, hướng {}, vận {}",
            x["son"], x["huong"], x["van"]
        );
        assert!(hk.contains(&aria), "phi tinh: thiếu {aria}");
    }
    for c in phi["cach"].as_array().expect("cach") {
        co(hk, s(c, "ten"), "cách cục");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn buoc_5_khop_api() {
    let port = mo();
    let html = doan(port, "phong-thuy", &NHA).await;
    let mut cung = Vec::new();
    for (nam, gioi) in [(1990, "nam"), (1992, "nu")] {
        let bt = api(
            port,
            "/api/bat-trach",
            &json!({"year": nam, "gender": gioi}),
        )
        .await;
        cung.push(s(&bt["menh"], "gua").to_owned());
    }
    // Bước 5: điều kỵ, điều hợp, cách sửa.
    let xem = api(
        port,
        "/api/phong-thuy",
        &json!({"action": "xem_nha", "nguoi": cung, "huong": 183, "cua": "離", "bep": "震",
                "phong": "坎", "the_dat": ["thanh_long"], "noi_hinh": ["xuyen_tam"]}),
    )
    .await;
    let dem = &xem["dem"];
    let t5 = format!("{} điều kỵ", dem["ky"]);
    assert!(html.contains(&t5), "thiếu {t5}");
    let t5 = format!("{} điều hợp", dem["hop"]);
    assert!(html.contains(&t5), "thiếu {t5}");
    let s5 = phan(&html, "s5");
    for m in xem["muc"].as_array().expect("muc") {
        let ten = if s(m, "nhom") == "sao" {
            s(&m["sao"], "vi")
        } else {
            s(m, "ten")
        };
        assert!(!ten.is_empty(), "mục không tên: {m}");
        co(s5, ten, "xem_nha");
    }
    for c in xem["cai_tao"].as_array().into_iter().flatten() {
        let ten = s(c, "ten");
        if !ten.is_empty() {
            co(s5, ten, "cải tạo");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn chon_nha_chung_cu() {
    let port = mo();
    let html = doan(
        port,
        "phong-thuy",
        &[
            ("che_do", "chon"),
            ("nam1", "1985"),
            ("gioi1", "nu"),
            ("so_can", "2"),
            ("can", "2"),
            ("c1_kieu", "nha"),
            ("c1_huong", "90"),
            ("c2_kieu", "cc"),
            ("c2_lay", "ban_cong"),
            ("c2_huong", "40"),
            ("c2_ban_cong", "95"),
            ("c2_bep", "坤"),
            ("nam_xem", "2026"),
        ],
    )
    .await;
    let bt = api(
        port,
        "/api/bat-trach",
        &json!({"year": 1985, "gender": "nu"}),
    )
    .await;
    let gua = s(&bt["menh"], "gua").to_owned();
    // Căn đang điền là căn 2 (chung cư, lấy ban công): tọa hướng theo 95°.
    let toa = api(
        port,
        "/api/phong-thuy",
        &json!({"action": "toa_huong", "huong": 95.0}),
    )
    .await;
    co(phan(&html, "s2"), s(&toa, "goi"), "căn 2");
    for (huong, them) in [
        (90, json!({})),
        (40, json!({"ban_cong": 95, "lay": "ban_cong", "bep": "坤"})),
    ] {
        let mut p = json!({"action": "xem_nha", "nguoi": [gua], "huong": huong,
                           "the_dat": [], "noi_hinh": []});
        for (k, v) in them.as_object().expect("obj") {
            p[k] = v.clone();
        }
        let xem = api(port, "/api/phong-thuy", &p).await;
        co(&html, s(&xem["toa_huong"], "goi"), "so căn");
    }
    assert!(html.contains("So 2 căn"));
}

#[tokio::test(flavor = "multi_thread")]
async fn thuoc_lo_ban_khop_api() {
    let port = mo();
    for (cap, yc) in [
        (
            vec![("don", "cm"), ("so", "81"), ("tho", "28.8")],
            json!({"action": "thuoc_lo_ban", "cm": 81.0, "thuoc_tho_cm": 28.8}),
        ),
        (
            vec![("don", "tac"), ("so", "17,5")],
            json!({"action": "thuoc_lo_ban", "tac": 17.5}),
        ),
    ] {
        let html = doan(port, "phong-thuy-thuoc", &cap).await;
        let r = api(port, "/api/phong-thuy", &yc).await;
        co(&html, s(&r["cung"], "vi"), "cung");
        co(&html, s(&r["cung"], "nghia"), "nghĩa");
        co(&html, s(&r["mat_sau"], "vi"), "mặt sau");
    }
    let html = doan(port, "phong-thuy-thuoc", &[("don", "cm"), ("so", "")]).await;
    assert!(html.contains("data-o=\"tlb\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn chu_la_khong_lot_ra_html() {
    let port = mo();
    let ac = "<img src=x onerror=alert(1)>\"'";
    let mut cap: Vec<(&str, &str)> = NHA.to_vec();
    for k in [
        "che_do", "nam1", "gioi1", "c1_huong", "c1_cua", "c1_dat", "c1_xay", "nam_xem", "thang",
    ] {
        cap.push((k, ac));
    }
    cap.push(("c1_nuoc", ac));
    let html = doan(port, "phong-thuy", &cap).await;
    assert!(!html.contains("<img"), "{html}");
    let html = doan(
        port,
        "phong-thuy-thuoc",
        &[("don", ac), ("so", ac), ("tho", ac)],
    )
    .await;
    assert!(!html.contains("<img"));
}

/// Phép tính báo lỗi (năm ngoài khoảng của sách, số đo quá lớn): 422 như `/api/*`, các phần khác vẫn có,
/// lần gửi sau cũng 422 (không giữ trong bộ đệm).
#[tokio::test(flavor = "multi_thread")]
async fn loi_phep_tinh_tra_422() {
    let port = mo();
    let (ma, _) = post(
        port,
        "/api/bat-trach",
        "application/json",
        &json!({"year": 1850, "gender": "nam"}).to_string(),
        &[],
    )
    .await;
    assert_eq!(ma, 422);
    let mut nam_sinh: Vec<(&str, &str)> = NHA.to_vec();
    nam_sinh[1] = ("nam1", "1850");
    let mut nam_xem: Vec<(&str, &str)> = NHA.to_vec();
    nam_xem[15] = ("nam_xem", "3000");
    for (ten, cap, phan_loi) in [("năm sinh", nam_sinh, "s1"), ("năm xem", nam_xem, "van")] {
        for _ in 0..2 {
            let (ma, html) = post(
                port,
                "/phan/phong-thuy",
                "application/x-www-form-urlencoded",
                &bieu_mau(&cap),
                &["X-KHK-Phan: 1"],
            )
            .await;
            assert_eq!(ma, 422, "{ten}");
            assert!(
                phan(&html, phan_loi).contains("class=\"loi\""),
                "{ten}: lời báo ở phần {phan_loi}"
            );
            for cho in ["kl", "s1", "s2", "van", "nien", "hk", "s5"] {
                phan(&html, cho);
            }
        }
    }
    let (ma, html) = post(
        port,
        "/phan/phong-thuy-thuoc",
        "application/x-www-form-urlencoded",
        "don=tac&so=99999",
        &["X-KHK-Phan: 1"],
    )
    .await;
    assert_eq!(ma, 422);
    assert!(html.contains("data-o=\"tlb\"") && html.contains("class=\"loi\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn cua_phong_bep() {
    let port = mo();
    let o = [
        ("b_cua", "乾"),
        ("b_chu", "坤"),
        ("b_bep", "艮"),
        ("b_menh", "坎"),
    ];
    let html = doan(port, "phong-thuy-bep", &o).await;
    for x in ["Sách khen cách này", "Người chủ mệnh Khảm", "Bàn thờ đặt ở"] {
        assert!(html.contains(x), "thiếu {x}: {html}");
    }
    let html = doan(port, "phong-thuy-bep", &[]).await;
    assert!(html.contains("Chọn cửa chính và phòng chính"));
}
