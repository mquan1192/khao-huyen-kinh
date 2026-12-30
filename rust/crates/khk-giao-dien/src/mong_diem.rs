//! Mộng và điềm (`/mong-diem`): tra điềm mộng theo 周公解夢 và điềm lạ theo giờ theo 玉匣記. Hai biểu mẫu
//! gửi tới `POST /phan/giai-mong` và `POST /phan/diem-la`; thứ đã tìm không nằm trong địa chỉ trang.

use serde_json::Value;

use crate::bieu_mau::{kq_cho, s};
use crate::giai_nghia;
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, Man, chu_han};

/// Thứ hay gặp trong mộng, bấm để tìm ngay.
const HAY_GAP: [&str; 12] = [
    "rắn",
    "răng",
    "nước",
    "cá",
    "lửa",
    "máu",
    "tóc",
    "bay",
    "rồng",
    "giếng",
    "ngựa",
    "quan tài",
];

/// Mười hai giờ: chữ Hán, tên Việt, khung giờ.
pub(crate) const GIO: [(&str, &str, &str); 12] = [
    ("子", "Tý", "23–1h"),
    ("丑", "Sửu", "1–3h"),
    ("寅", "Dần", "3–5h"),
    ("卯", "Mão", "5–7h"),
    ("辰", "Thìn", "7–9h"),
    ("巳", "Tỵ", "9–11h"),
    ("午", "Ngọ", "11–13h"),
    ("未", "Mùi", "13–15h"),
    ("申", "Thân", "15–17h"),
    ("酉", "Dậu", "17–19h"),
    ("戌", "Tuất", "19–21h"),
    ("亥", "Hợi", "21–23h"),
];

/// Một mục của sách giải mộng, để duyệt.
#[derive(Debug, Clone, Copy)]
pub struct MucMong<'a> {
    /// Số thứ tự, từ 1.
    pub stt: usize,
    /// Tên Việt.
    pub ten: &'a str,
    /// Số điềm.
    pub so: usize,
}

/// Câu của Mộng Giải Toàn Thư khi khác câu đang hiện.
#[derive(Debug, Clone, Copy)]
pub struct CauKhac<'a> {
    /// Câu Hán của sách kia.
    pub han: &'a str,
    /// Lời điềm của sách kia; `None` khi chỉ là chỗ bản chép sai chữ.
    pub vi: Option<&'a str>,
}

/// Một điềm mộng.
#[derive(Debug, Clone, Copy)]
pub struct DiemMong<'a> {
    /// Tên mục chứa điềm.
    pub muc: &'a str,
    /// Câu Hán.
    pub han: &'a str,
    /// "Thấy gì: điềm gì".
    pub vi: &'a str,
    /// Câu của sách thứ hai, nếu khác.
    pub khac: Option<CauKhac<'a>>,
}

/// Dữ liệu dựng trang.
#[derive(Debug, Clone, Copy)]
pub struct DauVao<'a> {
    /// 27 mục của sách giải mộng.
    pub muc: &'a [MucMong<'a>],
    /// 12 loại điềm lạ (`du-lieu/tri-thuc/tap_chiem/diem_theo_gio.yaml`, khóa `loai`).
    pub loai: &'a [Value],
}

