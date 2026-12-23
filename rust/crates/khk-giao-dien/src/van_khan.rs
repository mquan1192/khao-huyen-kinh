//! Văn khấn (`/van-khan`): danh sách 20 lễ theo nhóm và trang một lễ (`/van-khan?bai=<mã>&ngay=<yyyy-mm-dd>`):
//! bài khấn đã điền ngày âm và can chi, sắm lễ theo miền, trình tự, ghi chú, chỗ các bản khác nhau, nguồn.
//!
//! Tên người khấn, nơi ở, họ gia tiên, người được cúng chỉ lưu ở trình duyệt (`localStorage`) và điền
//! ngay trên trang: máy chủ trả bài khấn còn nguyên các chỗ trống `{tin_chu}`..., dựng thành
//! `<span class="vk-cho" data-k="tin_chu">……</span>`; thông tin đó không gửi lên máy chủ.

use serde_json::Value;

use crate::dung_chung::{bo_ma_nguon, dung, mang, s, so};
use crate::giai_nghia;
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man, bieu_tuong};
use crate::tim_kiem::Dau;

/// Tên tháng âm lịch trong bài khấn.
const THANG_AM: [&str; 12] = [
    "Giêng",
    "Hai",
    "Ba",
    "Tư",
    "Năm",
    "Sáu",
    "Bảy",
    "Tám",
    "Chín",
    "Mười",
    "Mười một",
    "Chạp",
];

/// Trường điền ở trình duyệt: (mã, nhãn, gợi ý).
const TRUONG: [(&str, &str, &str); 5] = [
    ("tin_chu", "Người khấn", "Nguyễn Văn A"),
    ("dia_chi", "Nơi ở", "Phường, quận, tỉnh"),
    ("ho", "Họ gia tiên", "Nguyễn"),
    ("nguoi_mat", "Người được cúng", "Hiển khảo Nguyễn Văn B"),
    ("ten_be", "Tên bé", "Nguyễn Minh An"),
];

/// Miền: (mã, tên).
const MIEN: [(&str, &str); 3] = [
    ("nam", "Miền Nam"),
    ("bac", "Miền Bắc làm khác"),
    ("trung", "Miền Trung làm khác"),
];

fn mo_ta(h: &mut Html) {
    h.the("div", &[("class", "tieu")], |h| {
        h.the_chu("h1", &[("id", "h-man")], "Văn khấn");
        h.the_chu(
            "p",
            &[("class", "mu")],
            "Chọn lễ để xem bài khấn, sắm lễ và trình tự.",
        );
    });
    giai_nghia::the(h, &giai_nghia::VAN_KHAN);
}

