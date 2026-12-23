//! Phiếu xem nhà: mười hai mục tự kiểm, chấm Ổn / Cần hỏi / Không ổn cho tối đa ba căn. Kết quả chỉ nằm
//! trong `localStorage` của máy người dùng (`khoa-hoc.js`), không gửi đi.

use serde_json::Value;

use super::{nguon, o_chon};
use crate::bieu_mau::{mang, s};
use crate::html::Html;

/// Lời sách đi với một mục của phiếu.
#[derive(Debug, Clone, Copy)]
pub struct SachPhieu<'a> {
    /// Mã mục trong `phieu_nha.yaml`.
    pub ma: &'a str,
    /// Lời dịch của câu sách (`du-lieu/tri-thuc/phong_thuy/`).
    pub dich: &'a str,
}

/// Lời ngắn cho quan hệ giữa câu sách và lý do ngày nay: mã, chữ.
const HOP: [(&str, &str); 3] = [
    ("cung", "Sách và khoa học cùng hướng"),
    ("mot_phan", "Trùng một phần"),
    ("trai", "Sách nói ngược lại"),
];

fn muc(h: &mut Html, d: &Value, m: &Value, sach: &[SachPhieu<'_>]) {
    let ma = s(m, "id");
    h.the("li", &[("data-ma", ma)], |h| {
        h.the("div", &[("class", "kh-m-d")], |h| {
            h.the_chu("h3", &[], s(m, "ten"));
            h.the_chu("p", &[], s(m, "cach"));
        });
        o_chon(
            h,
            &format!("px-{ma}"),
            s(m, "ten"),
            usize::MAX,
            &[("0", "Ổn"), ("1", "Cần hỏi"), ("2", "Không ổn")],
        );
        h.the("details", &[], |h| {
            h.the_chu("summary", &[], "Vì sao");
            h.the("p", &[], |h| {
                h.the_chu("span", &[], s(m, "vi_sao"));
                if m.get("nguon").is_some() {
                    h.chu(" ");
                    nguon(h, d, s(m, "nguon"));
                }
            });
            if let Some(x) = sach.iter().find(|x| x.ma == ma) {
                h.the("p", &[("class", "kh-sach")], |h| {
                    h.the_chu("b", &[], "Sách nói");
                    h.chu(" ");
                    h.the_chu("span", &[], x.dich);
                });
                if let Some((lop, chu)) = HOP.iter().find(|(k, _)| *k == s(m, "hop")) {
                    h.the_chu("p", &[("class", "kh-hop"), ("data-hop", lop)], chu);
                }
            }
        });
    });
}

pub(super) fn dung(h: &mut Html, d: &Value, sach: &[SachPhieu<'_>]) {
    h.the("div", &[("class", "kh-px")], |h| {
        h.the("div", &[("class", "wg kh-px-tren can-js")], |h| {
            o_chon(
                h,
                "can",
                "Căn đang xem",
                0,
                &[("0", "Căn 1"), ("1", "Căn 2"), ("2", "Căn 3")],
            );
            h.the("label", &[("class", "kh-ten")], |h| {
                h.the_chu("span", &[], "Tên hoặc địa chỉ");
                h.the_rong(
                    "input",
                    &[
                        ("type", "text"),
                        ("id", "px-ten"),
                        ("maxlength", "60"),
                        ("autocomplete", "off"),
                    ],
                );
            });
            h.the(
                "div",
                &[
                    ("class", "kh-so-sanh"),
                    ("id", "px-so-sanh"),
                    ("translate", "no"),
                ],
                |_| {},
            );
            h.the("div", &[("class", "kh-nut")], |h| {
                for (ma, ten) in [
                    ("chep", "Chép kết quả"),
                    ("in", "In phiếu"),
                    ("xoa", "Xóa căn này"),
                ] {
                    h.the_chu(
                        "button",
                        &[("type", "button"), ("class", "nut phu"), ("data-px", ma)],
                        ten,
                    );
                }
            });
            h.the_chu(
                "p",
                &[("class", "mu kh-nho"), ("role", "status"), ("id", "px-tb")],
                "Phiếu chỉ lưu trên máy này.",
            );
        });
        h.the("ul", &[("class", "wg kh-ds"), ("id", "px-ds")], |h| {
            for m in mang(&d["phieu_nha"], "muc") {
                muc(h, d, m, sach);
            }
        });
    });
}