fn mo_bieu_mau(h: &mut Html, bc: &BoiCanh<'_>, phan: &str, than: impl FnOnce(&mut Html)) {
    let action = bc.lien_ket(&format!("phan/{phan}"));
    h.the(
        "form",
        &[
            ("class", "bm"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", phan),
            ("data-dich", "#ket-qua"),
            ("autocomplete", "off"),
        ],
        than,
    );
}

fn nut_gui(h: &mut Html, ten: &str, gia_tri: &str, than: impl FnOnce(&mut Html)) {
    h.the(
        "button",
        &[
            ("type", "submit"),
            ("class", "md-nut"),
            ("name", ten),
            ("value", gia_tri),
        ],
        than,
    );
}

fn bang_mong(h: &mut Html, bc: &BoiCanh<'_>, muc: &[MucMong<'_>]) {
    h.the(
        "div",
        &[("class", "hq-cot"), ("data-bang", "giai-mong")],
        |h| {
            giai_nghia::the(h, &giai_nghia::GIAI_MONG);
            h.the(
                "section",
                &[("class", "wg hq-bang"), ("aria-label", "Giải mộng")],
                |h| {
                    mo_bieu_mau(h, bc, "giai-mong", |h| {
                        h.the("label", &[("class", "bm-o")], |h| {
                            h.the_chu("span", &[("class", "bm-nhan")], "Mơ thấy gì");
                            h.the_rong(
                                "input",
                                &[
                                    ("type", "search"),
                                    ("name", "tu"),
                                    ("maxlength", "60"),
                                    ("placeholder", "rắn, răng, nước"),
                                    ("required", "required"),
                                    ("enterkeyhint", "search"),
                                ],
                            );
                        });
                        h.the("div", &[("class", "bm-nut")], |h| {
                            h.the_chu("button", &[("type", "submit"), ("class", "nut")], "Tìm");
                        });
                    });
                    // Nút chọn nhanh ở biểu mẫu riêng để ô tìm trống không chặn việc gửi.
                    mo_bieu_mau(h, bc, "giai-mong", |h| {
                        h.the(
                            "div",
                            &[
                                ("class", "md-hang"),
                                ("role", "group"),
                                ("aria-label", "Thứ hay gặp"),
                            ],
                            |h| {
                                for t in HAY_GAP {
                                    nut_gui(h, "tu", t, |h| {
                                        h.chu(t);
                                    });
                                }
                            },
                        );
                        h.the("details", &[("class", "bm-nc")], |h| {
                            h.the_chu("summary", &[], "Xem theo mục của sách");
                            h.the("div", &[("class", "md-muc")], |h| {
                                for m in muc {
                                    nut_gui(h, "muc", &m.stt.to_string(), |h| {
                                        h.the_chu("span", &[], m.ten);
                                        h.the_chu("small", &[("class", "mu")], &m.so.to_string());
                                    });
                                }
                            });
                        });
                    });
                },
            );
        },
    );
}

fn bang_diem(h: &mut Html, bc: &BoiCanh<'_>, loai: &[Value]) {
    h.the(
        "div",
        &[("class", "hq-cot"), ("data-bang", "diem-la")],
        |h| {
            giai_nghia::the(h, &giai_nghia::DIEM_LA);
            h.the(
                "section",
                &[("class", "wg hq-bang"), ("aria-label", "Điềm lạ")],
                |h| {
                    mo_bieu_mau(h, bc, "diem-la", |h| {
                        h.the("label", &[("class", "bm-o")], |h| {
                            h.the_chu("span", &[("class", "bm-nhan")], "Xảy ra lúc nào");
                            h.the(
                                "select",
                                &[("name", "gio"), ("data-mac-dinh", "canh")],
                                |h| {
                                    for (i, (_, vi, khung)) in GIO.iter().enumerate() {
                                        h.the_chu(
                                            "option",
                                            &[("value", &i.to_string())],
                                            &format!("Giờ {vi} ({khung})"),
                                        );
                                    }
                                },
                            );
                        });
                        h.the_chu("p", &[("class", "bm-nhan")], "Bấm vào điều vừa gặp");
                        h.the(
                            "div",
                            &[
                                ("class", "md-hang"),
                                ("role", "group"),
                                ("aria-label", "Điều vừa gặp"),
                            ],
                            |h| {
                                for l in loai {
                                    nut_gui(h, "loai", s(l, "id"), |h| {
                                        h.chu(s(l, "vi"));
                                    });
                                }
                            },
                        );
                    });
                },
            );
        },
    );
}