/// Trang danh sách lễ; `loi` là thông báo khi mở một lễ không được (mã lạ, ngày sai).
pub fn trang_danh_sach(bc: &BoiCanh<'_>, ds: &Value, loi: Option<&str>) -> String {
    khung::trang(bc, Man::VanKhan, |h| {
        h.the(
            "section",
            &[
                ("class", "scr vk"),
                ("aria-labelledby", "h-man"),
                ("data-man", "van-khan"),
            ],
            |h| {
                mo_ta(h);
                if let Some(l) = loi {
                    h.the("div", &[("class", "loi"), ("role", "alert")], |h| {
                        h.the_chu("p", &[], l);
                    });
                }
                h.the(
                    "div",
                    &[
                        ("class", "sub vk-nhom can-js"),
                        ("role", "group"),
                        ("aria-label", "Nhóm lễ"),
                    ],
                    |h| {
                        for (i, g) in mang(ds, "nhom").iter().enumerate() {
                            h.the_chu(
                                "button",
                                &[
                                    ("type", "button"),
                                    ("data-nhom", s(g, "key")),
                                    ("aria-pressed", if i == 0 { "true" } else { "false" }),
                                ],
                                s(g, "ten"),
                            );
                        }
                    },
                );
                for (i, g) in mang(ds, "nhom").iter().enumerate() {
                    let id = format!("nhom-{}", s(g, "key"));
                    let mut tt = vec![
                        ("class", "vk-nhom-muc"),
                        ("id", id.as_str()),
                        ("data-nhom", s(g, "key")),
                    ];
                    if i > 0 {
                        tt.push(("data-an", "1"));
                    }
                    h.the("section", &tt, |h| {
                        h.the_chu("h2", &[("class", "vk-h2")], s(g, "ten"));
                        h.the("ul", &[("class", "vk-ds")], |h| {
                            for le in mang(ds, "le").iter().filter(|l| s(l, "nhom") == s(g, "key")) {
                                h.the("li", &[], |h| {
                                    let href = bc.lien_ket(&format!("van-khan?bai={}", s(le, "id")));
                                    h.the("a", &[("class", "wg vk-le"), ("href", &href)], |h| {
                                        h.the("span", &[], |h| {
                                            h.the_chu("strong", &[], s(le, "ten"));
                                            h.the_chu("small", &[("class", "mu")], &bo_ma_nguon(s(le, "khi")));
                                        });
                                        bieu_tuong(h, "i-phai");
                                    });
                                });
                            }
                        });
                    });
                }
                h.the("p", &[("class", "vk-chan")], |h| {
                    let href = bc.lien_ket(Man::NhacNgay.duong_dan());
                    h.the_chu(
                        "a",
                        &[("class", "nut-phu"), ("href", &href)],
                        "Nhắc rằm, lễ, giỗ trên điện thoại",
                    );
                });
                h.the_chu(
                    "p",
                    &[("class", "mu vk-chan")],
                    "Bản phổ thông, theo lối miền Nam, đã so nhiều nguồn. Nhà có lệ riêng thì theo lệ nhà.",
                );
            },
        );
    })
}

/// "Âm lịch 28 tháng Giêng, năm Đinh Mùi · ngày Quý Mùi".
fn am_lich(b: &Value) -> String {
    let n = &b["ngay"];
    let a = &n["am"];
    let t = usize::try_from(so(a, "month") - 1).unwrap_or(0);
    format!(
        "Âm lịch {} tháng {}{}, năm {} · ngày {}",
        so(a, "day"),
        THANG_AM.get(t).copied().unwrap_or(""),
        if dung(a, "is_leap") { " nhuận" } else { "" },
        s(a, "year_vi"),
        s(n, "can_chi_ngay")
    )
}

/// Một mục có thể là chuỗi hoặc `{"tên mâm": "các món"}`.
fn mon(v: &Value) -> String {
    match v {
        Value::String(x) => bo_ma_nguon(x),
        Value::Object(o) => {
            let t = o
                .iter()
                .map(|(k, v)| format!("{k}: {}", v.as_str().unwrap_or_default()))
                .collect::<Vec<_>>()
                .join("; ");
            bo_ma_nguon(&t)
        }
        other => other.to_string(),
    }
}

fn danh_sach_dong(h: &mut Html, lop: &'static str, muc: &[Value]) {
    h.the("ul", &[("class", lop)], |h| {
        for x in muc {
            h.the_chu("li", &[], &mon(x));
        }
    });
}

/// Một dòng lời khấn: `{tin_chu}`... thành chỗ trống để trình duyệt điền.
fn dong_loi(h: &mut Html, text: &str) {
    let mut rest = text;
    h.the("p", &[], |h| {
        while let Some(i) = rest.find('{') {
            let (truoc, sau) = rest.split_at(i);
            let Some(j) = sau.find('}') else { break };
            let ten = &sau[1..j];
            if ten.is_empty() || !ten.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
                h.chu(truoc);
                h.chu("{");
                rest = &sau[1..];
                continue;
            }
            h.chu(truoc);
            h.the_chu(
                "span",
                &[
                    ("class", "vk-cho"),
                    ("data-k", ten),
                    ("title", "Điền ở ô phía trên"),
                ],
                "……",
            );
            rest = &sau[j + 1..];
        }
        h.chu(rest);
    });
}

