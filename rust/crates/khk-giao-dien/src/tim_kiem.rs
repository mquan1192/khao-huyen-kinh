//! Phần đầu trang cho công cụ tìm kiếm và khi chia sẻ liên kết: tiêu đề, lời mô tả, Open Graph, dữ liệu có
//! cấu trúc (JSON-LD). Open Graph và JSON-LD cần địa chỉ công khai nên chỉ có khi máy chủ khai báo
//! ([`BoiCanh::voi_dia_chi`]). Địa chỉ chuẩn (canonical) gửi bằng header `Link`, do `khk-web` ghi.

use std::borrow::Cow;

use serde_json::{Value, json};

use crate::html::Html;
use crate::khung::{BoiCanh, Man};

/// Ảnh hiện khi chia sẻ liên kết, 1200 × 630 px.
const ANH: &str = "anh/chia-se.jpg";

/// Tiêu đề, lời mô tả và địa chỉ của một trang.
#[derive(Debug, Clone)]
pub(crate) struct Dau<'a> {
    /// Nội dung `<title>`.
    pub(crate) tieu_de: Cow<'a, str>,
    /// Lời mô tả, một hai câu.
    pub(crate) mo_ta: Cow<'a, str>,
    /// Đường dẫn trong ứng dụng kèm query, không có `/` đầu.
    pub(crate) duong_dan: Cow<'a, str>,
    /// Trang con của một mục: tên hiện trong đường dẫn phân cấp ở kết quả tìm kiếm.
    pub(crate) trang_con: Option<&'a str>,
}

impl Dau<'static> {
    /// Phần đầu mặc định của một màn.
    pub(crate) fn cua(man: Man) -> Self {
        let (tieu_de, mo_ta) = loi(man);
        Self {
            tieu_de: tieu_de.into(),
            mo_ta: mo_ta.into(),
            duong_dan: man.duong_dan().into(),
            trang_con: None,
        }
    }
}

