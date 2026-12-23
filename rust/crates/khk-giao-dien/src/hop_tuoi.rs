//! Hợp tuổi (`/hop-tuoi`): so tuổi hai người cho việc cưới hoặc làm ăn. Biểu mẫu gửi tới
//! `POST /phan/hop-tuoi`; ngày sinh chỉ nằm trong thân yêu cầu, trình duyệt nhớ ở máy (`hop-tuoi.js`).
//!
//! Mỗi cách xem một thẻ, ghi kết quả, lý do và câu sách. Không có điểm tổng.

use serde_json::Value;

use crate::bieu_mau::kq_cho;
use crate::dung_chung::{mang, s};
use crate::giai_nghia;
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, Man, bieu_tuong, chu_han, thuat_ngu};

/// Nhóm nút chọn một (radio), không cần JavaScript.
fn chon(h: &mut Html, nhan: &str, ten: &str, muc: &[(&str, &str)], dang: &str) {
    h.the("fieldset", &[("class", "hn-chon")], |h| {
        h.the_chu("legend", &[("class", "vh")], nhan);
        for (gt, chu) in muc {
            h.the("label", &[], |h| {
                let mut tt: Vec<ThuocTinh<'_>> =
                    vec![("type", "radio"), ("name", ten), ("value", gt)];
                if *gt == dang {
                    tt.push(("checked", "checked"));
                }
                h.the_rong("input", &tt);
                h.the_chu("span", &[], chu);
            });
        }
    });
}

fn o_nguoi(h: &mut Html, i: &str, nhan: &str, gioi: &str) {
    h.the(
        "fieldset",
        &[("class", "hn-nguoi"), ("data-nguoi", i)],
        |h| {
            h.the_chu("legend", &[], nhan);
            let ten = format!("ten{i}");
            h.the_rong(
                "input",
                &[
                    ("type", "text"),
                    ("name", &ten),
                    ("maxlength", "40"),
                    ("placeholder", "Tên (tùy ý)"),
                    ("aria-label", "Tên, không bắt buộc"),
                ],
            );
            let lich = format!("lich{i}");
            chon(
                h,
                "Ngày sinh theo lịch nào",
                &lich,
                &[("duong", "Dương lịch"), ("am", "Âm lịch")],
                "duong",
            );
            h.the("div", &[("class", "hn-ngay")], |h| {
                for (ma, goi, nhan, dai) in [
                    ("d", "Ngày", "Ngày sinh", "2"),
                    ("m", "Tháng", "Tháng sinh", "2"),
                    ("y", "Năm", "Năm sinh, 4 số", "4"),
                ] {
                    let ten = format!("{ma}{i}");
                    h.the_rong(
                        "input",
                        &[
                            ("type", "text"),
                            ("inputmode", "numeric"),
                            ("pattern", "[0-9]*"),
                            ("name", &ten),
                            ("maxlength", dai),
                            ("placeholder", goi),
                            ("aria-label", nhan),
                            ("required", "required"),
                        ],
                    );
                }
            });
            h.the("label", &[("class", "hn-nhuan")], |h| {
                let ten = format!("nhuan{i}");
                h.the_rong(
                    "input",
                    &[("type", "checkbox"), ("name", &ten), ("value", "1")],
                );
                h.the_chu("span", &[], "Tháng nhuận");
            });
            let g = format!("g{i}");
            chon(h, "Giới tính", &g, &[("nam", "Nam"), ("nữ", "Nữ")], gioi);
        },
    );
}

