//! Lớp dịch nhìn từ ngoài: HTML giữ cấu trúc, chữ người dùng gõ không đổi, JavaScript và từ điển khớp nguồn.

use khk_ngon_ngu::{Ngu, dich_chu_han, dich_html, dich_js, dich_tu_dien};

#[test]
fn trang_va_thuoc_tinh() {
    let vi = "<html lang=\"vi\"><p title=\"Từ điển\">Từ điển</p></html>";
    assert_eq!(
        dich_html(vi, Ngu::En),
        "<html lang=\"en\"><p title=\"Glossary\">Glossary</p></html>"
    );
    assert_eq!(
        dich_html(vi, Ngu::Ja),
        "<html lang=\"ja\"><p title=\"用語集\">用語集</p></html>"
    );
}

#[test]
fn cau_chua_co_thi_giu_nguyen() {
    let vi = "<p>Câu này cố ý không có trong bảng nào cả</p>";
    assert_eq!(dich_html(vi, Ngu::En), vi);
    assert_eq!(dich_html(vi, Ngu::Ja), vi);
}

#[test]
fn thuat_ngu_van_tra_bang_tieng_viet() {
    let en = dich_html("<button class=\"term\">Đại vận</button>", Ngu::En);
    assert!(en.contains("data-t=\"Đại vận\""), "{en}");
    assert!(!en.contains(">Đại vận<"), "{en}");
}

#[test]
fn chu_nguoi_dung_go_giu_nguyen() {
    // Khối đánh dấu translate="no".
    let ten = "<h2 translate=\"no\">Kim</h2>";
    assert_eq!(dich_html(ten, Ngu::Ja), ten);
    // Ô {t} trong câu mẫu: tên trùng thuật ngữ, có dấu chấm, có dấu ngoặc nhọn.
    for ten in ["Kim", "Bà Năm. Hai", "a {1} {2}"] {
        let en = dich_html(&format!("<p>Hỏi: {ten}</p>"), Ngu::En);
        assert_eq!(en, format!("<p>Question: {ten}</p>"));
    }
    // Chữ đã thoát không được mở ra thành thẻ.
    let en = dich_html("<p>Hỏi: &lt;b&gt;&amp;&quot;</p>", Ngu::En);
    assert_eq!(en, "<p>Question: &lt;b&gt;&amp;&quot;</p>");
}

#[test]
fn chuoi_javascript_con_trong_ma_nguon() {
    let thu_muc = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../web/giao-dien");
    let mut js = String::new();
    for tep in std::fs::read_dir(thu_muc).expect("thư mục giao diện") {
        let duong_dan = tep.expect("tệp").path();
        if duong_dan.extension().is_some_and(|d| d == "js") {
            js.push_str(&std::fs::read_to_string(duong_dan).expect("đọc JavaScript"));
        }
    }
    let bang = include_str!("../../../../du-lieu/ngon-ngu/js.tsv");
    for dong in bang
        .lines()
        .filter(|d| !d.is_empty() && !d.starts_with('#'))
    {
        let vi = dong.split('\t').next().expect("cột vi");
        assert!(
            js.contains(vi),
            "chuỗi không còn trong web/giao-dien/*.js: {vi}"
        );
    }
    assert_eq!(dich_js("x(\"Xong\")", Ngu::En), "x(\"Done\")");
}

