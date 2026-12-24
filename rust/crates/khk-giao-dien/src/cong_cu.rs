//! Công cụ khác (`/cong-cu`, bản D2): mọi môn của `GET /api/mon` không có trang riêng. Mỗi công cụ một
//! thẻ chọn (Lục Hào, Mai Hoa, Tam Thức, Lịch tiết khí, thẻ cổ thư), biểu mẫu dựng từ bảng khai báo
//! và mô tả của `/api/mon`, thẻ hướng dẫn riêng; kết quả hiện ở cột bên phải. Các môn đã có trang
//! riêng (Tử Vi, Bát Tự, Sổ vận mệnh, Trạch Nhật) có liên kết ở cuối trang.
//!
//! Kết quả: Lục Hào và Mai Hoa dùng [`crate::que`]; Tam Thức dùng [`crate::tam_thuc`]; Lịch tiết khí
//! và thẻ cổ thư ở đây.

use serde_json::Value;

use crate::bieu_mau::{
    Kieu, MUI_GIO, MacDinh, Truong, bieu_mau, canh_bao, json_tho, mang, s, tom_tat,
};
use crate::giai_nghia::{self, GiaiNghia};
use crate::hoi::{TRUONG_LUC_HAO, TRUONG_MAI_HOA, nut_dong_xu, tim_mon};
use crate::html::Html;
use crate::huong_dan::han;
use crate::khung::{self, BoiCanh, Man, bieu_tuong};
use crate::tu_dien::{doc_han, loi_thuong};

/// Ô của Tam Thức (như `FORMS["tam-thuc"]`).
const TRUONG_TAM_THUC: [Truong; 4] = [
    Truong::moi(
        "system",
        "Thức",
        Kieu::Chon(&[
            ("qimen", "Kỳ Môn Độn Giáp"),
            ("taiyi", "Thái Ất (tuế kế)"),
            ("qizheng", "Thất Chính Tứ Dư"),
        ]),
    ),
    Truong::moi("time", "Thời điểm (Kỳ Môn, Thất Chính)", Kieu::ThoiGian).mac_dinh(MacDinh::BayGio),
    Truong::moi("year", "Năm (Thái Ất)", Kieu::So("", "", "1"))
        .gia_tri("")
        .mac_dinh(MacDinh::NamNay),
    MUI_GIO,
];

/// Ô của Lịch tiết khí (như `FORMS["lich"]`).
const TRUONG_LICH: [Truong; 6] = [
    Truong::moi(
        "action",
        "Tra",
        Kieu::Chon(&[
            ("pillars", "Tứ trụ của một thời điểm"),
            ("terms", "24 tiết khí của một năm"),
            ("dayun_jie", "Số ngày tới tiết (khởi đại vận)"),
        ]),
    ),
    Truong::moi("birth_time", "Thời điểm", Kieu::ThoiGian).goi_y("cho tứ trụ, khởi đại vận"),
    Truong::moi(
        "sex",
        "Giới tính",
        Kieu::Chon(&[
            ("", "(cho khởi đại vận)"),
            ("male", "Nam"),
            ("female", "Nữ"),
        ]),
    ),
    Truong::moi("year", "Năm", Kieu::So("", "", "1")).goi_y("cho 24 tiết khí"),
    Truong::moi(
        "late_zi_rule",
        "Sinh 23:00–23:59 thì",
        Kieu::Chon(&[
            ("", "(chọn)"),
            ("next_day", "tính sang ngày hôm sau"),
            ("same_day", "giữ ngày cũ"),
        ]),
    )
    .khi_23(),
    MUI_GIO,
];

/// Một công cụ: mã (cũng là tên đoạn `/phan/<mã>` và khóa môn), tên tab, mô tả của môn.
struct Cu {
    ma: &'static str,
    tab: &'static str,
    huong: &'static GiaiNghia,
}

const CU: [Cu; 5] = [
    Cu {
        ma: "luc-hao",
        tab: "Lục Hào",
        huong: &giai_nghia::LUC_HAO,
    },
    Cu {
        ma: "mai-hoa",
        tab: "Mai Hoa",
        huong: &giai_nghia::MAI_HOA,
    },
    Cu {
        ma: "tam-thuc",
        tab: "Tam Thức",
        huong: &giai_nghia::TAM_THUC,
    },
    Cu {
        ma: "lich",
        tab: "Lịch tiết khí",
        huong: &giai_nghia::LICH_TIET_KHI,
    },
    Cu {
        ma: "the-co-thu",
        tab: "Thẻ cổ thư",
        huong: &giai_nghia::THE_CO_THU,
    },
];

