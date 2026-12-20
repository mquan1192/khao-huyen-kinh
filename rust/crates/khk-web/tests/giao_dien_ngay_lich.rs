//! Chọn ngày, Lịch, Văn khấn của giao diện mới (R4c) qua HTTP thật: các trường chính của trang khớp
//! JSON của `/api/xem-ngay`, `/api/lich-thang`, `/api/van-khan` với cùng đầu vào; chữ người dùng nhập
//! được thoát; ngày sinh chỉ đi trong thân POST.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;

use khk_web::{CauHinh, May};
use serde_json::{Value, json};

fn mo() -> u16 {
    let mut env: HashMap<String, String> = HashMap::new();
    env.insert("KHK_GIAO_DIEN".into(), "moi".into());
    env.insert("KHK_HOST".into(), "127.0.0.1".into());
    env.insert("KHK_PORT".into(), "0".into());
    env.insert("KHK_RATE_PER_MIN".into(), "10000".into());
    env.insert("KHK_COMPUTE_PER_MIN".into(), "10000".into());
    let cfg = CauHinh::tu_env(&env).expect("cấu hình");
    let cong = khk_web::mo_cong(khk_web::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
    let port = cong.local_addr().expect("cổng").port();
    tokio::spawn(khk_web::chay(cong, Arc::new(May::new(cfg))));
    port
}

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

async fn post(port: u16, duong_dan: &str, loai: &str, than: &str, them: &str) -> (u16, String) {
    gui(
        port,
        format!(
            "POST {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Type: {loai}\r\n{them}Content-Length: {}\r\n\r\n{than}",
            than.len()
        ),
    )
    .await
}

async fn api(port: u16, mon: &str, v: &Value) -> Value {
    let (ma, than) = post(
        port,
        &format!("/api/{mon}"),
        "application/json",
        &v.to_string(),
        "",
    )
    .await;
    assert_eq!(ma, 200, "{mon}: {than}");
    serde_json::from_str(&than).expect("JSON")
}

const FORM: &str = "act=%E5%AB%81%E5%A8%B6&khac=&prole=co_dau&pname=%3Cimg+src%3Dx+onerror%3Dalert(1)%3E&pbirth=1997-08-20\
    &prole=chu_re&pname=&pbirth=1995-03-04&site=&year=2027&tu=1&den=12";

#[tokio::test(flavor = "multi_thread")]
async fn chon_ngay_khop_api() {
    let port = mo();
    let (ma, html) = post(
        port,
        "/phan/chon-ngay",
        "application/x-www-form-urlencoded",
        FORM,
        "X-KHK-Phan: 1\r\n",
    )
    .await;
    assert_eq!(ma, 200, "{html}");
    let r = api(
        port,
        "xem-ngay",
        &json!({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-12-31", "people": [
            {"role": "co_dau", "name": "<img src=x onerror=alert(1)>", "birth_date": "1997-08-20"},
            {"role": "chu_re", "name": "", "birth_date": "1995-03-04"}]}),
    )
    .await;
    let ngay = r["days"].as_array().expect("days");
    assert_eq!(ngay.len(), 365);
    for d in ngay.iter().step_by(17) {
        let date = d["date"].as_str().expect("date");
        assert!(
            html.contains(&format!("id=\"n-{date}\"")),
            "thiếu bảng {date}"
        );
        let (m, n) = (
            date[5..7].parse::<u32>().unwrap(),
            date[8..].parse::<u32>().unwrap(),
        );
        let nhan = format!(
            "{n}/{m}: {} {} điểm",
            d["level_vi"].as_str().unwrap(),
            d["score"]
        );
        assert!(html.contains(&nhan), "thiếu nhãn {nhan}");
    }
    // Số ngày mỗi mức ở chú giải.
    for m in r["scale"].as_array().expect("scale") {
        let n = r["counts"][m["key"].as_str().unwrap()].as_i64().unwrap();
        assert!(
            html.contains(&format!("{n} ngày")),
            "số ngày mức {}",
            m["key"]
        );
    }
    // Ngày xung tuổi, giờ hoàng đạo và tục lệ của một ngày có đủ trường.
    let d = ngay
        .iter()
        .find(|d| !d["conflicts"].as_array().unwrap().is_empty())
        .expect("có ngày xung");
    let id = format!("id=\"n-{}\"", d["date"].as_str().unwrap());
    let bang = &html[html.find(&id).unwrap()..];
    let bang = &bang[..bang.find("</section>").unwrap()];
    assert!(bang.contains("Xung tuổi"));
    assert!(bang.contains("Giờ hoàng đạo"));
    assert!(bang.contains(d["conflicts"][0]["relation_vi"].as_str().unwrap()));
    assert!(html.contains("Tục lệ Việt"));
    assert!(html.contains("Tháng đại lợi"));
    // Tên người dùng nhập được thoát; ngày sinh không có trong địa chỉ nào.
    assert!(!html.contains("<img"));
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(!html.contains(" style="));
}