fn nhan_truong(k: &str) -> (&'static str, &'static str) {
    TRUONG
        .iter()
        .find(|(m, _, _)| *m == k)
        .map_or(("", ""), |(_, n, g)| (*n, *g))
}

/// Trang một lễ. `phat` là có câu "Nam mô" hay không.
#[expect(
    clippy::too_many_lines,
    clippy::fn_params_excessive_bools,
    reason = "dựng một trang liền một khối; cờ câu Nam mô"
)]
pub fn trang_bai(bc: &BoiCanh<'_>, b: &Value, phat: bool) -> String {
    let ten = s(b, "ten");
    let dau = Dau {
        tieu_de: format!("Văn khấn: {ten} · QMystic").into(),
        mo_ta: format!(
            "{ten}: bài văn khấn, sắm lễ, trình tự cúng. {}",
            mon(&b["khi_cung"])
        )
        .into(),
        duong_dan: format!("van-khan?bai={}", s(b, "id")).into(),
        trang_con: Some(ten),
    };
    khung::trang_rieng(bc, Man::VanKhan, &dau, |h| {
        let id = s(b, "id");
        let ngay = s(&b["ngay"], "duong");
        h.the(
            "section",
            &[
                ("class", "scr vk vk-mot"),
                ("aria-labelledby", "h-man"),
                ("data-man", "van-khan"),
                ("data-bai", id),
                ("data-ngay", ngay),
                ("data-phat", if phat { "1" } else { "0" }),
            ],
            |h| {
                let ve = bc.lien_ket("van-khan");
                h.the("div", &[("class", "vk-ve")], |h| {
                    h.the("a", &[("class", "nut-phu"), ("href", &ve)], |h| {
                        bieu_tuong(h, "i-trai");
                        h.chu("Các lễ");
                    });
                });
                dau_bai(h, bc, b, phat);
                h.the(
                    "div",
                    &[
                        ("class", "sub vk-tab can-js"),
                        ("role", "tablist"),
                        ("aria-label", "Phần của lễ"),
                    ],
                    |h| {
                        for (i, (k, t)) in [
                            ("bai", "Bài khấn"),
                            ("sam", "Sắm lễ"),
                            ("trinh", "Trình tự"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            h.the_chu(
                                "button",
                                &[
                                    ("type", "button"),
                                    ("role", "tab"),
                                    ("data-phan", k),
                                    ("aria-selected", if i == 0 { "true" } else { "false" }),
                                    ("tabindex", if i == 0 { "0" } else { "-1" }),
                                ],
                                t,
                            );
                        }
                    },
                );
                h.the("div", &[("class", "vk-phan"), ("data-p", "bai")], |h| {
                    for p in mang(b, "bai_khan") {
                        bai_khan(h, p);
                    }
                });
                h.the("div", &[("class", "vk-phan"), ("data-p", "sam")], |h| {
                    sam_le(h, b);
                });
                h.the("div", &[("class", "vk-phan"), ("data-p", "trinh")], |h| {
                    h.the("div", &[("class", "wg vk-the")], |h| {
                        h.the_chu("h2", &[("class", "vk-h2 chi-in")], "Trình tự");
                        h.the("ol", &[("class", "vk-ol")], |h| {
                            for x in mang(b, "trinh_tu") {
                                h.the_chu("li", &[], &mon(x));
                            }
                        });
                    });
                });
                h.the(
                    "div",
                    &[
                        ("class", "vk-ra can-js"),
                        ("role", "group"),
                        ("aria-label", "Tải về, in"),
                    ],
                    |h| {
                        h.the_chu(
                            "button",
                            &[("type", "button"), ("class", "nut-phu"), ("data-md", "1")],
                            "Tải tệp .md",
                        );
                        h.the_chu(
                            "button",
                            &[("type", "button"), ("class", "nut-phu"), ("data-in", "1")],
                            "In hoặc lưu PDF",
                        );
                    },
                );
                them(h, b);
                h.the(
                    "dialog",
                    &[
                        ("id", "vk-doc"),
                        ("class", "vk-doc"),
                        ("aria-label", "Đọc khi khấn"),
                    ],
                    |h| {
                        h.the("div", &[("class", "vk-doc-bar")], |h| {
                            h.the_chu("strong", &[("id", "vk-doc-ten")], "");
                            h.the_chu(
                                "button",
                                &[("type", "button"), ("class", "nut-phu"), ("data-dong", "1")],
                                "Đóng",
                            );
                        });
                        h.the(
                            "div",
                            &[("class", "vk-doc-chu"), ("id", "vk-doc-chu")],
                            |_| {},
                        );
                    },
                );
            },
        );
    })
}

#[expect(
    clippy::too_many_lines,
    clippy::fn_params_excessive_bools,
    reason = "dựng một khối HTML; cờ câu Nam mô"
)]
fn dau_bai(h: &mut Html, bc: &BoiCanh<'_>, b: &Value, phat: bool) {
    let id = s(b, "id");
    let ngay = s(&b["ngay"], "duong");
    let action = bc.lien_ket("van-khan");
    h.the("header", &[("class", "wg vk-dau")], |h| {
        h.the_chu("h1", &[("id", "h-man"), ("class", "vk-ten")], s(b, "ten"));
        h.the_chu("p", &[("class", "vk-khi")], &mon(&b["khi_cung"]));
        if !s(b, "y_nghia").is_empty() {
            h.the_chu("p", &[("class", "mu vk-y")], &bo_ma_nguon(s(b, "y_nghia")));
        }
        h.the("div", &[("class", "vk-khi-ngay")], |h| {
            h.the(
                "form",
                &[("class", "vk-ngay"), ("method", "get"), ("action", &action)],
                |h| {
                    h.the_rong(
                        "input",
                        &[("type", "hidden"), ("name", "bai"), ("value", id)],
                    );
                    if !phat {
                        h.the_rong(
                            "input",
                            &[("type", "hidden"), ("name", "phat"), ("value", "0")],
                        );
                    }
                    h.the("label", &[], |h| {
                        h.the_chu("span", &[("class", "lb")], "Ngày cúng (dương lịch)");
                        h.the_rong(
                            "input",
                            &[
                                ("type", "date"),
                                ("name", "ngay"),
                                ("value", ngay),
                                ("min", "1901-01-01"),
                                ("max", "2100-12-31"),
                                ("required", "required"),
                            ],
                        );
                    });
                    h.the_chu("button", &[("type", "submit"), ("class", "nut-phu")], "Xem");
                },
            );
            h.the_chu("p", &[("class", "vk-am")], &am_lich(b));
            if dung(&b["ngay"], "tu_chon") {
                let href = bc.lien_ket("chon-ngay");
                h.the("p", &[("class", "mu vk-goi-y")], |h| {
                    h.chu("Chưa chọn được ngày? ");
                    h.the_chu(
                        "a",
                        &[("href", &href), ("class", "lien")],
                        "Xem ngày hợp ở Chọn ngày",
                    );
                });
            }
        });
        let truong = mang(b, "truong");
        if !truong.is_empty() {
            h.the("fieldset", &[("class", "vk-truong can-js")], |h| {
                h.the_chu("legend", &[("class", "lb")], "Điền vào bài khấn");
                for f in truong {
                    let k = s(f, "key");
                    let (nhan, goi_y) = nhan_truong(k);
                    let nhan = if nhan.is_empty() { s(f, "vi") } else { nhan };
                    h.the("label", &[], |h| {
                        h.the_chu("span", &[], nhan);
                        h.the_rong(
                            "input",
                            &[
                                ("type", "text"),
                                ("maxlength", "120"),
                                ("autocomplete", "off"),
                                ("placeholder", goi_y),
                                ("data-k", k),
                            ],
                        );
                    });
                }
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    "Tên và địa chỉ chỉ lưu trên máy này, không gửi đi.",
                );
            });
        }
        let phat_href = |v: &str| {
            let mut q = format!("van-khan?bai={id}&ngay={ngay}");
            if v == "0" {
                q.push_str("&phat=0");
            }
            bc.lien_ket(&q)
        };
        h.the(
            "div",
            &[
                ("class", "sub vk-phat"),
                ("role", "group"),
                ("aria-label", "Câu Nam mô"),
            ],
            |h| {
                for (v, t) in [("1", "Có câu Nam mô"), ("0", "Không")] {
                    let on = (v == "1") == phat;
                    let href = phat_href(v);
                    let mut tt = vec![
                        ("href", href.as_str()),
                        ("data-phat", v),
                        ("class", "sub-a"),
                    ];
                    if on {
                        tt.push(("aria-current", "true"));
                    }
                    h.the_chu("a", &tt, t);
                }
            },
        );
    });
}

