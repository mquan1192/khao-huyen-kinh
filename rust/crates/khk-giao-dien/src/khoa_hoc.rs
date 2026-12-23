//! Khoa học (`/khoa-hoc`): số đo và nghiên cứu đặt cạnh lời sách, không cộng thành một điểm chung.
//!
//! Bốn phần, mỗi phần một mô-đun con: nắng gió theo hướng nhà (biểu đồ SVG vẽ ở máy chủ, đổi thành phố và
//! hướng bằng CSS theo ô chọn), phiếu xem nhà (chấm ở trình duyệt, không gửi đi), nghiên cứu nói gì, thử
//! mù lá số (đoạn `phan/thu-mu`, `phan/thu-mu-cham`). Dữ liệu: `du-lieu/tri-thuc/khoa_hoc/`. Không có
//! JavaScript thì bốn phần hiện liền nhau.

mod nang_gio;
mod nghien_cuu;
mod phieu;
mod thu_mu;

use serde_json::Value;

pub use nang_gio::tam_phong_thuy;
pub use phieu::SachPhieu;
pub use thu_mu::{Cau, KetQuaCau, de, doan_mo_khop, ket_qua};

use crate::giai_nghia;
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man};

/// Bốn phần: mã (`data-tab`, neo của trang) và tên.
const TAB: [(&str, &str); 4] = [
    ("nang-gio", "Nắng gió"),
    ("xem-nha", "Xem nhà"),
    ("nghien-cuu", "Nghiên cứu"),
    ("thu-mu", "Thử mù"),
];

/// Dữ liệu dựng trang.
#[derive(Debug, Clone, Copy)]
pub struct DauVao<'a> {
    /// `khk_tri_thuc::khoa_hoc()`.
    pub du_lieu: &'a Value,
    /// Lời sách của các mục trong phiếu xem nhà, theo mã mục.
    pub sach: &'a [SachPhieu<'a>],
}

/// Số thực của một khóa (0 khi không có).
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_default()
}

/// Số viết kiểu Việt Nam, tối đa một chữ số lẻ: `33,2`, `47`.
fn so_vi(x: f64) -> String {
    let s = format!("{x:.1}");
    s.strip_suffix(".0").unwrap_or(&s).replace('.', ",")
}

/// Tọa độ SVG, một chữ số lẻ.
fn td(x: f64) -> String {
    format!("{x:.1}")
}

/// Số thứ tự hoặc số đếm nhỏ thành số thực để đặt hình.
fn thu(i: usize) -> f64 {
    u32::try_from(i).map_or(0.0, f64::from)
}

/// Liên kết tới nguồn nghiên cứu; tên tác giả và tạp chí giữ nguyên ở mọi ngôn ngữ.
fn nguon(h: &mut Html, du_lieu: &Value, ma: &str) {
    let ds = crate::bieu_mau::mang(&du_lieu["nghien_cuu"], "nguon");
    if let Some(n) = ds.iter().find(|n| n["id"] == ma) {
        lien_ket(h, n);
    }
}

fn lien_ket(h: &mut Html, n: &Value) {
    use crate::bieu_mau::s;
    h.the_chu(
        "a",
        &[
            ("class", "kh-ng"),
            ("href", s(n, "link")),
            ("target", "_blank"),
            ("rel", "noopener noreferrer"),
            ("translate", "no"),
        ],
        s(n, "ten"),
    );
}

/// Dựng cả trang; `mo` là mã phần mở sẵn, `kq` là đoạn kết quả khi biểu mẫu gửi không có JavaScript.
pub fn trang(bc: &BoiCanh<'_>, vao: &DauVao<'_>, mo: &str, kq: Option<&str>) -> String {
    khung::trang(bc, Man::KhoaHoc, |h| {
        h.the(
            "section",
            &[
                ("class", "scr kh"),
                ("aria-labelledby", "h-man"),
                ("data-man", "khoa-hoc"),
            ],
            |h| {
                h.the("div", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-man")], "Khoa học bên cạnh lời sách");
                    h.the_chu(
                        "p",
                        &[("class", "mu")],
                        "Sách nói gì, đo được gì, nghiên cứu ghi nhận gì. Ba phần để riêng, không cộng thành một điểm.",
                    );
                });
                h.the(
                    "div",
                    &[
                        ("class", "sub can-js"),
                        ("role", "group"),
                        ("aria-label", "Chọn phần"),
                        ("data-tabs", "kh"),
                    ],
                    |h| {
                        for (ma, ten) in TAB {
                            let bat = if ma == mo { "true" } else { "false" };
                            h.the_chu(
                                "button",
                                &[("type", "button"), ("data-tab", ma), ("aria-pressed", bat)],
                                ten,
                            );
                        }
                    },
                );
                phan(h, 0, &giai_nghia::NANG_GIO, |h| nang_gio::dung(h, vao.du_lieu));
                phan(h, 1, &giai_nghia::PHIEU_NHA, |h| phieu::dung(h, vao.du_lieu, vao.sach));
                phan(h, 2, &giai_nghia::NGHIEN_CUU, |h| nghien_cuu::dung(h, bc, vao.du_lieu));
                phan(h, 3, &giai_nghia::THU_MU, |h| thu_mu::dung(h, bc, kq));
            },
        );
    })
}

fn phan(h: &mut Html, i: usize, g: &giai_nghia::GiaiNghia, noi_dung: impl FnOnce(&mut Html)) {
    let (ma, ten) = TAB[i];
    h.the(
        "section",
        &[("class", "kh-phan"), ("data-bang", ma), ("aria-label", ten)],
        |h| {
            giai_nghia::the(h, g);
            noi_dung(h);
        },
    );
}

/// Các ô chọn một trong nhiều (`radio`), mỗi lựa chọn một nút; ô thứ `chon` được chọn sẵn.
fn o_chon(h: &mut Html, ten: &str, nhan: &str, chon: usize, o: &[(&str, &str)]) {
    h.the(
        "div",
        &[
            ("class", "kh-chon"),
            ("role", "radiogroup"),
            ("aria-label", nhan),
        ],
        |h| {
            for (i, (gt, chu)) in o.iter().enumerate() {
                h.the("label", &[], |h| {
                    let mut tt = vec![("type", "radio"), ("name", ten), ("value", *gt)];
                    if i == chon {
                        tt.push(("checked", ""));
                    }
                    h.the_rong("input", &tt);
                    h.the_chu("span", &[], chu);
                });
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::so_vi;

    #[test]
    fn so_kieu_viet() {
        assert_eq!(so_vi(33.2), "33,2");
        assert_eq!(so_vi(47.0), "47");
        assert_eq!(so_vi(0.04), "0");
    }
}
