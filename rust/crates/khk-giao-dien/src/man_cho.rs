//! Khung chờ của các trang chưa dựng: tiêu đề và một dòng ngắn, không có dữ liệu mẫu. Các chặng
//! R4b–R4e thay bằng trang thật.

use crate::html::Html;
use crate::khung::{self, BoiCanh, Man};

/// Một dòng giới thiệu của trang.
fn mo_ta(man: Man) -> &'static str {
    match man {
        Man::TrangChu => "Âm lịch, can chi, giờ hoàng đạo của hôm nay.",
        Man::LaSo => "Tử Vi, Bát Tự, Sổ vận mệnh. Trang này đang được làm lại.",
        Man::ChonNgay => "Chọn ngày theo việc và tuổi. Trang này đang được làm lại.",
        Man::Lich => "Lịch tháng, lịch năm, giờ hoàng đạo. Trang này đang được làm lại.",
        Man::VanKhan => "Bài khấn, sắm lễ cho Tết, giỗ, rằm. Trang này đang được làm lại.",
        Man::PhongThuy => "Tọa hướng, Bát Trạch, Huyền Không. Trang này đang được làm lại.",
        Man::TuDien => "Thuật ngữ, chữ Hán. Trang này đang được làm lại.",
        Man::Hoi => "Lập một quẻ cho việc đang hỏi. Trang này đang được làm lại.",
        Man::HopTuoi => "So tuổi hai người theo sách.",
        Man::NhacNgay => "Nhắc rằm, lễ, giỗ bằng lịch điện thoại.",
        Man::MongDiem => "Giải mộng, điềm lạ theo giờ.",
        Man::KhuonMat => "Vùng trên mặt theo tuổi và mười hai cung.",
        Man::KhoaHoc => "Nắng gió theo hướng nhà, phiếu xem nhà, nghiên cứu, thử mù lá số.",
        Man::CongCu => "Lục Hào, Mai Hoa, Tam Thức, thẻ cổ thư. Trang này đang được làm lại.",
        Man::Ve => {
            "Khảo Huyền Kinh: tra xét điều huyền diệu theo sách xưa. Trang này đang được làm lại."
        }
    }
}

/// Nội dung `<main>` của một màn chờ; `ket_qua` là đoạn HTML (đã dựng bởi crate này) chèn vào khi
/// biểu mẫu gửi không có JavaScript.
pub fn noi_dung(h: &mut Html, man: Man, ket_qua: Option<&str>) {
    let ma = man.ma();
    h.the(
        "section",
        &[
            ("class", "scr man-cho"),
            ("aria-labelledby", "h-man"),
            ("data-man", ma),
        ],
        |h| {
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], man.ten());
                h.the_chu("p", &[("class", "mu")], mo_ta(man));
            });
            h.the("div", &[("id", "ket-qua"), ("class", "ket-qua")], |h| {
                if let Some(html) = ket_qua {
                    h.chen_html_khong_thoat(html);
                }
            });
        },
    );
}

/// Dựng cả trang của một màn chờ.
pub fn trang(bc: &BoiCanh<'_>, man: Man, ket_qua: Option<&str>) -> String {
    khung::trang(bc, man, |h| noi_dung(h, man, ket_qua))
}
