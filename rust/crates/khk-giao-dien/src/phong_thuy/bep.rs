//! Tấm "Cửa, phòng, bếp" của bước ba và đoạn `POST /phan/phong-thuy-bep`: ba chỗ theo Dương Trạch Tam Yếu,
//! bếp, giường, bàn thờ theo mệnh và các thế nhà nên tránh theo Bát Trạch Minh Kính.

use serde_json::Value;

use super::chung::{
    CUNG, b, cung_vi, ds, goi_y, goi_y_quet, han, nhan, phuong, s, sao_tu_dien, thuat,
};
use crate::html::{Html, ThuocTinh};
use crate::phan::loi;

/// Các ô đã chọn, giá trị là tên quẻ hoặc rỗng.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VaoBep<'a> {
    /// Cửa chính.
    pub cua: &'a str,
    /// Phòng chính.
    pub chu: &'a str,
    /// Bếp.
    pub bep: &'a str,
    /// Mệnh người chủ.
    pub menh: &'a str,
}

impl<'a> VaoBep<'a> {
    /// Đọc biểu mẫu `#pt-bep`.
    pub fn doc(f: &'a [(String, String)]) -> Self {
        let o = |k: &str| {
            f.iter()
                .find(|(t, _)| t == k)
                .map_or("", |(_, v)| v.as_str())
        };
        Self {
            cua: o("b_cua"),
            chu: o("b_chu"),
            bep: o("b_bep"),
            menh: o("b_menh"),
        }
    }
}

fn ten_phuong(g: &str) -> String {
    format!("{} ({})", phuong(g), cung_vi(g))
}

fn o_chon(h: &mut Html, ten: &str, nhan: &str, dau: &str) {
    h.the("label", &[("class", "pt-o")], |h| {
        h.the_chu("span", &[], nhan);
        h.the(
            "select",
            &[("name", ten), ("form", "pt-bep"), ("aria-label", nhan)],
            |h| {
                h.the_chu("option", &[("value", "")], dau);
                for g in CUNG {
                    let chu = if ten == "b_menh" {
                        cung_vi(g).to_owned()
                    } else {
                        ten_phuong(g)
                    };
                    h.the_chu("option", &[("value", g)], &chu);
                }
            },
        );
    });
}

/// Nội dung tấm trong biểu mẫu chính; các ô thuộc biểu mẫu `#pt-bep` đặt bên ngoài.
pub(super) fn tam(h: &mut Html, the_nha: &Value) {
    h.the("div", &[("class", "pt-bep")], |h| {
        goi_y_quet(h, "Chọn phương của cửa chính, phòng chính (phòng người chủ ở) và bếp, đứng giữa nhà mà nhìn ra. Theo Dương Trạch Tam Yếu.");
        h.the("div", &[("class", "pt-cho")], |h| {
            o_chon(h, "b_cua", "Cửa chính", "Chọn phương");
            o_chon(h, "b_chu", "Phòng chính", "Chọn phương");
            o_chon(h, "b_bep", "Bếp", "Chưa biết");
            o_chon(h, "b_menh", "Cung mệnh người chủ", "Chưa biết");
        });
        h.the("p", &[], |h| {
            h.the_chu(
                "button",
                &[
                    ("type", "submit"),
                    ("form", "pt-bep"),
                    ("id", "pt-bep-nut"),
                    ("class", "pt-nut-chinh"),
                ],
                "Xem ba chỗ",
            );
        });
        h.the(
            "div",
            &[
                ("id", "pt-bep-kq"),
                ("class", "pt-slot"),
                ("aria-live", "polite"),
            ],
            |h| goi_y(h, "Chọn cửa chính và phòng chính để xem."),
        );
        h.the("details", &[("class", "pt-more")], |h| {
            let muc = the_nha.as_array().map_or(&[][..], Vec::as_slice);
            h.the_chu(
                "summary",
                &[],
                &format!("{} thế nhà sách dặn nên tránh", muc.len()),
            );
            h.the("ul", &[("class", "pt-fix")], |h| {
                for m in muc {
                    h.the("li", &[], |h| {
                        h.the_chu("p", &[], s(m, "viec"));
                        han(h, s(m, "han"));
                        if !s(m, "ghi").is_empty() {
                            h.the_chu("small", &[], s(m, "ghi"));
                        }
                    });
                }
            });
            goi_y(h, "Theo Bát Trạch Minh Kính, một sách. Sách không đo đạc cụ thể nên chỉ xem cho biết.");
        });
    });
}

fn sao(h: &mut Html, cho: &str, x: &Value) {
    h.the("li", &[], |h| {
        h.the("p", &[], |h| {
            h.chu(cho);
            h.chu(" gặp sao ");
            thuat(h, sao_tu_dien(s(x, "vi")), s(x, "vi"));
        });
        let (lop, chu) = if b(x, "tot") {
            ("pt-star tot", "sao tốt")
        } else {
            ("pt-star xau", "sao xấu")
        };
        h.the_chu("span", &[("class", lop)], chu);
    });
}