/// Dựng cả trang; `tab` là `giai-mong` hoặc `diem-la`, `ket_qua` là đoạn của một lần gửi không có JavaScript.
pub fn trang(bc: &BoiCanh<'_>, vao: &DauVao<'_>, tab: &str, ket_qua: Option<&str>) -> String {
    let tab = if tab == "diem-la" { tab } else { "giai-mong" };
    khung::trang(bc, Man::MongDiem, |h| {
        h.the(
            "section",
            &[
                ("class", "scr hq md"),
                ("aria-labelledby", "h-man"),
                ("data-man", "mong-diem"),
            ],
            |h| {
                h.the("div", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-man")], "Mộng và điềm");
                    h.the_chu(
                        "p",
                        &[("class", "mu")],
                        "Tra xem sách xưa ghi gì về giấc mơ, máy mắt, ù tai, hắt hơi.",
                    );
                });
                h.the(
                    "div",
                    &[
                        ("class", "sub"),
                        ("role", "group"),
                        ("aria-label", "Tra gì"),
                        ("data-tabs", "md"),
                    ],
                    |h| {
                        for (ma, ten) in [("giai-mong", "Giải mộng"), ("diem-la", "Điềm lạ")]
                        {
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
                        bang_mong(h, bc, vao.muc);
                        bang_diem(h, bc, vao.loai);
                    });
                    h.the(
                        "div",
                        &[("id", "ket-qua"), ("class", "ket-qua hq-kq")],
                        |h| match ket_qua {
                            // Đoạn do crate này dựng, đã thoát.
                            Some(k) => {
                                h.chen_html_khong_thoat(k);
                            }
                            None => kq_cho(
                                h,
                                Man::MongDiem.bieu_tuong(),
                                &[
                                    "Gõ một hai chữ nói đúng điều đã thấy, ví dụ rắn, răng, nước.",
                                    "Chưa rõ gõ gì thì chạm một chữ gợi ý.",
                                    "Kết quả là lời sách xưa ghi, để biết chứ không phải lời đoán.",
                                ],
                            ),
                        },
                    );
                });
            },
        );
    })
}

fn nguon(h: &mut Html, chu: &str) {
    h.the_chu("p", &[("class", "mu kq-tt-nho")], chu);
}

/// Kết quả giải mộng: `tieu_de` là từ đã tìm hoặc tên mục.
pub fn ket_qua_mong(tieu_de: &str, diem: &[DiemMong<'_>]) -> String {
    let mut h = Html::new();
    h.the("div", &[("class", "kq"), ("data-kq", "giai-mong")], |h| {
        if diem.is_empty() {
            h.the("section", &[("class", "wg md-trong")], |h| {
                h.the_chu(
                    "h2",
                    &[],
                    &format!("Sách không ghi điềm nào về “{tieu_de}”"),
                );
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Thử một từ ngắn hơn, như tên con vật hoặc đồ vật đã thấy.",
                );
            });
            return;
        }
        h.the("section", &[("class", "wg md-kq")], |h| {
            h.the("header", &[("class", "md-dau")], |h| {
                h.the_chu("h2", &[], tieu_de);
                h.the_chu(
                    "span",
                    &[("class", "mu")],
                    &format!("{} điềm", diem.len()),
                );
            });
            h.the("ul", &[("class", "md-ds")], |h| {
                for d in diem {
                    h.the("li", &[], |h| {
                        let (thay, loi) = d.vi.split_once(": ").unwrap_or((d.vi, ""));
                        h.the_chu("b", &[], thay);
                        if !loi.is_empty() {
                            h.the_chu("span", &[], loi);
                        }
                        chu_han(h, d.han, "han nho");
                        if let Some(k) = d.khac {
                            let loi = match k.vi {
                                Some(vi) => format!("Mộng Giải Toàn Thư ghi khác: {vi}"),
                                None => "Câu trên chép sai chữ, đọc theo Mộng Giải Toàn Thư".to_owned(),
                            };
                            h.the_chu("small", &[("class", "mu")], &loi);
                            chu_han(h, k.han, "han nho");
                        }
                    });
                }
            });
        });
        nguon(h, "Theo Chu Công Giải Mộng, soát chữ với Mộng Giải Toàn Thư, chỉ nên xem cho biết. Lời Việt là bản dịch tóm, đã đối chiếu lại với câu Hán. Câu nào nói về bệnh thì vẫn nên đi khám.");
    });
    h.xong()
}

fn loi_diem(h: &mut Html, v: &Value) {
    match v {
        Value::String(t) => {
            h.the_chu("span", &[], t);
        }
        _ => {
            for (k, ten) in [("trai", "Bên trái"), ("phai", "Bên phải")] {
                h.the("span", &[], |h| {
                    h.the_chu("small", &[("class", "mu")], ten);
                    h.chu(" ");
                    h.chu(s(v, k));
                });
            }
        }
    }
}

