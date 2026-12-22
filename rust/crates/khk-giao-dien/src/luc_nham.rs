//! Kết quả Đại Lục Nhâm của Hỏi một việc: bàn mười hai cung (Ngọ ở trên, Tý ở dưới) có ba truyền ở giữa,
//! bốn khóa, sáu bước đọc kèm câu sách, các khóa mà bàn trúng, nút chỉ từng ô.

use serde_json::Value;

use crate::bieu_mau::{mang, s};
use crate::html::Html;
use crate::khung::{chu_han, thuat_ngu};
use crate::tu_dien::loi_thuong;

/// Cung ở mười sáu ô của lưới bốn cột, theo thứ tự đọc; `None` là phần giữa bàn (chỉ in một lần).
const O_BAN: [Option<usize>; 13] = [
    Some(5),
    Some(6),
    Some(7),
    Some(8),
    Some(4),
    None,
    Some(9),
    Some(3),
    Some(10),
    Some(2),
    Some(1),
    Some(0),
    Some(11),
];

fn co(v: &Value, k: &str) -> bool {
    v.get(k) == Some(&Value::Bool(true))
}

fn tn(h: &mut Html, ten: &str) {
    if loi_thuong(ten).is_some() {
        thuat_ngu(h, ten, ten);
    } else {
        h.chu(ten);
    }
}

/// Lớp màu của tướng: tốt hay xấu theo sách.
fn lop_tuong(t: &Value) -> &'static str {
    if s(t, "tinh") == "tot" {
        "ln-tuong tot"
    } else {
        "ln-tuong xau"
    }
}

fn o_cung(h: &mut Html, so: usize, c: &Value) {
    let truyen = mang(c, "truyen");
    let lop = format!(
        "ln-cung{}{}",
        if truyen.is_empty() { "" } else { " truyen" },
        if co(c, "khong") { " khong" } else { "" }
    );
    h.the(
        "div",
        &[("class", &lop), ("id", &format!("ln-c{so}"))],
        |h| {
            h.the_chu(
                "span",
                &[("class", lop_tuong(&c["tuong"]))],
                s(&c["tuong"], "vi"),
            );
            h.the_chu("b", &[], s(&c["than"], "vi"));
            h.the_chu(
                "small",
                &[("class", "mu")],
                &format!("trên {}", s(&c["dia"], "vi")),
            );
            let mut nhan: Vec<&str> = truyen.iter().filter_map(Value::as_str).collect();
            for (khoa, chu) in [("la_can", "Can"), ("la_chi", "Chi"), ("khong", "Không")] {
                if co(c, khoa) {
                    nhan.push(chu);
                }
            }
            if !nhan.is_empty() {
                h.the("span", &[("class", "ln-nhan")], |h| {
                    for x in nhan {
                        h.the_chu("i", &[], x);
                    }
                });
            }
        },
    );
}

fn ba_truyen(h: &mut Html, r: &Value) {
    h.the("div", &[("class", "ln-giua")], |h| {
        h.the("ol", &[("class", "ln-truyen")], |h| {
            for (i, t) in mang(r, "tam_truyen").iter().enumerate() {
                h.the("li", &[("id", &format!("ln-t{}", i + 1))], |h| {
                    h.the_chu("small", &[("class", "mu")], s(t, "ten"));
                    h.the("span", &[], |h| {
                        h.the_chu("b", &[], s(&t["than"], "vi"));
                        h.chu(" ");
                        h.the_chu(
                            "span",
                            &[("class", lop_tuong(&t["tuong"]))],
                            s(&t["tuong"], "vi"),
                        );
                    });
                });
            }
        });
    });
}

fn bon_khoa(h: &mut Html, r: &Value) {
    h.the("ol", &[("class", "ln-khoa"), ("id", "ln-khoa")], |h| {
        for (i, k) in mang(r, "tu_khoa").iter().enumerate() {
            h.the("li", &[("id", &format!("ln-k{}", i + 1))], |h| {
                h.the_chu("small", &[("class", "mu")], &format!("Khóa {}", i + 1));
                h.the_chu(
                    "span",
                    &[("class", lop_tuong(&k["tuong"]))],
                    s(&k["tuong"], "vi"),
                );
                h.the_chu("b", &[], s(&k["tren"], "vi"));
                h.the_chu("b", &[("class", "ln-duoi")], s(&k["duoi"], "vi"));
                if !s(k, "khac").is_empty() {
                    h.the_chu("small", &[("class", "ln-khac")], s(k, "khac"));
                }
            });
        }
    });
}

fn trich(h: &mut Html, han: &str, vi: &str, nguon: &str) {
    h.the("blockquote", &[("class", "hd-trich")], |h| {
        h.the_chu("span", &[("lang", "zh-Hans")], han);
        h.the_chu(
            "small",
            &[],
            &if vi.is_empty() {
                nguon.to_owned()
            } else {
                format!("{vi} ({nguon})")
            },
        );
    });
}