/// Môn có trang riêng: (khóa môn, trang đích).
const CO_TRANG: [(&str, Man); 4] = [
    ("tu-vi", Man::LaSo),
    ("bat-tu", Man::LaSo),
    ("van-menh", Man::LaSo),
    ("trach-nhat", Man::ChonNgay),
];

/// Dữ liệu của trang.
#[derive(Debug, Clone, Copy)]
pub struct DauVao<'a> {
    /// Danh sách môn của `GET /api/mon` (`key`, `ten`, `mo_ta`, `vi_du`).
    pub mon: &'a [Value],
    /// Khóa của thẻ cổ thư: (môn, khóa chữ Hán), đã bỏ trùng.
    pub khoa_the: &'a [(String, String)],
}

fn nhan_mon(m: Option<&Value>, mac_dinh: &'static str) -> String {
    m.map_or_else(|| mac_dinh.to_owned(), |m| s(m, "ten").to_owned())
}

/// Nút chọn khóa của thẻ cổ thư: danh sách chọn theo môn, tên Hán Việt kèm chữ Hán.
fn chon_khoa(h: &mut Html, khoa: &[(String, String)]) {
    h.the("label", &[("class", "bm-o bat-buoc")], |h| {
        h.the_chu("span", &[("class", "bm-nhan")], "Tra theo");
        h.the(
            "select",
            &[("name", "key"), ("required", "required")],
            |h| {
                for (mon, ten_mon) in [("tu_vi", "Tử Vi (sao)"), ("bat_tu", "Bát Tự")] {
                    h.the("optgroup", &[("label", ten_mon)], |h| {
                        for (_, k) in khoa.iter().filter(|(m, _)| m == mon) {
                            h.the_chu("option", &[("value", k)], &format!("{} · {k}", doc_han(k)));
                        }
                    });
                }
            },
        );
        h.the_chu(
            "small",
            &[("class", "mu")],
            "chữ Hán là khóa tra trong sổ thẻ",
        );
    });
}

fn bang_the_co_thu(h: &mut Html, bc: &BoiCanh<'_>, khoa: &[(String, String)]) {
    let action = bc.lien_ket("phan/the-co-thu");
    h.the(
        "form",
        &[
            ("class", "bm"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", "the-co-thu"),
            ("data-dich", "#kq-the-co-thu"),
            ("autocomplete", "off"),
        ],
        |h| {
            chon_khoa(h, khoa);
            h.the("div", &[("class", "bm-nut")], |h| {
                h.the_chu("button", &[("type", "submit"), ("class", "nut")], "Tra");
            });
        },
    );
}

fn tab_cu(h: &mut Html, ma_dang_mo: &str) {
    h.the(
        "div",
        &[
            ("class", "sub"),
            ("role", "group"),
            ("aria-label", "Công cụ"),
            ("data-tabs", "cc"),
        ],
        |h| {
            for c in &CU {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("data-tab", c.ma),
                        (
                            "aria-pressed",
                            if c.ma == ma_dang_mo { "true" } else { "false" },
                        ),
                    ],
                    c.tab,
                );
            }
        },
    );
}

fn bang_cu(h: &mut Html, bc: &BoiCanh<'_>, d: &DauVao<'_>, c: &Cu) {
    let mon = tim_mon(d.mon, if c.ma == "the-co-thu" { "" } else { c.ma });
    let mo_ta = match c.ma {
        "the-co-thu" => "Câu nguyên văn trong sách cổ ứng với một sao Tử Vi hoặc một tên của Bát Tự, kèm bản dịch và chỗ trích.".to_owned(),
        _ => mon
            .and_then(|m| loi_thuong(s(m, "ten")))
            .map_or_else(|| mon.map_or(String::new(), |m| s(m, "mo_ta").to_owned()), str::to_owned),
    };
    let ten = if c.ma == "the-co-thu" {
        "Thẻ cổ thư".to_owned()
    } else {
        nhan_mon(mon, c.tab)
    };
    let dich = format!("#kq-{}", c.ma);
    let vi_du = mon.and_then(|m| m.get("vi_du"));
    h.the("div", &[("class", "hq-cot"), ("data-bang", c.ma)], |h| {
        giai_nghia::the(h, c.huong);
        h.the(
            "section",
            &[("class", "wg hq-bang"), ("aria-label", c.tab)],
            |h| {
                h.the_chu("h2", &[("class", "cc-ten")], &ten);
                h.the_chu("p", &[("class", "mu hq-dan")], &mo_ta);
                match c.ma {
                    "luc-hao" => bieu_mau(h, bc, c.ma, &dich, &TRUONG_LUC_HAO, vi_du, nut_dong_xu),
                    "mai-hoa" => bieu_mau(h, bc, c.ma, &dich, &TRUONG_MAI_HOA, vi_du, |_| {}),
                    "tam-thuc" => bieu_mau(h, bc, c.ma, &dich, &TRUONG_TAM_THUC, vi_du, |_| {}),
                    "lich" => bieu_mau(h, bc, c.ma, &dich, &TRUONG_LICH, vi_du, |_| {}),
                    _ => bang_the_co_thu(h, bc, d.khoa_the),
                }
            },
        );
    });
}

