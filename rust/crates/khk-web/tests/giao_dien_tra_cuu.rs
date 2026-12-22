//! Bốn trang tra cứu của giao diện mới (Từ điển, Hỏi một việc, Công cụ khác, Về `QMystic`) qua HTTP
//! thật trên cổng loopback: trang dựng đủ; `POST /phan/<môn>` cho đúng các giá trị của `POST /api/<môn>`
//! với cùng đầu vào; lỗi nói bằng lời thường; chữ người dùng nhập được thoát; mọi thuật ngữ gạch chấm
//! có trong từ điển; biểu mẫu gửi thẳng (không JavaScript) trả cả trang.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};
use serde_json::{Value, json};

fn mo() -> u16 {
    let mut env: HashMap<String, String> = HashMap::new();
    env.insert("KHK_HOST".to_owned(), "127.0.0.1".to_owned());
    env.insert("KHK_PORT".to_owned(), "0".to_owned());
    env.insert("KHK_GIAO_DIEN".to_owned(), "moi".to_owned());
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

/// Gửi một yêu cầu thô; trả (mã, thân).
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

async fn get(port: u16, duong_dan: &str) -> (u16, String) {
    gui(
        port,
        format!("GET {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"),
    )
    .await
}

async fn post(port: u16, duong_dan: &str, kieu: &str, than: &str, them: &str) -> (u16, String) {
    gui(
        port,
        format!(
            "POST {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
             Content-Type: {kieu}\r\nContent-Length: {}\r\n{them}\r\n{than}",
            than.len()
        ),
    )
    .await
}

/// Mã hóa một biểu mẫu `application/x-www-form-urlencoded`.
fn bieu_mau(cap: &[(&str, &str)]) -> String {
    let ma = |s: &str| {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect::<String>()
    };
    cap.iter()
        .map(|(k, v)| format!("{}={}", ma(k), ma(v)))
        .collect::<Vec<_>>()
        .join("&")
}

async fn phan(port: u16, ten: &str, cap: &[(&str, &str)]) -> (u16, String) {
    post(
        port,
        &format!("/phan/{ten}"),
        "application/x-www-form-urlencoded",
        &bieu_mau(cap),
        "X-KHK-Phan: 1\r\n",
    )
    .await
}

async fn api(port: u16, mon: &str, dau_vao: &Value) -> Value {
    let (ma, than) = post(
        port,
        &format!("/api/{mon}"),
        "application/json",
        &dau_vao.to_string(),
        "",
    )
    .await;
    assert_eq!(ma, 200, "/api/{mon}: {than}");
    serde_json::from_str(&than).expect("JSON")
}

fn s(v: &Value) -> String {
    v.as_str().expect("chuỗi").to_owned()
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

/// Mọi thuật ngữ gạch chấm (`data-t`) có trong từ điển (tên hoặc tên khác).
fn kiem_thuat_ngu(html: &str) {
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
    for t in gia_tri(html, "data-t") {
        let t = t.replace("&#39;", "'");
        assert!(
            ten.contains(&t.to_lowercase()),
            "thuật ngữ không có trong từ điển: {t}"
        );
    }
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

#[tokio::test(flavor = "multi_thread")]
async fn bon_trang_dung_du() {
    let port = mo();
    let (ma, td) = get(port, "/tu-dien").await;
    assert_eq!(ma, 200);
    let tu_dien: Value = serde_json::from_str(include_str!(
        "../../../../web/giao-dien/du-lieu/tu-dien.json"
    ))
    .expect("JSON");
    let n_muc = tu_dien["muc"].as_array().expect("muc").len();
    assert_eq!(td.matches("class=\"muc\"").count(), n_muc);
    for x in [
        "Tham Lang",
        "data-h=\"甲\"",
        "id=\"td-q\"",
        "data-g=\"Quẻ\"",
    ] {
        assert!(td.contains(x), "Từ điển thiếu {x}");
    }
    let (ma, ve) = get(port, "/ve").await;
    assert_eq!(ma, 200);
    let nguon: Value =
        serde_json::from_str(include_str!("../../../../web/giao-dien/du-lieu/nguon.json"))
            .expect("JSON");
    assert_eq!(
        ve.matches("class=\"ve-hang lop-").count(),
        nguon["sach"].as_array().expect("sach").len()
    );
    assert!(ve.contains("github.com/mquan1192/khao-huyen-kinh") && ve.contains("Thư tịch"));
    let (ma, hoi) = get(port, "/hoi").await;
    assert_eq!(ma, 200);
    for x in [
        "action=\"/phan/mai-hoa\"",
        "action=\"/phan/luc-hao\"",
        "data-gieo=\"lines\"",
        "Lục Hào",
    ] {
        assert!(hoi.contains(x), "Hỏi một việc thiếu {x}");
    }
    let (ma, cc) = get(port, "/cong-cu").await;
    assert_eq!(ma, 200);
    // Mọi môn của /api/mon: có công cụ hoặc có liên kết tới trang riêng.
    let (_, mon) = get(port, "/api/mon").await;
    let mon: Value = serde_json::from_str(mon.split_once("\r\n\r\n").map_or(mon.as_str(), |x| x.1))
        .expect("JSON");
    for m in mon["mon"].as_array().expect("mon") {
        let key = s(&m["key"]);
        let co_cu = cc.contains(&format!("action=\"/phan/{key}\""));
        let co_trang = ["tu-vi", "bat-tu", "van-menh", "trach-nhat"].contains(&key.as_str())
            && cc.contains(&s(&m["ten"]));
        assert!(co_cu || co_trang, "Công cụ khác thiếu môn {key}");
    }
    assert!(cc.contains("action=\"/phan/the-co-thu\"") && cc.contains("Tử Vi · 紫微"));
    for (x, h) in [
        ("tu-dien", &td),
        ("ve", &ve),
        ("hoi", &hoi),
        ("cong-cu", &cc),
    ] {
        khong_noi_tuyen(h);
        kiem_thuat_ngu(h);
        assert!(h.contains(&format!("data-man=\"{x}\"")), "{x}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn mai_hoa_khop_api() {
    let port = mo();
    let dau_vao =
        json!({"question": "Hỏi việc", "method": "time", "cast_time": "2026-11-22 09:30"});
    let r = api(port, "mai-hoa", &dau_vao).await;
    let (ma, html) = phan(
        port,
        "mai-hoa",
        &[
            ("question", "Hỏi việc"),
            ("method", "time"),
            ("cast_time", "2026-11-22T09:30"),
            ("numbers", ""),
            ("utc_offset", "7"),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    for x in [
        s(&r["main"]["name_vi"]),
        s(&r["changed"]["name_vi"]),
        s(&r["body"]["vi"]),
        s(&r["use"]["vi"]),
        format!("data-h=\"{}\"", s(&r["main"]["name"])),
        format!("data-h=\"{}\"", s(&r["mutual"]["name"])),
        format!("vạch thứ {}, đếm từ dưới lên", r["moving_line"]),
        format!("Dụng {}", s(&r["relations"]["use"]["relation_vi"])),
        s(&r["season"]["season_vi"]),
        "Bản chữ đầy đủ".to_owned(),
        "Cách đọc quẻ".to_owned(),
    ] {
        assert!(html.contains(x.as_str()), "Mai Hoa thiếu {x:?}");
    }
    assert_eq!(
        html.matches("<i class=\"").count(),
        12,
        "hai quẻ, mỗi quẻ sáu vạch"
    );
    assert_eq!(
        html.matches("class=\"a dong\"").count() + html.matches("class=\"d dong\"").count(),
        1
    );
    kiem_thuat_ngu(&html);
    khong_noi_tuyen(&html);
    // Lời của máy (ghi chú nguồn) có mặt; dữ liệu gửi cho xuất Markdown nằm trong thuộc tính, đã thoát.
    assert!(html.contains("Ghi chú nguồn (2)"));
    assert!(html.contains("data-dau-vao=\"{&quot;"));
    // Khởi theo số.
    let r2 = api(port, "mai-hoa", &json!({"question": "x", "method": "numbers", "numbers": [5, 8], "cast_time": "2026-11-22 09:30"})).await;
    let (ma, html2) = phan(
        port,
        "mai-hoa",
        &[
            ("question", "x"),
            ("method", "numbers"),
            ("numbers", "5, 8"),
            ("cast_time", "2026-11-22T09:30"),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html2}");
    assert!(html2.contains(&s(&r2["main"]["name_vi"])));
    assert!(html2.contains(&s(&r2["changed"]["name_vi"])));
}

#[tokio::test(flavor = "multi_thread")]
async fn luc_hao_khop_api() {
    let port = mo();
    let dau_vao = json!({"question": "Hỏi việc", "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8], "useful": "妻財"});
    let r = api(port, "luc-hao", &dau_vao).await;
    let (ma, html) = phan(
        port,
        "luc-hao",
        &[
            ("question", "Hỏi việc"),
            ("cast_time", "2026-11-22T09:30"),
            ("lines", "7,8,9,7,6,8"),
            ("useful", "妻財"),
            ("utc_offset", "7"),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    assert_eq!(html.matches("<li class=\"lh-h").count(), 6);
    for l in r["main"]["lines"].as_array().expect("lines") {
        for k in ["label_vi", "spirit_vi"] {
            assert!(
                html.contains(&s(&l[k])),
                "hào {}: thiếu {}",
                l["line"],
                l[k]
            );
        }
        assert!(html.contains(&format!("data-h=\"{}{}\"", s(&l["stem"]), s(&l["branch"]))));
        for t in l["time"]["signals_vi"].as_array().expect("signals") {
            assert!(html.contains(&s(t)));
        }
        if let Some(c) = l.get("changes_to") {
            assert!(html.contains(&s(&c["label_vi"])));
        }
    }
    for x in [
        s(&r["main"]["name_vi"]),
        s(&r["changed"]["name_vi"]),
        format!(
            "Cung {}, {}",
            s(&r["main"]["palace_vi"]),
            s(&r["main"]["stage_vi"])
        ),
        s(&r["time"]["month_ganzhi"]),
        s(&r["time"]["day_ganzhi"]),
        s(&r["quai_than"]["branch_vi"]),
        "Thê Tài".to_owned(),
        "Thế".to_owned(),
        "Ứng".to_owned(),
        "Bản chữ đầy đủ".to_owned(),
        "Quái thân (theo Hỏa Châu Lâm)".to_owned(),
    ] {
        assert!(html.contains(x.as_str()), "Lục Hào thiếu {x:?}");
    }
    kiem_thuat_ngu(&html);
    // Lỗi: sáu hào sai nói bằng lời thường, mã 422.
    let (ma, loi) = phan(
        port,
        "luc-hao",
        &[
            ("question", "x"),
            ("lines", "1,2,3"),
            ("cast_time", "2026-11-22T09:30"),
        ],
    )
    .await;
    assert_eq!(ma, 422, "{loi}");
    assert!(loi.contains("Chưa tính được") && loi.contains("role=\"alert\""));
}

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::too_many_lines,
    reason = "một kịch bản thử nối tiếp bốn công cụ"
)]
async fn tam_thuc_lich_the_khop_api() {
    let port = mo();
    let r = api(
        port,
        "tam-thuc",
        &json!({"system": "qimen", "time": "2026-11-22 09:30"}),
    )
    .await;
    let (ma, html) = phan(
        port,
        "tam-thuc",
        &[
            ("system", "qimen"),
            ("time", "2026-11-22T09:30"),
            ("year", "2026"),
            ("utc_offset", "7"),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    assert_eq!(html.matches("id=\"qm-c").count(), 9);
    for p in r["palaces"].as_array().expect("palaces") {
        assert!(
            html.contains(&s(&p["palace_vi"])),
            "thiếu cung {}",
            p["palace_vi"]
        );
        if let Some(m) = p["door_vi"].as_str() {
            assert!(html.contains(m) && html.contains(" môn"));
        }
        for st in p["stars_vi"].as_array().map_or(&[][..], |v| &v[..]) {
            assert!(html.contains(&s(st)));
        }
    }
    for x in [
        s(&r["summary_vi"]),
        s(&r["zhifu"]["vi"]),
        s(&r["zhishi"]["vi"]),
        "Cách đọc bàn Kỳ Môn".to_owned(),
        "Lời sách (7)".to_owned(),
        "Chỉ từng ô theo thứ tự".to_owned(),
    ] {
        assert!(html.contains(x.as_str()), "Kỳ Môn thiếu {x:?}");
    }
    kiem_thuat_ngu(&html);
    // Thái Ất và Thất Chính: câu tóm tắt và JSON.
    let ty = api(port, "tam-thuc", &json!({"system": "taiyi", "year": 2026})).await;
    let (_, html) = phan(
        port,
        "tam-thuc",
        &[
            ("system", "taiyi"),
            ("time", "2026-11-22T09:30"),
            ("year", "2026"),
        ],
    )
    .await;
    assert!(html.contains(&s(&ty["summary_vi"])) && html.contains("Dữ liệu JSON"));
    let (ma, html) = phan(
        port,
        "tam-thuc",
        &[
            ("system", "qizheng"),
            ("time", "2026-11-22T09:30"),
            ("year", ""),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    assert!(html.contains("open=\"open\"") && html.contains("Dữ liệu JSON"));
    // Lịch tiết khí.
    let l = api(port, "lich", &json!({"action": "terms", "year": 2026})).await;
    let (ma, html) = phan(
        port,
        "lich",
        &[
            ("action", "terms"),
            ("year", "2026"),
            ("birth_time", ""),
            ("sex", ""),
            ("utc_offset", "7"),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    assert_eq!(
        html.matches("<tr>").count(),
        l["terms"].as_array().expect("terms").len()
    );
    for t in l["terms"].as_array().expect("terms") {
        assert!(html.contains(&s(&t["vi"])) && html.contains(&s(&t["local"])));
    }
    let l = api(
        port,
        "lich",
        &json!({"action": "pillars", "birth_time": "1990-05-15 14:30"}),
    )
    .await;
    let (_, html) = phan(
        port,
        "lich",
        &[
            ("action", "pillars"),
            ("birth_time", "1990-05-15T14:30"),
            ("year", ""),
        ],
    )
    .await;
    for k in ["year", "month", "day", "hour"] {
        assert!(html.contains(&s(&l["pillars"][k]["vi"])));
        assert!(html.contains(&format!("data-h=\"{}\"", s(&l["pillars"][k]["han"]))));
    }
    // Thẻ cổ thư: số thẻ khớp sổ.
    let (ma, html) = phan(port, "the-co-thu", &[("key", "紫微")]).await;
    assert_eq!(ma, 200, "{html}");
    let so = html.matches("class=\"wg the-co\"").count();
    assert!(so >= 1 && html.contains("紫微"), "{html}");
    assert!(html.contains("Bản dịch chưa được người hiệu đính"));
}

#[tokio::test(flavor = "multi_thread")]
async fn loi_va_thoat_chu_va_khong_js() {
    let port = mo();
    // Việc hỏi chứa HTML: không bao giờ vào trang dưới dạng thẻ.
    let doc = "<script>alert(1)</script>";
    let (ma, html) = phan(
        port,
        "mai-hoa",
        &[
            ("question", doc),
            ("method", "time"),
            ("cast_time", "2026-11-22T09:30"),
        ],
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    assert!(!html.contains("<script"));
    assert!(
        html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "dữ liệu xuất Markdown phải được thoát"
    );
    // Thiếu thời điểm hoặc số sai: 422, lời thường.
    let (ma, loi) = phan(
        port,
        "mai-hoa",
        &[
            ("question", "x"),
            ("method", "numbers"),
            ("numbers", "abc"),
            ("cast_time", "2026-11-22T09:30"),
        ],
    )
    .await;
    assert_eq!(ma, 422);
    assert!(loi.contains("phải là một số"), "{loi}");
    let (ma, _) = phan(port, "the-co-thu", &[("key", "")]).await;
    assert_eq!(ma, 422);
    // Gửi thẳng (không JavaScript): cả trang của màn, kết quả ở chỗ của công cụ.
    let (ma, trang) = post(
        port,
        "/phan/mai-hoa",
        "application/x-www-form-urlencoded",
        &bieu_mau(&[
            ("question", "Hỏi"),
            ("method", "time"),
            ("cast_time", "2026-11-22T09:30"),
        ]),
        "",
    )
    .await;
    assert_eq!(ma, 200);
    assert!(
        trang.starts_with("<!doctype html>")
            && trang.contains("data-man=\"hoi\"")
            && trang.contains("data-kq=\"mai-hoa\"")
    );
    let (_, trang) = post(
        port,
        "/phan/lich",
        "application/x-www-form-urlencoded",
        &bieu_mau(&[("action", "terms"), ("year", "2026")]),
        "",
    )
    .await;
    assert!(trang.contains("data-man=\"cong-cu\"") && trang.contains("data-kq=\"lich\""));
    khong_noi_tuyen(&trang);
}

/// Các đoạn từ đợt sách mới: giải mộng, điềm lạ, bấm nhanh, quẻ trong sách.
#[tokio::test(flavor = "multi_thread")]
async fn doan_tu_sach_moi() {
    let port = mo();
    let (ma, html) = phan(port, "giai-mong", &[("tu", "rắn")]).await;
    assert_eq!(ma, 200, "{html}");
    assert!(html.contains("lang=\"zh-Hant\"") || html.contains("data-h="));
    kiem_thuat_ngu(&html);
    let (ma, html) = phan(port, "giai-mong", &[("tu", "<img src=x onerror=1>")]).await;
    assert_eq!(ma, 200);
    assert!(!html.contains("<img"));
    for sai in [("tu", ""), ("muc", "999")] {
        let (ma, loi) = phan(port, "giai-mong", &[sai]).await;
        assert_eq!(ma, 422, "{sai:?}: {loi}");
    }
    let (ma, html) = phan(port, "bam-nhanh", &[("cast_time", "2026-12-22T09:40")]).await;
    assert_eq!(ma, 200, "{html}");
    assert!(html.contains("data-kq=\"bam-nhanh\""));
    assert_eq!(phan(port, "bam-nhanh", &[]).await.0, 422);
    let (ma, trang) = get(port, "/mong-diem").await;
    assert_eq!(ma, 200);
    khong_noi_tuyen(&trang);
    kiem_thuat_ngu(&trang);
    // Gửi thẳng: cả trang, đúng màn.
    let (ma, trang) = post(
        port,
        "/phan/giai-mong",
        "application/x-www-form-urlencoded",
        &bieu_mau(&[("tu", "nước")]),
        "",
    )
    .await;
    assert_eq!(ma, 200);
    assert!(trang.starts_with("<!doctype html>") && trang.contains("data-man=\"mong-diem\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn que_mau_an_du_14() {
    let port = mo();
    for (ma_que, ten) in khk_giao_dien::hoi::QUE_MAU {
        let (ma, html) = phan(port, "que-mau", &[("mau", ma_que)]).await;
        assert_eq!(ma, 200, "{ten}: {html}");
        assert_eq!(html.matches("<li class=\"lh-h").count(), 6, "{ten}");
        assert!(html.contains("Kết quả sách ghi"), "{ten}");
        assert!(
            !html.contains("archive.org") && !html.contains("KHK"),
            "{ten}"
        );
        khong_noi_tuyen(&html);
        kiem_thuat_ngu(&html);
    }
    assert_eq!(phan(port, "que-mau", &[("mau", "la")]).await.0, 422);
}
