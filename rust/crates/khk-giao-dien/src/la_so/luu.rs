//! Phần "Lưu vào sổ" ở đầu kết quả lá số. HTML giống nhau với mọi người xem; CSS chọn phần của khách hay
//! của người đã đăng nhập, `la-so.js` gửi `POST /api/so-cua-toi`.

use serde_json::{Map, Value};

use crate::html::Html;
use crate::khung::{BoiCanh, DangNhap};

/// Lá số này lưu vào sổ được không.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuuSo {
    /// Người này đủ tuổi.
    Duoc,
    /// Người dưới 16 tuổi: chỉ xem.
    ChuaDuTuoi,
}

/// `nhap` là các ô của biểu mẫu.
pub(super) fn phan(h: &mut Html, bc: &BoiCanh<'_>, luu_so: LuuSo, nhap: Map<String, Value>) {
    if bc.dang_nhap() == DangNhap::Tat {
        return;
    }
    if luu_so == LuuSo::ChuaDuTuoi {
        h.the_chu(
            "p",
            &[("class", "mu ls-luu qid-in")],
            "Lá số của người dưới 16 tuổi chỉ xem, không lưu vào sổ.",
        );
        return;
    }
    let nhap = Value::Object(nhap).to_string();
    h.the("div", &[("class", "ls-luu"), ("data-so", &nhap)], |h| {
        if bc.dang_nhap() == DangNhap::MoiNguoi {
            h.the_chu(
                "a",
                &[
                    ("class", "nut-phu qid-out"),
                    ("href", "/auth/login?next=%2Fla-so%3Fluu%3D1"),
                    ("rel", "nofollow"),
                ],
                "Đăng nhập để lưu",
            );
        }
        h.the_chu(
            "button",
            &[
                ("type", "button"),
                ("class", "nut-phu qid-in"),
                ("data-luu", ""),
                ("aria-expanded", "false"),
            ],
            "Lưu vào sổ",
        );
        h.the(
            "form",
            &[("class", "ls-luu-f qid-in"), ("hidden", "")],
            |h| {
                h.the("label", &[("class", "o")], |h| {
                    h.the_chu("span", &[], "Tên gợi nhớ");
                    h.the_rong(
                        "input",
                        &[
                            ("type", "text"),
                            ("name", "ten"),
                            ("maxlength", "40"),
                            ("required", ""),
                            ("autocomplete", "off"),
                            ("placeholder", "ví dụ Mẹ"),
                        ],
                    );
                });
                h.the_chu(
                    "button",
                    &[("type", "submit"), ("class", "nut-chinh")],
                    "Lưu",
                );
            },
        );
        h.the(
            "p",
            &[("class", "mu ls-luu-msg"), ("role", "status")],
            |_| {},
        );
    });
}
