//! Hỏi một việc (`/hoi`, bản D2): gieo một quẻ cho việc đang hỏi, bằng Mai Hoa (theo giờ hoặc theo
//! số) hoặc Lục Hào (sáu số của sáu lần gieo, có nút gieo bằng ba đồng xu). Biểu mẫu gửi tới
//! `POST /phan/mai-hoa` hoặc `POST /phan/luc-hao`; kết quả (xem [`crate::que`]) chèn vào cột bên phải.
//!
//! Việc hỏi và các số gieo không nằm trong URL; trình duyệt không lưu gì.

use serde_json::Value;

use crate::bieu_mau::{Kieu, MUI_GIO, MacDinh, Truong, bieu_mau, s};
use crate::html::Html;
use crate::huong_dan::{LUC_HAO, MAI_HOA, the_huong_dan};
use crate::khung::{self, BoiCanh, Man};
use crate::tu_dien::loi_thuong;

/// Ô của Mai Hoa (như `FORMS["mai-hoa"]` của bản cũ).
pub(crate) const TRUONG_MAI_HOA: [Truong; 5] = [
    Truong::moi("question", "Việc muốn xem", Kieu::Chu).bat_buoc(),
    Truong::moi(
        "method",
        "Cách khởi quẻ",
        Kieu::Chon(&[
            ("time", "Theo năm tháng ngày giờ"),
            ("numbers", "Theo số đếm"),
        ]),
    ),
    Truong::moi("cast_time", "Lúc khởi quẻ", Kieu::ThoiGian)
        .goi_y("giờ địa phương")
        .mac_dinh(MacDinh::BayGio),
    Truong::moi("numbers", "Số đếm (nếu khởi theo số)", Kieu::Chu)
        .mau("5 hoặc 5,8")
        .goi_y("một số thì ghép với giờ"),
    MUI_GIO,
];

/// Ô của Lục Hào (như `FORMS["luc-hao"]` của bản cũ).
pub(crate) const TRUONG_LUC_HAO: [Truong; 5] = [
    Truong::moi("question", "Việc muốn xem", Kieu::Chu).bat_buoc(),
    Truong::moi("cast_time", "Lúc gieo quẻ", Kieu::ThoiGian)
        .goi_y("giờ địa phương")
        .mac_dinh(MacDinh::BayGio),
    Truong::moi("lines", "Sáu hào, từ hào sơ (dưới) lên", Kieu::Chu)
        .mau("7,8,9,7,6,8")
        .goi_y("6 lão âm động, 7 thiếu dương, 8 thiếu âm, 9 lão dương động")
        .bat_buoc(),
    Truong::moi(
        "useful",
        "Dụng thần",
        Kieu::Chon(&[
            ("", "(chưa chọn)"),
            ("父母", "Phụ Mẫu (nhà cửa, giấy tờ)"),
            ("兄弟", "Huynh Đệ"),
            ("官鬼", "Quan Quỷ (công việc)"),
            ("妻財", "Thê Tài (tiền bạc)"),
            ("子孫", "Tử Tôn"),
        ]),
    ),
    MUI_GIO,
];

/// Mô tả của một môn trong `GET /api/mon` (hoặc `None`).
pub(crate) fn tim_mon<'v>(mon: &'v [Value], key: &str) -> Option<&'v Value> {
    mon.iter().find(|m| s(m, "key") == key)
}

/// Thêm nút "Gieo bằng ba đồng xu" cho ô sáu hào (JavaScript điền sáu số 6 đến 9).
pub(crate) fn nut_dong_xu(h: &mut Html) {
    h.the("div", &[("class", "bm-xu")], |h| {
        h.the_chu(
            "button",
            &[
                ("type", "button"),
                ("class", "nut phu"),
                ("data-gieo", "lines"),
            ],
            "Gieo bằng ba đồng xu",
        );
        h.the_chu(
            "small",
            &[("class", "mu"), ("data-gieo-tb", "1"), ("role", "status")],
            "Bấm để gieo đủ sáu lần; số điền vào ô trên.",
        );
    });
}