#[test]
fn tu_dien_tim_duoc_bang_ca_hai_ten() {
    let json = r#"{"muc":[["dai-van","Đại vận","nghĩa","","",[]]]}"#;
    let en = dich_tu_dien(json, Ngu::En).expect("dịch");
    assert!(
        en.contains("\"Đại vận\"") && !en.contains("\"dai-van\",\"Đại vận\""),
        "{en}"
    );
    assert!(dich_tu_dien("{", Ngu::En).is_none());
    let han = dich_chu_han(r#"{"chu":{"天":["Thiên","trời"]},"cum":{}}"#, Ngu::En).expect("dịch");
    assert!(han.contains("tiān"), "{han}");
}

#[test]
fn chu_nhieu_nghia_theo_cho_dung() {
    let en = |s: &str| dich_html(s, Ngu::En);
    let ja = |s: &str| dich_html(s, Ngu::Ja);
    let o =
        "<label><input type=\"radio\" name=\"g\" value=\"nam\"><span>Nam</span></label><b>Nam</b>";
    assert!(en(o).ends_with("<span>Male</span></label><b>South</b>"));
    assert!(ja(o).ends_with("<span>男</span></label><b>南</b>"));
    assert_eq!(
        en("<h2 class=\"ls-ai\">Nam · 15/05/1990 · 14:30</h2>"),
        "<h2 class=\"ls-ai\">Male · 1990-05-15 · 14:30</h2>"
    );
    assert!(ja("<dd>Mão <button data-h=\"昴\">昴</button></dd>").starts_with("<dd>昴 "));
    assert!(ja("<dd>Mão <button data-h=\"卯\">卯</button></dd>").starts_with("<dd>卯 "));
    let mat = "<section data-man=\"khuon-mat\"><b>Tử Khí</b></section>";
    assert!(en(mat).contains("Zi Qi"));
    assert!(en("<b>Tử Khí</b>").contains("Si Qi"));
}

#[test]
fn tom_tat_giu_ten_nguoi() {
    let vi = "<div data-tom=\"Cưới gả · 2027 · Chú rể Kim Ất Hợi · Cô dâu Đinh Sửu\"></div>";
    let en = dich_html(vi, Ngu::En);
    assert!(
        en.contains("· 2027 · Groom Kim Yi-Hai · Bride Ding-Chou\""),
        "{en}"
    );
    let hai = "<p>Cô dâu: Xung mệnh · Chú rể: Xung mệnh</p>";
    assert_eq!(
        dich_html(hai, Ngu::En),
        "<p>Bride: Clash with birth sign · Groom: Clash with birth sign</p>"
    );
}

#[test]
fn cau_sau_ten_mon_viet_thuong() {
    let vi = "<li>Tử Vi: bản chép gốc chỉ cho hai ô bắt đầu của Hỏa, Linh, không nói cách đếm theo giờ sinh</li>";
    let en = dich_html(vi, Ngu::En);
    assert!(en.starts_with("<li>Zi Wei: The source text"), "{en}");
}

#[test]
fn bac_khong_phai_ngay() {
    let en = |s: &str| dich_html(s, Ngu::En);
    assert_eq!(en("<small>bậc 3/7</small>"), "<small>level 3/7</small>");
    assert_eq!(en("<b>22/12</b>"), "<b>12/22</b>");
    assert_eq!(en("<b>117/153</b>"), "<b>117/153</b>");
}

#[test]
fn ban_nhat_dau_cau_va_chu_han_lap() {
    let ja = |s: &str| dich_html(s, Ngu::Ja);
    let nut = "<p>Bát Trạch <button class=\"han\" data-h=\"八宅\">八宅</button>.</p>";
    assert_eq!(ja(nut), "<p>八宅。</p>");
    assert!(dich_html(nut, Ngu::En).contains("<button"));
    // Dấu câu đi liền nhãn, dấu chấm hết câu và ngoặc không lọt vào giữa câu dịch.
    assert_eq!(ja("<em>Nhà ngày nay: </em>"), "<em>今の家： </em>");
    assert_eq!(
        ja("<p>Phía trước có ao, gọi là Chu Tước.</p>"),
        "<p>前に池があるもので、朱雀と呼びます。</p>"
    );
    assert_eq!(
        ja("<p>(Lục Nhâm Đại Toàn, quyển 3)</p>"),
        "<p>(『六壬大全』巻3)</p>"
    );
    assert_eq!(ja("<p>Khôn (坤)</p>"), "<p>坤</p>");
}

/// Thẻ quẻ giờ ở trang chủ đổi theo giờ xem, nên thử đủ 64 quẻ ở chỗ quẻ biến.
#[test]
fn que_gio_du_64_que() {
    let ten: Vec<&str> = include_str!("../../khk-dich/src/ten_que.rs")
        .lines()
        .filter_map(|d| d.trim().strip_prefix("(\"")?.split('"').nth(2))
        .collect();
    assert_eq!(ten.len(), 64);
    for t in ten {
        let html = format!(
            "<div aria-label=\"Quẻ {t} biến {t}, hào 4 động\"></div><small>biến {t} · hào 4</small>"
        );
        for ngu in [Ngu::En, Ngu::Ja] {
            let (_, thieu, _) = khk_ngon_ngu::dich_html_ghi_thieu(&html, ngu);
            assert!(thieu.is_empty(), "{t}: {thieu:?}");
        }
    }
}