fn sau_buoc(h: &mut Html, r: &Value) {
    h.the(
        "section",
        &[("class", "wg ln-doc"), ("aria-labelledby", "ln-doc-t")],
        |h| {
            h.the_chu("h2", &[("id", "ln-doc-t")], "Đọc theo sáu bước");
            for (i, b) in mang(r, "buoc").iter().enumerate() {
                let mo: &[(&'static str, &str)] = if i == 0 {
                    &[("class", "ln-buoc"), ("open", "open")]
                } else {
                    &[("class", "ln-buoc")]
                };
                h.the("details", mo, |h| {
                    h.the("summary", &[], |h| {
                        h.the_chu(
                            "span",
                            &[("class", "hd-q"), ("aria-hidden", "true")],
                            &(i + 1).to_string(),
                        );
                        h.chu(s(b, "ten"));
                    });
                    for l in mang(b, "loi").iter().filter_map(Value::as_str) {
                        h.the_chu("p", &[], l);
                    }
                    h.the("details", &[("class", "hd-loi")], |h| {
                        h.the_chu(
                            "summary",
                            &[],
                            &format!("Lời sách ({})", mang(b, "sach").len()),
                        );
                        for c in mang(b, "sach") {
                            trich(h, s(c, "han"), s(c, "vi"), s(c, "nguon"));
                        }
                    });
                });
            }
            h.the("div", &[("class", "hd-nut")], |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut phu"),
                        ("data-tung-buoc", "tb-luc-nham"),
                    ],
                    "Chỉ từng ô trên bàn",
                );
            });
            // Danh sách ẩn cho thanh chỉ dẫn của tra-cuu.js: mỗi bước lấy câu đầu và câu sách đầu.
            h.the(
                "ol",
                &[
                    ("id", "tb-luc-nham"),
                    ("class", "tb-du-lieu"),
                    ("hidden", "hidden"),
                    ("data-ten", "Đọc bàn Lục Nhâm theo thứ tự"),
                ],
                |h| {
                    for b in mang(r, "buoc").iter().filter(|b| !s(b, "o").is_empty()) {
                        h.the("li", &[("data-chi", s(b, "o"))], |h| {
                            let dau: Vec<&str> = mang(b, "loi")
                                .iter()
                                .filter_map(Value::as_str)
                                .take(2)
                                .collect();
                            h.the_chu("p", &[], &format!("{}. {}", s(b, "ten"), dau.join(" ")));
                            if let Some(c) = mang(b, "sach").first() {
                                trich(h, s(c, "han"), s(c, "vi"), s(c, "nguon"));
                            }
                        });
                    }
                },
            );
        },
    );
}

fn cac_khoa(h: &mut Html, r: &Value) {
    h.the("section", &[("class", "wg ln-doc"), ("aria-labelledby", "ln-kt-t")], |h| {
        h.the_chu("h2", &[("id", "ln-kt-t")], "Các khóa của bàn");
        for k in mang(r, "khoa_the") {
            h.the("details", &[("class", "ln-buoc")], |h| {
                h.the("summary", &[], |h| {
                    h.chu(s(k, "ten"));
                    h.chu(" ");
                    h.the_chu("span", &[("class", "mu"), ("lang", "zh-Hant")], s(k, "han"));
                });
                h.the_chu("p", &[("class", "mu")], s(k, "dieu_kien"));
                h.the_chu("p", &[], s(k, "y"));
                trich(h, s(k, "cau"), "", s(k, "nguon"));
            });
        }
        h.the_chu(
            "p",
            &[("class", "mu ln-ghi")],
            "Ba khóa Hợp Hoan, Tam Âm, Long Chiến chỉ xét khi có năm sinh và giới tính. Trang chưa xét sáu khóa Phồn Xương, Giải Ly, Nhị Phiền, Thiên Khấu, Truân Phúc, Tai Ách vì sách cần thêm dữ kiện hoặc nói chưa đủ rõ.",
        );
    });
}