/// Các môn đã có trang riêng.
fn trang_rieng(h: &mut Html, bc: &BoiCanh<'_>, mon: &[Value]) {
    h.the(
        "section",
        &[("class", "cc-rieng"), ("aria-labelledby", "cc-rieng-t")],
        |h| {
            h.the_chu("h2", &[("id", "cc-rieng-t")], "Môn đã có trang riêng");
            h.the("ul", &[("class", "cc-rieng-ds")], |h| {
                for (key, man) in CO_TRANG {
                    let Some(m) = tim_mon(mon, key) else { continue };
                    let href = bc.lien_ket(man.duong_dan());
                    h.the("li", &[], |h| {
                        h.the("a", &[("class", "wg cc-the"), ("href", &href)], |h| {
                            bieu_tuong(h, man.bieu_tuong());
                            h.the("span", &[], |h| {
                                h.the_chu("strong", &[], s(m, "ten"));
                                h.the_chu(
                                    "small",
                                    &[("class", "mu")],
                                    loi_thuong(s(m, "ten")).unwrap_or_else(|| s(m, "mo_ta")),
                                );
                            });
                            h.the_chu("em", &[], man.ten());
                        });
                    });
                }
            });
        },
    );
}

/// Nội dung `<main>`. `tab` là công cụ đang mở; `ket_qua` là đoạn HTML của một lần gửi không có
/// JavaScript (chèn vào chỗ kết quả của công cụ `tab`).
pub fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, d: &DauVao<'_>, tab: &str, ket_qua: Option<&str>) {
    let tab = CU.iter().find(|c| c.ma == tab).map_or("luc-hao", |c| c.ma);
    h.the(
        "section",
        &[("class", "scr hq cc"), ("aria-labelledby", "h-man"), ("data-man", "cong-cu")],
        |h| {
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], "Công cụ khác");
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Các công cụ chuyên sâu cho người đã quen. Người mới nên dùng Lá số, Chọn ngày hoặc Lịch. Bấm Điền ví dụ để xem thử với số liệu mẫu.",
                );
            });
            tab_cu(h, tab);
            for c in &CU {
                h.the(
                    "div",
                    &[("class", "hq-wrap"), ("data-cu", c.ma)],
                    |h| {
                        bang_cu(h, bc, d, c);
                        let id = format!("kq-{}", c.ma);
                        h.the(
                            "div",
                            &[("id", &id), ("class", "ket-qua hq-kq")],
                            |h| {
                                if c.ma == tab && let Some(html) = ket_qua {
                                    h.chen_html_khong_thoat(html);
                                } else {
                                    crate::bieu_mau::kq_cho(
                                        h,
                                        "i-congcu",
                                        &[
                                            "Chọn công cụ ở hàng trên.",
                                            "Điền ô bên trái rồi bấm Tính.",
                                            "Chạm chữ có gạch chấm trong kết quả để xem nghĩa.",
                                        ],
                                    );
                                }
                            },
                        );
                    },
                );
            }
            trang_rieng(h, bc, d.mon);
        },
    );
}

/// Dựng cả trang Công cụ khác.
pub fn trang(bc: &BoiCanh<'_>, d: &DauVao<'_>, tab: &str, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::CongCu, |h| noi_dung(h, bc, d, tab, ket_qua))
}