/// Trang đầy đủ; `ket_qua` là đoạn của một lần gửi không có JavaScript.
pub fn trang(bc: &BoiCanh<'_>, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::HopTuoi, |h| {
        h.the(
            "section",
            &[
                ("class", "scr hn ht"),
                ("aria-labelledby", "h-man"),
                ("data-man", "hop-tuoi"),
            ],
            |h| {
                h.the("div", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-man")], "Hợp tuổi");
                    h.the_chu(
                        "p",
                        &[("class", "mu")],
                        "So tuổi hai người, mỗi kết quả ghi rõ sách nào nói.",
                    );
                });
                giai_nghia::the(h, &giai_nghia::HOP_TUOI);
                h.the("div", &[("class", "hn-wrap")], |h| {
                    let action = bc.lien_ket("phan/hop-tuoi");
                    h.the(
                        "form",
                        &[
                            ("class", "wg hn-form"),
                            ("method", "post"),
                            ("action", &action),
                            ("data-phan", "hop-tuoi"),
                            ("data-dich", "#ket-qua"),
                            ("autocomplete", "off"),
                        ],
                        |h| {
                            chon(
                                h,
                                "Xem cho việc gì",
                                "muc",
                                &[("cuoi", "Cưới hỏi"), ("lam-an", "Làm ăn")],
                                "cuoi",
                            );
                            o_nguoi(h, "1", "Người thứ nhất", "nam");
                            o_nguoi(h, "2", "Người thứ hai", "nữ");
                            h.the_chu(
                                "button",
                                &[("type", "submit"), ("class", "nut")],
                                "Xem hợp tuổi",
                            );
                            h.the_chu(
                                "small",
                                &[("class", "mu")],
                                "Ngày sinh không nằm trong địa chỉ trang và máy chủ không lưu.",
                            );
                        },
                    );
                    h.the("div", &[("id", "ket-qua"), ("class", "hn-kq")], |h| {
                        match ket_qua {
                            // Đoạn do `ket_qua` hoặc `phan::loi` dựng, đã thoát.
                            Some(k) => {
                                h.chen_html_khong_thoat(k);
                            }
                            None => kq_cho(
                                h,
                                Man::HopTuoi.bieu_tuong(),
                                &[
                                    "Nhập ngày sinh dương lịch hoặc âm lịch của hai người.",
                                    "Kết quả ghi từng cách xem: hợp, trung bình hay kỵ.",
                                    "Mỗi cách kèm câu sách và tên sách, không cộng thành điểm.",
                                ],
                            ),
                        }
                    });
                });
            },
        );
    })
}

/// Nhãn của một kết luận.
fn nhan(muc: &str) -> &'static str {
    match muc {
        "hop" => "Hợp",
        "binh" => "Trung bình",
        "ky" => "Kỵ",
        _ => "Tham khảo",
    }
}

fn the_nguoi(h: &mut Html, n: &Value) {
    h.the("div", &[("class", "ht-ng")], |h| {
        let ten = s(n, "ten");
        // Tên người xem gõ thì giữ nguyên ở bản tiếng Anh, tiếng Nhật.
        let tt: &[ThuocTinh<'_>] = if ten.starts_with("Người thứ ") {
            &[]
        } else {
            &[("translate", "no")]
        };
        h.the_chu("h2", tt, ten);
        h.the("p", &[("class", "ht-tuoi")], |h| {
            h.the_chu("b", &[], s(n, "can_chi_vi"));
            h.chu(" ");
            chu_han(h, s(n, "can_chi"), "han nho");
        });
        h.the_chu(
            "p",
            &[("class", "mu")],
            &format!("{}, âm lịch {}", s(n, "duong"), s(n, "am")),
        );
        h.the("dl", &[], |h| {
            h.the("dt", &[], |h| thuat_ngu(h, "Cung mệnh", "Cung mệnh"));
            h.the_chu(
                "dd",
                &[],
                &format!("{}, {}", s(&n["cung"], "vi"), s(&n["cung"], "nhom_vi")),
            );
            h.the_chu("dt", &[], "Sao bản mệnh");
            h.the("dd", &[], |h| {
                h.chu(s(&n["tu"], "vi"));
                h.chu(" ");
                chu_han(h, s(&n["tu"], "han"), "han nho");
            });
            h.the("dt", &[], |h| thuat_ngu(h, "Nạp âm", "Nạp âm"));
            h.the_chu("dd", &[], s(&n["nap_am"], "vi"));
        });
    });
}

fn cau_sach(h: &mut Html, c: &Value) {
    h.the("blockquote", &[], |h| {
        chu_han(h, s(c, "han"), "han ht-cau");
        h.the_chu("p", &[], s(c, "vi"));
        h.the_chu("cite", &[], s(c, "nguon"));
    });
}

fn the_dong(h: &mut Html, d: &Value) {
    let muc = s(d, "muc");
    h.the(
        "article",
        &[("class", "wg ht-dong"), ("data-muc", muc)],
        |h| {
            h.the("header", &[], |h| {
                h.the_chu("h3", &[], s(d, "ten"));
                h.the_chu("span", &[("class", "ht-nhan")], nhan(muc));
            });
            h.the("p", &[("class", "ht-ket")], |h| {
                h.the_chu("b", &[], s(d, "ket"));
                if !s(d, "han").is_empty() {
                    h.chu(" ");
                    chu_han(h, s(d, "han"), "han nho");
                }
            });
            for g in mang(d, "giai").iter().filter_map(Value::as_str) {
                h.the_chu("p", &[], g);
            }
            h.the("details", &[("class", "ht-sach")], |h| {
                h.the_chu("summary", &[], "Sách nói gì");
                for c in mang(d, "sach") {
                    cau_sach(h, c);
                }
                if !s(d, "phu").is_empty() {
                    h.the_chu("p", &[("class", "mu")], s(d, "phu"));
                }
            });
        },
    );
}