fn bai_khan(h: &mut Html, p: &Value) {
    h.the("article", &[("class", "wg vk-bai")], |h| {
        h.the("header", &[("class", "vk-bai-dau")], |h| {
            h.the("div", &[], |h| {
                h.the_chu("h2", &[("class", "vk-h2")], s(p, "ten"));
                if !s(p, "noi_khan").is_empty() {
                    h.the_chu("small", &[("class", "mu")], s(p, "noi_khan"));
                }
            });
            h.the_chu(
                "button",
                &[
                    ("type", "button"),
                    ("class", "nut-phu can-js"),
                    ("data-doc", "1"),
                ],
                "Đọc khi khấn",
            );
        });
        h.the("div", &[("class", "vk-loi")], |h| {
            for l in mang(p, "loi") {
                dong_loi(h, l.as_str().unwrap_or_default());
            }
        });
    });
}

fn sam_le(h: &mut Html, b: &Value) {
    let sl = &b["sam_le"];
    h.the("div", &[("class", "wg vk-the")], |h| {
        h.the_chu("h2", &[("class", "vk-h2 chi-in")], "Sắm lễ");
        danh_sach_dong(h, "vk-ul", mang(sl, "chung"));
        for (k, ten) in MIEN {
            let ds = mang(sl, k);
            if ds.is_empty() {
                continue;
            }
            if k == "nam" {
                h.the("div", &[("class", "vk-mien")], |h| {
                    h.the_chu("h3", &[], ten);
                    danh_sach_dong(h, "vk-ul", ds);
                });
            } else {
                h.the("details", &[("class", "vk-mien")], |h| {
                    h.the_chu("summary", &[], ten);
                    danh_sach_dong(h, "vk-ul", ds);
                });
            }
        }
    });
}