/// Tiêu đề và lời mô tả của từng màn.
fn loi(man: Man) -> (&'static str, &'static str) {
    match man {
        Man::TrangChu => (
            "QMystic · Khảo Huyền Kinh: Tử Vi, lịch âm, văn khấn",
            "Tra lá số Tử Vi, Bát Tự, lịch âm, giờ hoàng đạo, ngày tốt, phong thủy và văn khấn. Mỗi kết quả ghi rõ theo sách nào.",
        ),
        Man::LaSo => (
            "Lập lá số Tử Vi, Bát Tự theo ngày giờ sinh · QMystic",
            "Nhập ngày giờ sinh dương lịch hoặc âm lịch để lập lá số Tử Vi và Bát Tự, có giải nghĩa từng ô và ghi rõ sách.",
        ),
        Man::ChonNgay => (
            "Chọn ngày tốt theo tuổi và theo việc · QMystic",
            "Xem ngày cưới hỏi, động thổ, chuyển nhà, khai trương, xuất hành theo tuổi. Mỗi ngày trong năm có điểm từ 0 đến 10 kèm lý do.",
        ),
        Man::Lich => (
            "Lịch âm dương, can chi, giờ hoàng đạo hôm nay · QMystic",
            "Lịch âm dương Việt Nam từng tháng: ngày âm, can chi, tiết khí, giờ hoàng đạo, tuổi xung, thần sát của từng ngày.",
        ),
        Man::VanKhan => (
            "Văn khấn, sắm lễ, trình tự cúng · QMystic",
            "Bài văn khấn ông Táo, giao thừa, mùng 1, ngày rằm, giỗ, nhập trạch, khai trương, kèm sắm lễ và trình tự cúng.",
        ),
        Man::PhongThuy => (
            "Phong thủy: xem hướng nhà theo tuổi · QMystic",
            "Xem hướng nhà hợp tuổi theo Bát Trạch, phi tinh Huyền Không và thời vận, từng bước với la bàn 24 sơn, tra theo sách cổ.",
        ),
        Man::TuDien => (
            "Từ điển thuật ngữ Tử Vi, Bát Tự, phong thủy · QMystic",
            "Giải nghĩa thuật ngữ Tử Vi, Bát Tự, Kỳ Môn, chọn ngày, phong thủy và chữ Hán hay gặp, kèm âm Hán Việt và tên sách.",
        ),
        Man::Hoi => (
            "Lập quẻ hỏi một việc: Mai Hoa, Lục Hào · QMystic",
            "Lập quẻ Mai Hoa, Lục Hào, Lục Nhâm từ giờ hỏi hoặc từ một con số, có lời giải theo sách.",
        ),
        Man::HopTuoi => (
            "Xem hợp tuổi cưới hỏi, làm ăn · QMystic",
            "So tuổi hai người để cưới hỏi hoặc làm ăn theo cung mệnh, can chi năm sinh, nạp âm. Mỗi kết quả ghi rõ sách nào nói.",
        ),
        Man::NhacNgay => (
            "Nhắc rằm, mùng 1, giỗ trên lịch điện thoại · QMystic",
            "Đưa rằm, mùng 1, ngày lễ, ngày giỗ âm lịch vào lịch điện thoại, nhắc trước và kèm văn khấn.",
        ),
        Man::MongDiem => (
            "Giải mộng, máy mắt, ù tai theo sách xưa · QMystic",
            "Tra giấc mơ thấy rắn, răng, nước, cá và các điềm máy mắt, ù tai, hắt hơi theo giờ, kèm câu chữ Hán trong sách.",
        ),
        Man::KhuonMat => (
            "Bản đồ khuôn mặt theo sách tướng · QMystic",
            "Chạm một vùng trên khuôn mặt để xem sách tướng xếp vùng đó vào tuổi nào, cung nào trong mười hai cung.",
        ),
        Man::KhoaHoc => (
            "Phong thủy, tử vi và khoa học · QMystic",
            "Nắng gió thật theo hướng nhà ở TP.HCM và Hà Nội, phiếu tự kiểm khi xem nhà, nghiên cứu nói gì và bài thử mù lá số.",
        ),
        Man::CongCu => (
            "Lục Hào, Kỳ Môn, Lục Nhâm, Thái Ất · QMystic",
            "Công cụ chuyên sâu: Lục Hào, Mai Hoa, Tam Thức (Kỳ Môn, Lục Nhâm, Thái Ất), lịch tiết khí và thẻ cổ thư.",
        ),
        Man::Ve => (
            "Về QMystic: nguồn sách và cách tính · QMystic",
            "QMystic (Khảo Huyền Kinh) đọc những sách nào, tính thế nào và chọn ra sao khi các sách chép khác nhau.",
        ),
    }
}

/// Ghi `<title>`, lời mô tả; có địa chỉ công khai thì thêm Open Graph và JSON-LD.
pub(crate) fn ghi(h: &mut Html, bc: &BoiCanh<'_>, man: Man, dau: &Dau<'_>) {
    h.the_chu("title", &[], &dau.tieu_de);
    h.the_rong("meta", &[("name", "description"), ("content", &dau.mo_ta)]);
    let Some(goc) = bc.dia_chi() else { return };
    let url = format!("{goc}{}", dau.duong_dan);
    let anh = format!(
        "{goc}{}",
        bc.tai_san(ANH)
            .trim_start_matches(bc.goc())
            .trim_start_matches('/')
    );
    for (ten, gia_tri) in [
        ("og:type", "website"),
        ("og:site_name", "QMystic"),
        ("og:locale", "vi_VN"),
        ("og:title", &*dau.tieu_de),
        ("og:description", &*dau.mo_ta),
        ("og:url", &url),
        ("og:image", &anh),
        ("og:image:width", "1200"),
        ("og:image:height", "630"),
        ("og:image:alt", "QMystic, Khảo Huyền Kinh"),
    ] {
        h.the_rong("meta", &[("property", ten), ("content", gia_tri)]);
    }
    h.the_rong(
        "meta",
        &[("name", "twitter:card"), ("content", "summary_large_image")],
    );
    if man == Man::TrangChu {
        json_ld(
            h,
            &json!({"@context": "https://schema.org", "@type": "WebSite", "name": "QMystic",
                    "alternateName": ["Khảo Huyền Kinh", "考玄經"], "url": goc, "inLanguage": "vi"}),
        );
    } else {
        let mut bac = vec![
            json!({"@type": "ListItem", "position": 1, "name": "QMystic", "item": goc}),
            json!({"@type": "ListItem", "position": 2, "name": man.ten(),
                   "item": format!("{goc}{}", man.duong_dan())}),
        ];
        if let Some(ten) = dau.trang_con {
            bac.push(json!({"@type": "ListItem", "position": 3, "name": ten, "item": url}));
        }
        json_ld(
            h,
            &json!({"@context": "https://schema.org", "@type": "BreadcrumbList",
                    "itemListElement": bac}),
        );
    }
}

