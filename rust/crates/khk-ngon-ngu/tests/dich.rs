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