fn ds_phuong(x: &Value, k: &str) -> String {
    ds(x, k)
        .iter()
        .filter_map(Value::as_str)
        .map(phuong)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Việc bố trí theo mệnh: tên gọi, khóa `viec` trong dữ liệu, phương nên chọn, khóa phương.
const THEO_MENH: [(&str, &str, &str, &str); 5] = [
    ("Miệng bếp quay về", "mieng_bep", "phuong_tot", "tot"),
    ("Gian bếp đặt ở", "bep", "phuong_xau", "xau"),
    ("Giường kê ở", "giuong", "phuong_tot", "tot"),
    ("Bàn thờ đặt ở", "ban_tho", "phuong_tot", "tot"),
    ("Nhà vệ sinh đặt ở", "ve_sinh", "phuong_xau", "xau"),
];

fn theo_menh(h: &mut Html, r: &Value) {
    let m = &r["menh"];
    h.the_chu(
        "h4",
        &[("class", "pt-bep-h")],
        &format!("Người chủ mệnh {}", cung_vi(s(m, "que"))),
    );
    h.the("ul", &[("class", "pt-fix")], |h| {
        for (ten, viec, theo, khoa) in THEO_MENH {
            let Some(cau) = ds(r, "bo_tri")
                .iter()
                .find(|x| s(x, "viec") == viec && s(x, "theo") == theo)
            else {
                continue;
            };
            h.the("li", &[], |h| {
                h.the("p", &[], |h| {
                    h.chu(ten);
                    h.chu(" ");
                    h.the_chu("b", &[], &ds_phuong(m, khoa));
                });
                han(h, s(cau, "han"));
            });
        }
    });
    goi_y(
        h,
        "Theo Bát Trạch Minh Kính. Về chỗ đặt gian bếp hai sách khác nhau: Dương Trạch Tam Yếu đặt ở phương tốt tính từ cửa, sách này đặt ở phương xấu của người chủ rồi quay miệng bếp về phương tốt.",
    );
}

/// Dựng đoạn; `kq` là kết quả của phép tính khi đã chọn đủ cửa và phòng chính.
pub fn doan(kq: Option<Result<&Value, &str>>) -> String {
    let mut h = Html::new();
    h.the("div", &[("class", "pt-phan"), ("data-o", "bep")], |h| {
        h.the_chu("h2", &[("class", "pt-ph")], "Cửa, phòng, bếp");
        match kq {
            None => goi_y(h, "Chọn cửa chính và phòng chính để xem."),
            Some(Err(e)) => {
                h.chen_html_khong_thoat(&loi(e));
            }
            Some(Ok(r)) => ket_qua(h, r),
        }
    });
    h.xong()
}

fn ket_qua(h: &mut Html, r: &Value) {
    let (lop, ket) = match (s(r, "sach_noi"), b(&r["sao_chu"], "tot")) {
        ("khen", _) => ("pt-tlb-kq cb-kq tot", "Sách khen cách này"),
        ("lan", _) => ("pt-tlb-kq cb-kq lan", "Sách khen chê lẫn nhau"),
        ("che", _) => ("pt-tlb-kq cb-kq xau", "Sách chê cách này"),
        (_, true) => ("pt-tlb-kq cb-kq tot", "Cửa và phòng chính hợp nhau"),
        (_, false) => ("pt-tlb-kq cb-kq xau", "Cửa và phòng chính không hợp"),
    };
    h.the("div", &[("class", lop)], |h| {
        let mut cho = format!(
            "Cửa {}, phòng chính {}",
            phuong(s(r, "cua")),
            phuong(s(r, "chu"))
        );
        if !s(r, "bep").is_empty() {
            cho.push_str(", bếp ");
            cho.push_str(phuong(s(r, "bep")));
        }
        nhan(h, &cho);
        h.the_chu("b", &[], ket);
        h.the_chu("p", &[], s(&r["cau"], "dich"));
        han(h, s(&r["cau"], "han"));
    });
    h.the("ul", &[("class", "pt-fix")], |h| {
        sao(h, "Phòng chính", &r["sao_chu"]);
        if r["sao_bep"].is_object() {
            sao(h, "Bếp", &r["sao_bep"]);
        }
        let tt: &[ThuocTinh<'_>] = &[];
        h.the("li", tt, |h| {
            h.the_chu(
                "p",
                &[],
                if b(r, "cung_nhom") {
                    "Các chỗ cùng một nhóm Đông tứ hoặc Tây tứ, đúng ý sách."
                } else {
                    "Các chỗ nằm lẫn hai nhóm Đông tứ và Tây tứ; sách muốn chúng cùng một nhóm."
                },
            );
        });
    });
    if r["menh"].is_object() {
        theo_menh(h, r);
    }
    goi_y(
        h,
        "Câu Hán là lời sách về cửa và phòng chính, dịch nhẹ lời. Mức khen chê về bếp do người đọc sách xếp lại, không phải lời báo trước.",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn doan_thoat_chu_va_du_phan() {
        let r = json!({
            "cua": "乾", "chu": "坤", "bep": "艮", "sach_noi": "lan", "cung_nhom": true,
            "sao_chu": {"vi": "Diên Niên", "tot": true}, "sao_bep": {"vi": "Ngũ Quỷ", "tot": false},
            "cau": {"han": "天門", "dich": "Lời <b>"},
            "menh": {"que": "坎", "tot": ["坎", "震"], "xau": ["乾"]},
            "bo_tri": [{"viec": "giuong", "theo": "phuong_tot", "han": "牀"}],
        });
        let k = doan(Some(Ok(&r)));
        assert!(k.contains("Lời &lt;b&gt;") && k.contains("Sách khen chê lẫn nhau"));
        assert!(k.contains("Cửa Tây Bắc, phòng chính Tây Nam, bếp Đông Bắc"));
        assert!(k.contains("Giường kê ở <b>Bắc, Đông</b>"));
        assert!(!k.contains("Bàn thờ") && !k.contains(" style="));
        assert!(doan(Some(Err("<i>"))).contains("&lt;i&gt;"));
        assert!(doan(None).contains("Chọn cửa chính"));
    }
}