/// Khối dữ liệu `application/ld+json`: trình duyệt không chạy khối này nên CSP `script-src 'self'` không
/// chặn. `<` viết thành `\u003c` để chữ không đóng được thẻ.
fn json_ld(h: &mut Html, v: &Value) {
    let than = v.to_string().replace('<', "\\u003c");
    h.chen_html_khong_thoat("<script type=\"application/ld+json\">");
    h.chen_html_khong_thoat(&than);
    h.chen_html_khong_thoat("</script>");
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Dau, json_ld, loi};
    use crate::html::Html;
    use crate::khung::{self, BoiCanh, Man};

    const BANG: [(&str, &str); 1] = [("anh/chia-se.jpg", "chia-se.0123456789.jpg")];

    #[test]
    fn moi_man_co_loi_rieng() {
        let mut tieu_de = BTreeSet::new();
        let mut mo_ta = BTreeSet::new();
        for man in Man::TAT_CA {
            let (t, m) = loi(man);
            assert!(t.chars().count() <= 60, "{man:?}: tiêu đề dài");
            assert!((60..=160).contains(&m.chars().count()), "{man:?}: mô tả");
            assert!(tieu_de.insert(t) && mo_ta.insert(m), "{man:?}: trùng lời");
        }
    }

    #[test]
    fn open_graph_chi_khi_co_dia_chi() {
        let bc = BoiCanh::new("", &BANG);
        let html = khung::trang(&bc, Man::VanKhan, |_| {});
        assert!(html.contains("<meta name=\"description\""));
        assert!(!html.contains("og:") && !html.contains("ld+json"));

        let bc = bc.voi_dia_chi(Some("https://a.vn/"));
        let dau = Dau {
            tieu_de: "Văn khấn: Cúng <x> · QMystic".into(),
            mo_ta: "Lời".into(),
            duong_dan: "van-khan?bai=x".into(),
            trang_con: Some("Cúng <x>"),
        };
        let html = khung::trang_rieng(&bc, Man::VanKhan, &dau, |_| {});
        for can in [
            "<title>Văn khấn: Cúng &lt;x&gt; · QMystic</title>",
            "property=\"og:url\" content=\"https://a.vn/van-khan?bai=x\"",
            "content=\"https://a.vn/a/chia-se.0123456789.jpg\"",
            "\"@type\":\"BreadcrumbList\"",
            "Cúng \\u003cx>",
        ] {
            assert!(html.contains(can), "thiếu {can}");
        }
        let html = khung::trang(&bc, Man::TrangChu, |_| {});
        assert!(html.contains("\"@type\":\"WebSite\""));
    }

    #[test]
    fn json_khong_dong_duoc_the() {
        let mut h = Html::new();
        json_ld(&mut h, &serde_json::json!({"a": "</script><b>"}));
        assert_eq!(h.xong().matches("</script>").count(), 1);
    }
}