fn ghi_chu(h: &mut Html, r: &Value) {
    let b = &r["buoi"];
    let n = &r["nguyet_tuong"];
    h.the("details", &[("class", "kq-gc")], |h| {
        h.the_chu("summary", &[], "Cách tính và ghi chú");
        h.the("ul", &[], |h| {
            h.the_chu(
                "li",
                &[],
                &format!(
                    "Nguyệt tướng {} ({}) dùng từ {} lúc {}, đổi đúng giờ trung khí.",
                    s(n, "vi"),
                    s(n, "ten"),
                    s(n, "trung_khi"),
                    s(n, "tu")
                ),
            );
            h.the_chu(
                "li",
                &[],
                &if co(b, "tu_chon") {
                    format!("Quý nhân {} do người hỏi chọn.", s(b, "ten"))
                } else {
                    format!(
                        "Ở {} mặt trời mọc khoảng {}, lặn khoảng {}, nên giờ này dùng quý nhân {}.",
                        s(r, "noi"),
                        s(b, "moc"),
                        s(b, "lan"),
                        s(b, "ten")
                    )
                },
            );
            h.the_chu(
                "li",
                &[],
                &format!(
                    "Mười hai tướng xếp {} quanh bàn.",
                    if co(r, "thuan") {
                        "thuận"
                    } else {
                        "nghịch"
                    }
                ),
            );
            if co(r, "sang_ngay") {
                h.the_chu(
                    "li",
                    &[],
                    "Hỏi từ 23 giờ nên tính sang ngày hôm sau. Đổi được ở Tùy chọn.",
                );
            }
            if !s(r, "di_ban").is_empty() {
                h.the_chu("li", &[], s(r, "di_ban"));
            }
            h.the_chu("li", &[], "Bản dịch câu sách chưa có người hiệu đính.");
        });
    });
}

/// Kết quả của `POST /phan/luc-nham`.
pub fn ket_qua(r: &Value) -> String {
    let mut h = Html::new();
    h.the(
        "div",
        &[("class", "kq kq-luc-nham"), ("data-kq", "luc-nham")],
        |h| {
            h.the("section", &[("class", "wg ln-dau")], |h| {
                h.the_chu("h2", &[("translate", "no")], s(r, "viec"));
                let t = &r["tru"];
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    &format!(
                        "Năm {}, tháng {}, ngày {}, giờ {}",
                        s(t, "nam"),
                        s(t, "thang"),
                        s(t, "ngay"),
                        s(t, "gio")
                    ),
                );
                h.the("p", &[], |h| {
                    if let Some(k) = mang(r, "khoa_the").first() {
                        h.chu("Khóa ");
                        h.the_chu("b", &[], s(k, "ten"));
                        h.chu(" ");
                        chu_han(h, s(k, "han"), "han nho");
                        h.chu(". ");
                    }
                    tn(h, "Nguyệt tướng");
                    h.chu(&format!(" {}, ", s(&r["nguyet_tuong"], "vi")));
                    tn(h, "Quý nhân");
                    h.chu(&format!(" {}, ", s(&r["buoi"], "ten")));
                    tn(h, "Không vong");
                    let khong: Vec<&str> =
                        mang(r, "khong").iter().filter_map(Value::as_str).collect();
                    h.chu(&format!(" {}.", khong.join(", ")));
                });
            });
            h.the(
                "section",
                &[("class", "wg ln-khung"), ("aria-label", "Bàn Lục Nhâm")],
                |h| {
                    h.the("div", &[("class", "ln-ban"), ("id", "ln-ban")], |h| {
                        let cung = mang(r, "cung");
                        for o in O_BAN {
                            match o {
                                Some(so) => {
                                    if let Some(c) = cung.get(so) {
                                        o_cung(h, so, c);
                                    }
                                }
                                None => ba_truyen(h, r),
                            }
                        }
                    });
                    bon_khoa(h, r);
                    h.the("p", &[("class", "mu ln-ghi")], |h| {
                        h.chu("Mỗi ô: ");
                        thuat_ngu(h, "Mười hai thiên tướng", "tướng");
                        h.chu(", thần, cung bên dưới. Viền vàng là ");
                        thuat_ngu(h, "Tam truyền", "tam truyền");
                        h.chu(". Hàng dưới là ");
                        thuat_ngu(h, "Tứ khóa", "tứ khóa");
                        h.chu(". Chấm xanh là tướng tốt, chấm đỏ là tướng xấu.");
                    });
                },
            );
            sau_buoc(h, r);
            cac_khoa(h, r);
            ghi_chu(h, r);
        },
    );
    h.xong()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::ket_qua;

    #[test]
    fn thoat_chu_va_du_phan() {
        let t = json!({"vi": "Thanh Long", "tinh": "tot"});
        let cung: Vec<_> = (0..12)
            .map(|_| json!({"than": {"vi": "Tý"}, "dia": {"vi": "Sửu"}, "tuong": t, "truyen": ["Sơ"]}))
            .collect();
        let html = ket_qua(&json!({
            "viec": "<b>x", "cung": cung,
            "buoc": [{"ten": "Khóa", "o": "ln-k1", "loi": ["Câu <u>"], "sach": [{"han": "课", "vi": "v", "nguon": "n"}]}],
            "khoa_the": [{"ten": "Nguyên Thủ", "han": "元首"}],
        }));
        assert!(html.contains("&lt;b&gt;x") && !html.contains("<u>"));
        assert_eq!(html.matches("id=\"ln-c").count(), 12);
        assert!(
            html.contains("data-chi=\"ln-k1\"") && html.contains("data-tung-buoc=\"tb-luc-nham\"")
        );
        assert!(!html.contains(" style="));
    }
}
