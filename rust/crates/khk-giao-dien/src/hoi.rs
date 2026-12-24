//! Hỏi một việc (`/hoi`, bản D2): gieo một quẻ cho việc đang hỏi, bằng Mai Hoa (theo giờ hoặc theo
//! số), Lục Hào (sáu số của sáu lần gieo, có nút gieo bằng ba đồng xu) Đại Lục Nhâm (theo giờ hỏi)
//! hoặc Tiểu Lục Nhâm (bấm nhanh). Biểu mẫu gửi tới
//! `POST /phan/{mai-hoa,luc-hao,luc-nham,bam-nhanh}`; kết quả (xem [`crate::que`], [`crate::luc_nham`]) chèn vào cột bên phải.
//!
//! Việc hỏi và các số gieo không nằm trong URL; trình duyệt không lưu gì.

use serde_json::Value;

use crate::bieu_mau::{Kieu, MUI_GIO, MacDinh, Truong, bieu_mau, s};
use crate::giai_nghia;
use crate::html::Html;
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

/// Ô của Đại Lục Nhâm. Nơi hỏi quyết định múi giờ và giờ mặt trời mọc, lặn.
const TRUONG_LUC_NHAM: [Truong; 7] = [
    Truong::moi("question", "Việc muốn xem", Kieu::Chu).bat_buoc(),
    Truong::moi("cast_time", "Lúc hỏi", Kieu::ThoiGian)
        .goi_y("giờ của nơi hỏi")
        .bat_buoc()
        .mac_dinh(MacDinh::BayGio),
    Truong::moi(
        "noi",
        "Nơi hỏi",
        Kieu::Chon(&[
            ("hcm", "TP.HCM"),
            ("da-nang", "Đà Nẵng"),
            ("ha-noi", "Hà Nội"),
            ("tokyo", "Tokyo"),
        ]),
    ),
    Truong::moi(
        "nam_sinh",
        "Năm sinh người hỏi",
        Kieu::So("1900", "2100", "1"),
    )
    .goi_y("để xem thêm bước năm mệnh")
    .nang_cao(),
    Truong::moi(
        "gioi_tinh",
        "Giới tính người hỏi",
        Kieu::Chon(&[("", "Không chọn"), ("nam", "Nam"), ("nu", "Nữ")]),
    )
    .goi_y("để tính hành niên")
    .nang_cao(),
    Truong::moi(
        "buoi",
        "Quý nhân",
        Kieu::Chon(&[
            ("", "Theo mặt trời mọc, lặn"),
            ("ngay", "Luôn dùng quý nhân ngày"),
            ("dem", "Luôn dùng quý nhân đêm"),
        ]),
    )
    .nang_cao(),
    Truong::moi(
        "gio_ty",
        "Hỏi từ 23 giờ tới 0 giờ",
        Kieu::Chon(&[
            ("next_day", "Tính sang ngày hôm sau"),
            ("same_day", "Giữ ngày cũ"),
        ]),
    )
    .nang_cao(),
];

/// Ô của Tiểu Lục Nhâm.
const TRUONG_BAM_NHANH: [Truong; 2] = [
    Truong::moi("question", "Việc muốn xem", Kieu::Chu).mau("tìm chìa khóa, chờ người về"),
    Truong::moi("cast_time", "Lúc hỏi", Kieu::ThoiGian)
        .goi_y("giờ Việt Nam")
        .bat_buoc()
        .mac_dinh(MacDinh::BayGio),
];

