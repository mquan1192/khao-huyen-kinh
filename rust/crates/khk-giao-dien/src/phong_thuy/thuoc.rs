//! Đoạn kết quả của `POST /phan/phong-thuy-thuoc`: số đo rơi vào cung nào trên Thước Lỗ Ban (như
//! `ptThuoc` của bản cũ). Sách không ghi thước thợ dài bao nhiêu cm, nên đo bằng cm thì người dùng tự
//! cho độ dài thước thợ; trang không chọn sẵn.

use serde_json::Value;

use super::chung::{b, ds, f, ghi_chu, goi_y, han, n, nhan, s, so1};
use super::vao::Thuoc;
use crate::html::Html;
use crate::phan::{LoaiLoi, loi};

fn khoang(x: &Value, vao: Thuoc) -> String {
    if !x.is_object() {
        return String::new();
    }
    if matches!(vao, Thuoc::Cm { .. }) && x.get("tu_cm").is_some() {
        format!(
            "{}: {}–{} cm",
            s(x, "cung"),
            so1(f(x, "tu_cm")),
            so1(f(x, "den_cm"))
        )
    } else {
        format!(
            "{}: {}–{} tấc",
            s(x, "cung"),
            so1(f(x, "tu")),
            so1(f(x, "den"))
        )
    }
}

/// Dựng đoạn; `kq` là kết quả của `thuoc_lo_ban` (khi đủ số đo).
pub fn doan(vao: Thuoc, kq: Option<Result<&Value, &str>>) -> String {
    let mut h = Html::new();
    h.the("div", &[("class", "pt-phan"), ("data-o", "tlb")], |h| {
        h.the_chu("h2", &[("class", "pt-ph")], "Thước cửa");
        match (vao, kq) {
            (Thuoc::ThieuSo, _) | (_, None) => goi_y(h, "Nhập số đo để xem rơi vào cung nào."),
            (Thuoc::ThieuTho, _) => goi_y(
                h,
                "Nhập độ dài một thước thợ (20–40 cm). Sách không ghi số này, nên trang không chọn hộ.",
            ),
            (_, Some(Err(e))) => {
                h.chen_html_khong_thoat(&loi(e, LoaiLoi::Thuong));
            }
            (vao, Some(Ok(r))) => ket_qua(h, r, vao),
        }
    });
    h.xong()
}

fn ket_qua(h: &mut Html, r: &Value, vao: Thuoc) {
    let c = &r["cung"];
    let tot = b(c, "tot");
    let lop = if tot {
        "pt-tlb-kq tot"
    } else {
        "pt-tlb-kq xau"
    };
    h.the("div", &[("class", lop)], |h| {
        nhan(h, "Rơi vào cung");
        h.the("b", &[], |h| {
            han(h, s(c, "han"));
            h.chu(&format!(" {}", s(c, "vi")));
        });
        let (lop, chu) = if tot {
            ("pt-star tot", "cung tốt")
        } else {
            ("pt-star xau", "cung xấu")
        };
        h.the_chu("span", &[("class", lop)], chu);
        h.the_chu("p", &[], s(c, "nghia"));
    });
    let ms = &r["mat_sau"];
    let ab = &r["ap_bach"];
    let k = &r["khoang"];
    h.the("ul", &[("class", "pt-fix")], |h| {
        h.the("li", &[], |h| {
            h.chu(&format!("Mặt sau: {} ", s(ms, "vi")));
            han(h, s(ms, "han"));
        });
        let tac = n(ab, "tac_thu") % 10;
        let tac = if tac == 0 { 10 } else { tac };
        h.the_chu(
            "li",
            &[],
            &format!(
                "Áp bạch: rơi vào tấc thứ {tac} của thước thợ, sao {}{}",
                s(ab, "sao"),
                if b(ab, "bach") {
                    " (tốt)"
                } else {
                    " (không phải sao Bạch)"
                }
            ),
        );
        h.the_chu(
            "li",
            &[],
            &format!("Cung này: {}", khoang(&k["hien_tai"], vao)),
        );
        if k["tot_duoi"].is_object() {
            h.the_chu(
                "li",
                &[],
                &format!(
                    "Cung tốt gần nhất phía dưới: {}",
                    khoang(&k["tot_duoi"], vao)
                ),
            );
        }
        if k["tot_tren"].is_object() {
            h.the_chu(
                "li",
                &[],
                &format!(
                    "Cung tốt gần nhất phía trên: {}",
                    khoang(&k["tot_tren"], vao)
                ),
            );
        }
    });
    let tn = &r["thuoc_nay"];
    if tn.is_object() {
        h.the("details", &[("class", "pt-more pt-tuc")], |h| {
            h.the("summary", &[], |h| {
                h.chu("Trên các thước đang bán ");
                h.the_chu("span", &[("class", "pt-tag tuc")], s(tn, "nhan"));
            });
            h.the("ul", &[("class", "pt-fix")], |h| {
                for m in ds(tn, "muc") {
                    h.the_chu(
                        "li",
                        &[],
                        &format!(
                            "Thước {} cm, {}: {}",
                            so1(f(m, "cm")),
                            s(m, "dung").to_lowercase(),
                            s(m, "cung")
                        ),
                    );
                }
            });
        });
    }
    ghi_chu(h, ds(r, "ghi_chu"));
}