/// Kết quả của `POST /api/lich` (tiết khí).
pub fn lich(r: &Value) -> String {
    let mut h = Html::new();
    h.the(
        "div",
        &[("class", "kq kq-lich"), ("data-kq", "lich")],
        |h| {
            let mut co_hinh = false;
            if r.get("pillars").is_some_and(Value::is_object) {
                co_hinh = true;
                h.the("p", &[("class", "wg kq-tt")], |h| {
                    for (i, k) in ["year", "month", "day", "hour"].iter().enumerate() {
                        if i > 0 {
                            h.chu(" · ");
                        }
                        let p = &r["pillars"][*k];
                        han(h, s(p, "han"));
                        h.chu(&format!(" {}", s(p, "vi")));
                    }
                });
            } else if !mang(r, "terms").is_empty() {
                co_hinh = true;
                h.the("div", &[("class", "wg")], |h| {
                    h.the("table", &[("class", "cc-bang")], |h| {
                        h.the("tbody", &[], |h| {
                            for t in mang(r, "terms") {
                                h.the("tr", &[], |h| {
                                    h.the("td", &[], |h| han(h, s(t, "han")));
                                    h.the_chu("td", &[], s(t, "vi"));
                                    h.the_chu("td", &[], s(t, "local"));
                                });
                            }
                        });
                    });
                });
            } else if r.get("relevant_jie").is_some() {
                let huong = if s(r, "direction") == "FORWARD" {
                    "thuận"
                } else {
                    "nghịch"
                };
                let ngay = r
                    .get("days_to_relevant_jie")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                tom_tat(
                    h,
                    &format!(
                        "Đại vận đi {huong}; còn {} ngày tới tiết {} ({}).",
                        format!("{ngay:.1}").replace('.', ","),
                        s(&r["relevant_jie"], "vi"),
                        s(&r["relevant_jie"], "local")
                    ),
                );
            }
            canh_bao(h, r);
            json_tho(h, r, !co_hinh);
        },
    );
    h.xong()
}

/// Kết quả tra thẻ cổ thư: `{"translation": {...}, "cards": [...]}`.
pub fn the_co_thu(r: &Value) -> String {
    let the = mang(r, "cards");
    let mut h = Html::new();
    h.the(
        "div",
        &[("class", "kq kq-the"), ("data-kq", "the-co-thu")],
        |h| {
            if the.is_empty() {
                h.the_chu(
                    "p",
                    &[("class", "wg kq-tt")],
                    "Không có thẻ nào cho khóa này.",
                );
            }
            for c in the {
                h.the("article", &[("class", "wg the-co")], |h| {
                    h.the("blockquote", &[("class", "hd-trich")], |h| {
                        h.the_chu("span", &[("lang", "zh-Hant")], s(c, "quote"));
                    });
                    h.the_chu("p", &[], s(c, "vi"));
                    h.the("small", &[("class", "mu")], |h| {
                        h.chu(&format!("{} · {}", s(c, "page"), s(c, "locator")));
                    });
                });
            }
            let ghi = s(&r["translation"], "note");
            if !ghi.is_empty() {
                h.the_chu("p", &[("class", "mu kq-tt-nho")], ghi);
            }
        },
    );
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::{DauVao, lich, the_co_thu, trang};
    use crate::khung::BoiCanh;
    use serde_json::json;

    fn mon() -> Vec<serde_json::Value> {
        [
            "tu-vi",
            "bat-tu",
            "lich",
            "luc-hao",
            "mai-hoa",
            "trach-nhat",
            "tam-thuc",
            "van-menh",
        ]
        .iter()
        .map(|k| json!({"key": k, "ten": format!("Môn {k}"), "mo_ta": "mô tả", "vi_du": {"x": 1}}))
        .collect()
    }

    #[test]
    fn du_cong_cu_va_lien_ket() {
        let khoa = vec![("tu_vi".to_owned(), "紫微".to_owned())];
        let m = mon();
        let d = DauVao {
            mon: &m,
            khoa_the: &khoa,
        };
        let html = trang(
            &BoiCanh::new("/khk", &[("x", "y")]),
            &d,
            "tam-thuc",
            Some("<i>kq</i>"),
        );
        for p in ["luc-hao", "mai-hoa", "tam-thuc", "lich", "the-co-thu"] {
            assert!(html.contains(&format!("action=\"/khk/phan/{p}\"")), "{p}");
            assert!(html.contains(&format!("id=\"kq-{p}\"")), "{p}");
        }
        assert!(html.contains("href=\"/khk/la-so\"") && html.contains("href=\"/khk/chon-ngay\""));
        assert!(html.contains("<i>kq</i>"));
        assert!(html.contains("Tử Vi · 紫微") || html.contains("Tử Vi"));
        assert!(!html.contains(" style="));
    }

    #[test]
    fn ket_qua_thoat_chu() {
        let s = lich(&json!({"terms": [{"han": "小寒", "vi": "<b>", "local": "x"}]}));
        assert!(s.contains("&lt;b&gt;") && !s.contains("<b>"));
        let s = the_co_thu(
            &json!({"cards": [{"quote": "<q>", "vi": "<v>", "page": "p", "locator": "l"}],
            "translation": {"note": "<n>"}}),
        );
        assert!(s.contains("&lt;q&gt;") && s.contains("&lt;v&gt;") && s.contains("&lt;n&gt;"));
    }
}