/// "1 cách xem cho là hợp, 2 cách cho là kỵ."
fn tom_tat(dong: &[Value]) -> String {
    let dem = |m: &str| dong.iter().filter(|d| s(d, "muc") == m).count();
    let phan: Vec<String> = [("hop", "hợp"), ("binh", "trung bình"), ("ky", "kỵ")]
        .into_iter()
        .map(|(m, t)| (dem(m), t))
        .filter(|(n, _)| *n > 0)
        .map(|(n, t)| format!("{n} {t}"))
        .collect();
    let tong = dem("hop") + dem("binh") + dem("ky");
    format!("{tong} cách xem: {}.", phan.join(", "))
}

/// Đoạn kết quả của `POST /phan/hop-tuoi`; `r` là kết quả của phép tính.
pub fn ket_qua(bc: &BoiCanh<'_>, r: &Value) -> String {
    let mut h = Html::new();
    let cuoi = s(r, "muc_dich") == "cuoi";
    h.the("section", &[("class", "wg ht-hai")], |h| {
        for n in mang(r, "nguoi") {
            the_nguoi(h, n);
        }
        h.the("p", &[("class", "ht-tom")], |h| {
            h.the_chu("b", &[], &tom_tat(mang(r, "dong")));
            h.chu(" Không sách nào cộng các cách này thành một điểm, nên đọc riêng từng cách.");
        });
    });
    for d in mang(r, "dong") {
        the_dong(&mut h, d);
    }
    if r["phan_bien"].is_object() {
        h.the("article", &[("class", "wg ht-dong")], |h| {
            h.the_chu("h3", &[], "Có sách không tin hợp hôn");
            h.the_chu(
                "p",
                &[],
                "Hiệp Kỷ Biện Phương Thư, sách chọn ngày triều Thanh ban hành, bác phép hợp hôn và cho bỏ khỏi \
                 sách. Kết quả ở trên là để biết lệ xưa, không phải lý do để bỏ một cuộc hôn nhân.",
            );
            h.the("details", &[("class", "ht-sach")], |h| {
                h.the_chu("summary", &[], "Sách nói gì");
                cau_sach(h, &r["phan_bien"]);
            });
        });
    }
    if !mang(r, "ghi_chu").is_empty() {
        h.the("ul", &[("class", "ht-ghi mu")], |h| {
            for g in mang(r, "ghi_chu").iter().filter_map(Value::as_str) {
                h.the_chu("li", &[], g);
            }
        });
    }
    h.the(
        "nav",
        &[("class", "hn-tiep"), ("aria-label", "Xem tiếp")],
        |h| {
            let href = bc.lien_ket("chon-ngay");
            h.the("a", &[("class", "nut phu"), ("href", &href)], |h| {
                bieu_tuong(h, Man::ChonNgay.bieu_tuong());
                h.chu(if cuoi {
                    "Chọn ngày cưới"
                } else {
                    "Chọn ngày khai trương"
                });
            });
            if cuoi {
                let href = bc.lien_ket("van-khan?bai=cuoi_hoi");
                h.the("a", &[("class", "nut phu"), ("href", &href)], |h| {
                    bieu_tuong(h, Man::VanKhan.bieu_tuong());
                    h.chu("Văn khấn cưới hỏi");
                });
            }
        },
    );
    h.xong()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ket_qua, tom_tat, trang};
    use crate::khung::BoiCanh;

    #[test]
    fn tom_tat_dem_dung() {
        let d = [
            json!({"muc": "hop"}),
            json!({"muc": "ky"}),
            json!({"muc": "ky"}),
            json!({"muc": "tham_khao"}),
        ];
        assert_eq!(tom_tat(&d), "3 cách xem: 1 hợp, 2 kỵ.");
    }

    #[test]
    fn thoat_ten_nguoi() {
        let bang: [(&str, &str); 0] = [];
        let bc = BoiCanh::new("/khk", &bang);
        let html = ket_qua(
            &bc,
            &json!({"muc_dich": "cuoi", "nguoi": [{"ten": "<img src=x>"}], "dong": []}),
        );
        assert!(html.contains("&lt;img src=x&gt;") && !html.contains("<img"));
        assert!(trang(&bc, None).contains("action=\"/khk/phan/hop-tuoi\""));
    }
}