/// Kết quả điềm lạ: `loai` là một phần tử của [`DauVao::loai`], `gio` từ 0 (Tý) tới 11 (Hợi).
pub fn ket_qua_diem(loai: &Value, gio: usize) -> String {
    let (han_gio, ten_gio, khung) = GIO[gio.min(11)];
    let d = &loai["gio"][han_gio];
    let mut h = Html::new();
    h.the("div", &[("class", "kq"), ("data-kq", "diem-la")], |h| {
        h.the("section", &[("class", "wg md-kq")], |h| {
            h.the("header", &[("class", "md-dau")], |h| {
                h.the_chu("h2", &[], s(loai, "vi"));
                h.the_chu(
                    "span",
                    &[("class", "mu")],
                    &format!("giờ {ten_gio}, {khung}"),
                );
            });
            h.the("div", &[("class", "md-loi")], |h| loi_diem(h, &d["vi"]));
            chu_han(h, s(d, "han"), "han nho");
            if !s(d, "nghi").is_empty() {
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    &format!("Bản chép có chỗ sai: {}.", s(d, "nghi")),
                );
            }
        });
        h.the("section", &[("class", "wg md-kq")], |h| {
            h.the_chu("h3", &[], "Cả mười hai giờ");
            h.the("ol", &[("class", "md-gio")], |h| {
                for (i, (han, vi, khung)) in GIO.iter().enumerate() {
                    let mut tt: Vec<ThuocTinh<'_>> = Vec::new();
                    if i == gio {
                        tt.push(("aria-current", "true"));
                    }
                    h.the("li", &tt, |h| {
                        h.the("span", &[("class", "md-g")], |h| {
                            h.the_chu("b", &[], vi);
                            h.the_chu("small", &[("class", "mu")], khung);
                        });
                        h.the("div", &[], |h| loi_diem(h, &loai["gio"][*han]["vi"]));
                    });
                }
            });
        });
        nguon(h, "Theo Ngọc Hạp Ký, chỉ có một sách nên xem cho biết. Ù tai, máy mắt, hồi hộp kéo dài thì nên đi khám.");
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn loai() -> Value {
        let gio: serde_json::Map<String, Value> = GIO
            .iter()
            .map(|(c, vi, _)| {
                (
                    (*c).to_owned(),
                    json!({"han": "左有貴人", "vi": {"trai": format!("Trái {vi}"), "phai": "Phải <b>"}, "nghi": "x"}),
                )
            })
            .collect();
        json!({"id": "may_mat", "vi": "Máy mắt", "gio": gio})
    }

    #[test]
    fn trang_co_hai_bieu_mau() {
        let l = [loai()];
        let muc = [MucMong {
            stt: 25,
            ten: "Rồng, rắn",
            so: 3,
        }];
        let vao = DauVao {
            muc: &muc,
            loai: &l,
        };
        let html = trang(
            &BoiCanh::new("/khk", &[("x", "y")]),
            &vao,
            "diem-la",
            Some("<p>kq</p>"),
        );
        assert!(html.contains("action=\"/khk/phan/giai-mong\""));
        assert!(html.contains("action=\"/khk/phan/diem-la\""));
        assert!(html.contains("name=\"muc\" value=\"25\""));
        assert!(html.contains("name=\"loai\" value=\"may_mat\""));
        assert!(html.contains("data-tab=\"diem-la\" aria-pressed=\"true\""));
        assert!(html.contains("<p>kq</p>") && !html.contains(" style="));
    }

    #[test]
    fn ket_qua_thoat_chu() {
        let d = [DiemMong {
            muc: "Rồng, rắn",
            han: "蛇入懷中生貴子",
            vi: "Rắn vào lòng: sinh con quý",
            khac: Some(CauKhac {
                han: "蛇入懷中主凶",
                vi: Some("xấu"),
            }),
        }];
        let k = ket_qua_mong("<i>rắn", &d);
        assert!(k.contains("&lt;i&gt;rắn") && k.contains("1 điềm"));
        assert!(k.contains("<b>Rắn vào lòng</b><span>sinh con quý</span>"));
        assert!(k.contains("Mộng Giải Toàn Thư ghi khác: xấu"));
        assert!(ket_qua_mong("<i>", &[]).contains("“&lt;i&gt;”"));
        let k = ket_qua_diem(&loai(), 3);
        assert!(k.contains("giờ Mão, 5–7h") && k.contains("Phải &lt;b&gt;"));
        assert_eq!(k.matches("aria-current=\"true\"").count(), 1);
        assert!(k.contains("Bản chép có chỗ sai"));
    }
}