#[tokio::test(flavor = "multi_thread")]
async fn chon_ngay_loi_va_khong_js() {
    let port = mo();
    let (ma, html) = post(
        port,
        "/phan/chon-ngay",
        "application/x-www-form-urlencoded",
        "act=x&pbirth=",
        "X-KHK-Phan: 1\r\n",
    )
    .await;
    assert_eq!(ma, 422);
    assert!(html.contains("Nhập ngày sinh ít nhất một người"));
    let (ma, trang) = post(
        port,
        "/phan/chon-ngay",
        "application/x-www-form-urlencoded",
        FORM,
        "",
    )
    .await;
    assert_eq!(ma, 200);
    assert!(trang.starts_with("<!doctype html>"));
    assert!(trang.contains("cn-kq"));
    assert!(trang.contains("name=\"act\""), "trang đầy đủ có biểu mẫu");
    let (ma, trang) = get(port, "/chon-ngay").await;
    assert_eq!(ma, 200);
    assert!(trang.contains("action=\"/phan/chon-ngay\""));
    assert!(
        !trang.contains("1997"),
        "trang biểu mẫu không chứa ngày sinh"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn lich_khop_api() {
    let port = mo();
    let r = api(port, "lich-thang", &json!({"year": 2027, "month": 1})).await;
    let (ma, html) = get(port, "/lich?thang=2027-01&ngay=2027-01-15").await;
    assert_eq!(ma, 200);
    for d in r["days"].as_array().expect("days") {
        let date = d["date"].as_str().unwrap();
        assert!(html.contains(&format!("id=\"d-{date}\"")), "{date}");
        let nhan = format!("âm lịch {}/{}", d["lunar"]["day"], d["lunar"]["month"]);
        assert!(html.contains(&nhan), "{date}: {nhan}");
        assert!(html.contains(d["ganzhi"]["day"]["vi"].as_str().unwrap()));
    }
    for t in r["terms"].as_array().expect("terms") {
        assert!(html.contains(t["vi"].as_str().unwrap()));
    }
    assert!(html.contains("href=\"/lich?thang=2027-02\""));
    assert!(html.contains("href=\"/lich?thang=2026-12\""));
    assert!(html.contains("href=\"/lich?nam=2027\""));
    // Chỉ ngày được chọn không ẩn.
    let chon = html.find("id=\"d-2027-01-15\"").unwrap();
    assert!(!html[chon..chon + 200].contains("hidden"));
    // Lịch năm: mười hai tháng.
    let (ma, nam) = get(port, "/lich?nam=2027").await;
    assert_eq!(ma, 200);
    assert_eq!(nam.matches("class=\"lv-mini wg\"").count(), 12);
    // Tham số hỏng thì về tháng hiện tại, không lỗi.
    assert_eq!(get(port, "/lich?thang=abc&ngay=zz").await.0, 200);
    assert_eq!(get(port, "/lich?nam=3000").await.0, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn van_khan_khop_api() {
    let port = mo();
    let ds = api(port, "van-khan", &json!({"action": "list"})).await;
    let (ma, html) = get(port, "/van-khan").await;
    assert_eq!(ma, 200);
    let le = ds["le"].as_array().expect("le");
    assert_eq!(le.len(), 20);
    assert_eq!(html.matches("class=\"wg fx-spot vk-le\"").count(), 20);
    for l in le {
        assert!(html.contains(&format!(
            "href=\"/van-khan?bai={}\"",
            l["id"].as_str().unwrap()
        )));
    }
    let b = api(
        port,
        "van-khan",
        &json!({"bai": "dong_tho", "ngay": "2027-03-05"}),
    )
    .await;
    let (ma, trang) = get(port, "/van-khan?bai=dong_tho&ngay=2027-03-05").await;
    assert_eq!(ma, 200);
    assert!(trang.contains(b["ten"].as_str().unwrap()));
    assert!(trang.contains(b["ngay"]["can_chi_ngay"].as_str().unwrap()));
    for p in b["bai_khan"].as_array().unwrap() {
        assert!(trang.contains(p["ten"].as_str().unwrap()));
    }
    for x in b["sam_le"]["chung"].as_array().unwrap() {
        let x = x.as_str().unwrap();
        assert!(trang.contains(&x.replace('&', "&amp;")), "{x}");
    }
    assert!(
        trang.contains("data-k=\"tin_chu\""),
        "chỗ trống để trình duyệt điền"
    );
    assert!(!trang.contains("{tin_chu}"));
    // Không có câu Nam mô, mã lạ, ngày sai.
    let (ma, k) = get(port, "/van-khan?bai=dong_tho&ngay=2027-03-05&phat=0").await;
    assert_eq!(ma, 200);
    assert!(
        k.matches("Nam mô A Di Đà Phật").count() < trang.matches("Nam mô A Di Đà Phật").count()
    );
    assert_eq!(get(port, "/van-khan?bai=khong-co").await.0, 422);
    assert_eq!(
        get(port, "/van-khan?bai=dong_tho&ngay=2027-13-45").await.0,
        422
    );
}