/// Ghi chú, chỗ các bản khác nhau, nguồn: gấp lại.
fn them(h: &mut Html, b: &Value) {
    let ghi_chu = mang(b, "ghi_chu");
    let di_ban = mang(b, "di_ban");
    h.the("div", &[("class", "vk-them")], |h| {
        if !ghi_chu.is_empty() || !di_ban.is_empty() {
            h.the("details", &[("class", "wg")], |h| {
                h.the_chu("summary", &[], "Ghi chú và chỗ các bản khác nhau");
                if !ghi_chu.is_empty() {
                    danh_sach_dong(h, "vk-ul", ghi_chu);
                }
                if !di_ban.is_empty() {
                    h.the("dl", &[("class", "vk-di")], |h| {
                        for x in di_ban {
                            h.the_chu("dt", &[], s(x, "muc"));
                            h.the_chu("dd", &[], &bo_ma_nguon(s(x, "ghi")));
                        }
                    });
                }
            });
        }
        let nguon = mang(b, "nguon");
        h.the("details", &[("class", "wg")], |h| {
            h.the_chu("summary", &[], &format!("Nguồn ({})", nguon.len()));
            h.the("ul", &[("class", "vk-ul vk-nguon")], |h| {
                for n in nguon {
                    h.the("li", &[], |h| {
                        let url = s(n, "url");
                        if url.starts_with("https://") || url.starts_with("http://") {
                            h.the(
                                "a",
                                &[
                                    ("href", url),
                                    ("target", "_blank"),
                                    ("rel", "noopener noreferrer"),
                                ],
                                |h| {
                                    h.chu(s(n, "ten"));
                                    h.chu(" ↗");
                                },
                            );
                        } else {
                            h.chu(s(n, "ten"));
                        }
                    });
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::{dong_loi, trang_bai, trang_danh_sach};
    use crate::html::Html;
    use crate::khung::BoiCanh;
    use serde_json::json;

    const BANG: [(&str, &str); 0] = [];

    #[test]
    fn cho_trong_va_thoat() {
        let mut h = Html::new();
        dong_loi(
            &mut h,
            "Tín chủ con là {tin_chu}, ngụ tại {dia_chi} <b>. {x y}",
        );
        let s = h.xong();
        assert!(s.contains("data-k=\"tin_chu\""));
        assert!(s.contains("data-k=\"dia_chi\""));
        assert!(s.contains("&lt;b&gt;"));
        assert!(s.contains("{x y}"), "không phải chỗ trống thì giữ nguyên");
    }

    #[test]
    fn danh_sach_va_bai() {
        let ds = json!({"nhom": [{"key": "tet", "ten": "Tết"}], "le": [
            {"id": "ong_tao", "nhom": "tet", "ten": "Ông <Táo>", "khi": "Ngày 23 (vne_tao)."}]});
        let bc = BoiCanh::new("/khk", &BANG);
        let html = trang_danh_sach(&bc, &ds, Some("lỗi <x>"));
        assert!(html.contains("href=\"/khk/van-khan?bai=ong_tao\""));
        assert!(html.contains("Ông &lt;Táo&gt;"));
        assert!(html.contains("lỗi &lt;x&gt;"));
        assert!(!html.contains("vne_tao"));
        let b = json!({"id": "dong_tho", "ten": "Động thổ", "khi_cung": "Sáng", "y_nghia": "ý",
            "ngay": {"duong": "2027-03-05", "tu_chon": true, "can_chi_ngay": "Quý Mùi", "am": {"day": 28, "month": 1, "year_vi": "Đinh Mùi", "is_leap": false}},
            "truong": [{"key": "tin_chu", "vi": "tên"}], "bai_khan": [{"ten": "Bài", "loi": ["Con là {tin_chu}."], "noi_khan": "Trước mâm"}],
            "sam_le": {"chung": ["Hương", {"Mâm": "gà"}], "bac": ["Xôi"]}, "trinh_tu": ["Bày lễ"], "ghi_chu": ["g (vj_dt)"], "di_ban": [],
            "nguon": [{"ten": "A", "url": "javascript:alert(1)"}, {"ten": "B", "url": "https://x.vn/a"}]});
        let html = trang_bai(&bc, &b, false);
        assert!(html.contains("Âm lịch 28 tháng Giêng, năm Đinh Mùi · ngày Quý Mùi"));
        assert!(html.contains("name=\"phat\""));
        assert!(html.contains("Mâm: gà"));
        assert!(
            !html.contains("href=\"javascript:"),
            "liên kết nguồn chỉ nhận http(s)"
        );
        assert!(html.contains("href=\"https://x.vn/a\""));
        assert!(html.contains("Xem ngày hợp ở Chọn ngày"));
        assert!(!html.contains(" style="));
    }
}