/// Nội dung `<main>`. `tab` là `mai-hoa` hoặc `luc-hao` (thẻ đang mở); `ket_qua` là đoạn HTML của một
/// lần gửi biểu mẫu không có JavaScript.
pub fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, mon: &[Value], tab: &str, ket_qua: Option<&str>) {
    let tab = if tab == "luc-hao" {
        "luc-hao"
    } else {
        "mai-hoa"
    };
    let mo_ta = loi_thuong("Mai Hoa Dịch Số").unwrap_or("Lập một quẻ cho việc đang hỏi.");
    h.the(
        "section",
        &[("class", "scr hq"), ("aria-labelledby", "h-man"), ("data-man", "hoi")],
        |h| {
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], "Hỏi một việc");
                h.the_chu("p", &[("class", "mu")], mo_ta);
            });
            h.the(
                "div",
                &[("class", "sub"), ("role", "group"), ("aria-label", "Cách hỏi"), ("data-tabs", "hq")],
                |h| {
                    for (ma, ten) in [("mai-hoa", "Mai Hoa"), ("luc-hao", "Lục Hào")] {
                        h.the_chu(
                            "button",
                            &[
                                ("type", "button"),
                                ("data-tab", ma),
                                ("aria-pressed", if ma == tab { "true" } else { "false" }),
                            ],
                            ten,
                        );
                    }
                },
            );
            h.the("div", &[("class", "hq-wrap")], |h| {
                h.the("div", &[("class", "hq-trai")], |h| {
                    h.the(
                        "section",
                        &[("class", "wg hq-bang"), ("data-bang", "mai-hoa"), ("aria-label", "Mai Hoa")],
                        |h| {
                            the_huong_dan(h, MAI_HOA, false);
                            h.the_chu(
                                "p",
                                &[("class", "mu hq-dan")],
                                "Khởi quẻ nhanh từ thời điểm hoặc con số; xét Thể và Dụng theo sách Mai Hoa Dịch Số.",
                            );
                            bieu_mau(
                                h,
                                bc,
                                "mai-hoa",
                                "#ket-qua",
                                &TRUONG_MAI_HOA,
                                tim_mon(mon, "mai-hoa").and_then(|m| m.get("vi_du")),
                                |_| {},
                            );
                        },
                    );
                    h.the(
                        "section",
                        &[("class", "wg hq-bang"), ("data-bang", "luc-hao"), ("aria-label", "Lục Hào")],
                        |h| {
                            the_huong_dan(h, LUC_HAO, false);
                            h.the_chu(
                                "p",
                                &[("class", "mu hq-dan")],
                                "An quẻ theo sách Tăng San Bốc Dịch từ sáu số của sáu lần gieo: nạp giáp, thế ứng, lục thân, lục thần, tuần không, quẻ biến.",
                            );
                            bieu_mau(
                                h,
                                bc,
                                "luc-hao",
                                "#ket-qua",
                                &TRUONG_LUC_HAO,
                                tim_mon(mon, "luc-hao").and_then(|m| m.get("vi_du")),
                                nut_dong_xu,
                            );
                        },
                    );
                });
                h.the(
                    "div",
                    &[("id", "ket-qua"), ("class", "ket-qua hq-kq"), ("aria-live", "polite")],
                    |h| {
                        if let Some(html) = ket_qua {
                            h.chen_html_khong_thoat(html);
                        } else {
                            crate::bieu_mau::kq_cho(h, "i-hoi");
                        }
                    },
                );
            });
        },
    );
}

/// Dựng cả trang Hỏi một việc.
pub fn trang(bc: &BoiCanh<'_>, mon: &[Value], tab: &str, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::Hoi, |h| noi_dung(h, bc, mon, tab, ket_qua))
}

#[cfg(test)]
mod tests {
    use super::trang;
    use crate::khung::BoiCanh;
    use serde_json::json;

    #[test]
    fn hai_bieu_mau_va_ket_qua() {
        let mon = [json!({"key": "mai-hoa", "vi_du": {"question": "Hỏi"}})];
        let html = trang(
            &BoiCanh::new("/khk", &[("x", "y")]),
            &mon,
            "luc-hao",
            Some("<p>kq</p>"),
        );
        assert!(html.contains("action=\"/khk/phan/mai-hoa\""));
        assert!(html.contains("action=\"/khk/phan/luc-hao\""));
        assert!(html.contains("data-gieo=\"lines\""));
        assert!(html.contains("<p>kq</p>"));
        assert!(html.contains("data-tab=\"luc-hao\" aria-pressed=\"true\""));
        assert!(html.contains("name=\"lines\""));
        assert!(html.contains("Thê Tài"));
        assert!(!html.contains(" style="));
    }
}