/// Mười bốn quẻ có kết quả trong sách (mã của `du-lieu/tri-thuc/luc_hao/que_mau.yaml`).
pub const QUE_MAU: [(&str, &str); 14] = [
    ("cau_hon_phe_hap", "Hỏi cưới có thành không"),
    ("lui_hon_ly", "Đã từ hôn, có nối lại được không"),
    ("cau_tai_ich", "Cầu tài, được ngay trong ngày"),
    ("cau_tai_tieu_suc", "Cầu tài, ứng vào ngày khác"),
    ("doi_no_khon", "Hôm nay có người trả bạc không"),
    ("buon_ban_hang_du", "Đi xa buôn bán"),
    ("thi_hoi_hang", "Thi Hương"),
    ("cong_danh_dong_nhan", "Có ra làm quan được không"),
    ("thang_quan_lam", "Thăng chức, thăng ngay"),
    ("thang_quan_su_hoan", "Thăng chức, đi rồi lại về"),
    ("cha_o_xa_cau_hang", "Cha làm quan ở xa có yên không"),
    ("cho_van_thu_bi", "Ngày nào nhận được giấy tờ"),
    ("hoi_mua_mach", "Mưa lâu có hại lúa mạch không"),
    ("hoi_mua_ky_te", "Ngày nào mưa"),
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

/// Chọn một quẻ trong sách để học cách đọc.
fn quai_mau(h: &mut Html, bc: &BoiCanh<'_>) {
    let action = bc.lien_ket("phan/que-mau");
    h.the("details", &[("class", "bm-nc lh-chon")], |h| {
        h.the_chu("summary", &[], "Học đọc qua 14 quẻ trong sách");
        h.the(
            "form",
            &[
                ("class", "bm"),
                ("method", "post"),
                ("action", &action),
                ("data-phan", "que-mau"),
                ("data-dich", "#ket-qua"),
            ],
            |h| {
                h.the("label", &[("class", "bm-o")], |h| {
                    h.the_chu("span", &[("class", "bm-nhan")], "Quẻ trong sách");
                    h.the("select", &[("name", "mau")], |h| {
                        for (ma, ten) in QUE_MAU {
                            h.the_chu("option", &[("value", ma)], ten);
                        }
                    });
                });
                h.the("div", &[("class", "bm-nut")], |h| {
                    h.the_chu(
                        "button",
                        &[("type", "submit"), ("class", "nut")],
                        "Xem quẻ này",
                    );
                });
            },
        );
    });
}

/// Thẻ Lục Nhâm.
fn bang_luc_nham(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the("div", &[("class", "hq-cot"), ("data-bang", "luc-nham")], |h| { giai_nghia::the(h, &giai_nghia::LUC_NHAM); h.the(
                        "section",
                        &[("class", "wg hq-bang"), ("aria-label", "Lục Nhâm")],
                        |h| {
                            h.the_chu(
                                "p",
                                &[("class", "mu hq-dan")],
                                "Lập bàn Đại Lục Nhâm từ ngày giờ hỏi theo sách Lục Nhâm Đại Toàn, rồi chỉ cách đọc theo sáu bước.",
                            );
                            bieu_mau(h, bc, "luc-nham", "#ket-qua", &TRUONG_LUC_NHAM, None, |_| {});
                        },
                    ); });
}

/// Thẻ Bấm nhanh (Tiểu Lục Nhâm).
fn bang_bam_nhanh(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the("div", &[("class", "hq-cot"), ("data-bang", "bam-nhanh")], |h| { giai_nghia::the(h, &giai_nghia::BAM_NHANH); h.the(
        "section",
        &[
            ("class", "wg hq-bang"),
            ("aria-label", "Bấm nhanh"),
        ],
        |h| {
            h.the_chu(
                "p",
                &[("class", "mu hq-dan")],
                "Tiểu Lục Nhâm: đếm tháng, ngày, giờ trên sáu cung, hợp với việc nhỏ cần biết ngay. Theo sách Ngọc Hạp Ký.",
            );
            bieu_mau(h, bc, "bam-nhanh", "#ket-qua", &TRUONG_BAM_NHANH, None, |_| {});
        },
    ); });
}

/// Nội dung `<main>`. `tab` là `mai-hoa`, `luc-hao`, `luc-nham` hoặc `bam-nhanh` (thẻ đang mở); `ket_qua` là đoạn HTML của một
/// lần gửi biểu mẫu không có JavaScript.
pub fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, mon: &[Value], tab: &str, ket_qua: Option<&str>) {
    let tab = match tab {
        "luc-hao" | "luc-nham" | "bam-nhanh" => tab,
        _ => "mai-hoa",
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
                    for (ma, ten) in [("mai-hoa", "Mai Hoa"), ("luc-hao", "Lục Hào"), ("luc-nham", "Lục Nhâm"), ("bam-nhanh", "Bấm nhanh")] {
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
                    h.the("div", &[("class", "hq-cot"), ("data-bang", "mai-hoa")], |h| { giai_nghia::the(h, &giai_nghia::MAI_HOA); h.the(
                        "section",
                        &[("class", "wg hq-bang"), ("aria-label", "Mai Hoa")],
                        |h| {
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
                    ); });
                    h.the("div", &[("class", "hq-cot"), ("data-bang", "luc-hao")], |h| { giai_nghia::the(h, &giai_nghia::LUC_HAO); h.the(
                        "section",
                        &[("class", "wg hq-bang"), ("aria-label", "Lục Hào")],
                        |h| {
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
                            quai_mau(h, bc);
                        },
                    ); });
                    bang_luc_nham(h, bc);
                    bang_bam_nhanh(h, bc);
                });
                h.the(
                    "div",
                    &[("id", "ket-qua"), ("class", "ket-qua hq-kq")],
                    |h| {
                        if let Some(html) = ket_qua {
                            h.chen_html_khong_thoat(html);
                        } else {
                            crate::bieu_mau::kq_cho(
                                h,
                                "i-hoi",
                                &[
                                    "Nghĩ một việc cụ thể, mỗi lần hỏi một việc.",
                                    "Chọn cách hỏi ở hàng trên, điền ô bên trái rồi bấm Tính.",
                                    "Chạm chữ có gạch chấm trong kết quả để xem nghĩa.",
                                ],
                            );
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
        assert!(html.contains("action=\"/khk/phan/luc-nham\""));
        assert!(html.contains("data-gieo=\"lines\""));
        assert!(html.contains("<p>kq</p>"));
        assert!(html.contains("data-tab=\"luc-hao\" aria-pressed=\"true\""));
        assert!(html.contains("name=\"lines\""));
        assert!(html.contains("Thê Tài"));
        assert!(!html.contains(" style="));
    }
}
