//! Về `QMystic` (`/ve`, bản D2): giới thiệu, cách dùng, con số của sổ đọc sách, cách làm, toàn bộ thư tịch
//! chia theo môn (lọc bằng nút, `ve.js`) và các nhóm nguồn khác, liên kết GitHub nhỏ ở cuối.
//!
//! Dữ liệu: `web/giao-dien/du-lieu/nguon.json` (sinh từ sổ nguồn `du-lieu/so-nguon/`
//! bằng `khk-cong-cu -- sinh`). Không gõ tay nguồn ở đây.

use std::sync::OnceLock;

use serde_json::Value;

use crate::bieu_mau::{mang, n, s};
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man};

const NGUON: &str = include_str!("../../../../web/giao-dien/du-lieu/nguon.json");
const GITHUB: &str = "https://github.com/mquan1192/khao-huyen-kinh";

fn nguon() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(NGUON).unwrap_or(Value::Null))
}

/// Cách làm: (hình, chữ Hán hiện khi rê chuột, tiêu đề, lời).
const CACH_LAM: [(&str, &str, &str, &str); 5] = [
    (
        "sach",
        "源",
        "Theo sách cổ",
        "Phép tính lấy từ nguyên văn, ghi rõ sách nào, quyển nào.",
    ),
    (
        "doc",
        "讀",
        "Đọc bản gốc",
        "Chép câu nguyên văn, so lại từng chữ với bản gốc. Sách nào chưa đọc thì ghi rõ là chưa.",
    ),
    (
        "kiem",
        "校",
        "Kiểm chéo",
        "So nhiều sách với nhau, theo cách đa số sách cùng chép.",
    ),
    (
        "tach",
        "異",
        "Ghi chỗ khác nhau",
        "Sách chép khác nhau thì nêu cả hai và nói QMystic theo bên nào.",
    ),
    (
        "khien",
        "慎",
        "Không phán",
        "Chỉ lập bảng và giải nghĩa từng chữ. Không đoán tương lai.",
    ),
];

/// Cách dùng (từ thẻ "Cách dùng" của trang chủ cũ).
const CACH_DUNG: [&str; 5] = [
    "Mở Lá số, gõ ngày giờ sinh, rồi bấm nút Xem lá số.",
    "Phía trên lá số có phần Cách đọc, và nút chỉ từng bước ngay trên lá số.",
    "Chạm vào chữ có gạch chấm để xem nghĩa. Mọi thuật ngữ đều có trong Từ điển.",
    "Chữ nhỏ quá thì mở nút tròn ở góc trên, chọn cỡ chữ Lớn.",
    "Ngày sinh đã nhập chỉ được nhớ trên máy này.",
];

fn ban(k: &str) -> &'static str {
    match k {
        "mot_phan" => "Bản chép mới có một phần",
        "chua_lay_duoc" => "Biết nơi lưu, chưa lấy được",
        "chua_tim_duoc" => "Chưa tìm được bản công khai",
        _ => "",
    }
}

fn noi(k: &str) -> &'static str {
    match k {
        "ws" => "Wikisource",
        "wp" => "Wikipedia",
        _ => "Trang gốc",
    }
}

fn cach_doc(k: &str) -> &'static str {
    match k {
        "toan_bo" => "Đã đọc",
        "doan" => "Đọc đoạn liên quan",
        "tay" => "Đọc phần dùng tới",
        _ => "",
    }
}

fn lop(k: &str) -> &'static str {
    match k {
        "trich" => "Đang trích",
        "so" => "Trong sổ nguồn",
        _ => "",
    }
}

/// Số nguyên kiểu Việt (`6.227.876`).
pub(crate) fn so_vn(v: i64) -> String {
    let t = v.abs().to_string();
    let mut ra = String::new();
    for (i, c) in t.chars().enumerate() {
        if i > 0 && (t.len() - i).is_multiple_of(3) {
            ra.push('.');
        }
        ra.push(c);
    }
    if v < 0 { format!("-{ra}") } else { ra }
}

/// Số thập phân kiểu Việt, tối đa `so_le` chữ số, bỏ số 0 thừa (`6,2`).
fn thap_phan(v: f64, so_le: usize) -> String {
    let t = format!("{v:.so_le$}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    t.replace('.', ",")
}

/// `2026-12-12` → `12/12/2026`.
fn ngay_vn(s: &str) -> String {
    let mut p: Vec<&str> = s.split('-').collect();
    p.reverse();
    p.join("/")
}

fn bieu_tuong_cach(h: &mut Html, ma: &str) {
    let d = match ma {
        "sach" => {
            "M12 6.5C10 5 7 4.5 3.5 5v13c3.5-.5 6.5 0 8.5 1.5 2-1.5 5-2 8.5-1.5V5c-3.5-.5-6.5 0-8.5 1.5zM12 6.5v13"
        }
        "doc" => {
            "M2.5 12s3.5-6.5 9.5-6.5S21.5 12 21.5 12s-3.5 6.5-9.5 6.5S2.5 12 2.5 12zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z"
        }
        "kiem" => "M3.5 12.5l4 4 7-8M10 16.5l1 1 9.5-11",
        "tach" => "M6 3.5v6a4 4 0 0 0 4 4h4a4 4 0 0 1 4 4v3M6 9.5V3.5M16 17.5l2 3 2-3",
        _ => {
            "M12 3.5l7.5 3v5.5c0 4.5-3.2 7.7-7.5 9-4.3-1.3-7.5-4.5-7.5-9V6.5zM9 12l2.2 2.2L15.5 10"
        }
    };
    h.the(
        "svg",
        &[
            ("class", "ic"),
            ("viewBox", "0 0 24 24"),
            ("aria-hidden", "true"),
            ("focusable", "false"),
        ],
        |h| {
            h.the("path", &[("d", d)], |_| {});
        },
    );
}

fn thong_so(h: &mut Html, so: &str, nhan: &str, phu: &str) {
    h.the("div", &[("class", "wg ve-stat")], |h| {
        h.the_chu("b", &[], so);
        h.the_chu("span", &[], nhan);
        if !phu.is_empty() {
            h.the_chu("small", &[("class", "mu")], phu);
        }
    });
}

/// Một dòng sách của thư tịch.
fn dong_sach(h: &mut Html, b: &Value) {
    let (lop_b, ma_ban) = (s(b, "lop"), s(b, "ban"));
    let the = lop(lop_b);
    let url = s(b, "url");
    let nguon_xem = if url.is_empty() {
        ban(ma_ban).to_owned()
    } else if ma_ban == "mot_phan" {
        "Wikisource (một phần)".to_owned()
    } else {
        noi(s(b, "noi")).to_owned()
    };
    let doc = b.get("doc").filter(|d| d.is_object());
    let dat_doc = doc.map_or("", |d| s(d, "cach"));
    let lop_hang = format!("ve-hang lop-{lop_b}");
    let mon = s(b, "mon");
    let doc_tt = if doc.is_some() { "1" } else { "0" };
    h.the(
        "li",
        &[
            ("class", &lop_hang),
            ("data-mon", mon),
            ("data-lop", lop_b),
            ("data-doc", doc_tt),
        ],
        |h| {
            let than = |h: &mut Html| {
                h.the("span", &[("class", "ve-ten")], |h| {
                    h.the_chu(
                        "b",
                        &[("class", "ve-han"), ("lang", "zh-Hant")],
                        s(b, "han"),
                    );
                    h.the_chu("span", &[], s(b, "vi"));
                });
                h.the("small", &[("class", "ve-soan")], |h| {
                    h.chu(s(b, "soan"));
                    if the.is_empty() {
                        h.chu(" · ");
                        nguon_span(h, &nguon_xem, !url.is_empty());
                    }
                    if let Some(d) = doc {
                        let tieu = if s(d, "phan").is_empty() {
                            format!(
                                "{} chữ, {} câu trích",
                                so_vn(n(d, "chu")),
                                so_vn(n(d, "phieu"))
                            )
                        } else {
                            s(d, "phan").to_owned()
                        };
                        let c = format!("ve-doc {dat_doc}");
                        h.the_chu(
                            "span",
                            &[("class", &c), ("title", &tieu)],
                            cach_doc(dat_doc),
                        );
                    }
                });
                if !the.is_empty() {
                    h.the("span", &[("class", "ve-meta")], |h| {
                        let c = format!("ve-the {lop_b}");
                        h.the_chu("span", &[("class", &c)], the);
                        nguon_span(h, &nguon_xem, !url.is_empty());
                    });
                }
            };
            if url.is_empty() {
                h.the("div", &[], than);
            } else {
                h.the(
                    "a",
                    &[
                        ("href", url),
                        ("target", "_blank"),
                        ("rel", "noopener noreferrer"),
                    ],
                    than,
                );
            }
        },
    );
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "cờ hiển thị riêng lẻ, gọi ở vài chỗ"
)]
fn nguon_span(h: &mut Html, chu: &str, co_lien_ket: bool) {
    let lop_s = if co_lien_ket {
        "ve-nguon"
    } else {
        "ve-nguon khong"
    };
    h.the("span", &[("class", lop_s)], |h| {
        h.chu(chu);
        if co_lien_ket {
            h.the_chu("span", &[("aria-hidden", "true")], " ↗");
        }
    });
}

fn thu_tich(h: &mut Html, d: &Value) {
    let sach = mang(d, "sach");
    let mon = mang(d, "mon");
    h.the(
        "section",
        &[("class", "ve-muc"), ("aria-labelledby", "ve-tt")],
        |h| {
            h.the("h2", &[("id", "ve-tt"), ("class", "ve-h2")], |h| {
                h.chu("Thư tịch");
                h.the_chu("small", &[], &format!("{} bộ", sach.len()));
            });
            h.the("p", &[("class", "mu ve-chu")], |h| {
                h.the_chu("span", &[("class", "ve-the trich")], "Đang trích");
                h.chu(" phép tính lấy thẳng từ sách này. ");
                h.the_chu("span", &[("class", "ve-the so")], "Trong sổ nguồn");
                h.chu(" đã ghi sổ. ");
                h.the_chu("span", &[("class", "ve-doc toan_bo")], "Đã đọc");
                h.chu(" đọc hết, chép câu nguyên văn để đối chiếu. ");
                h.the_chu("span", &[("class", "ve-doc")], "Viền đứt");
                h.chu(" mới đọc phần dùng tới. Không có nhãn là chưa đọc.");
            });
            h.the(
                "div",
                &[
                    ("class", "chips ve-loc"),
                    ("role", "group"),
                    ("aria-label", "Lọc sách"),
                ],
                |h| {
                    let dem_trich = sach.iter().filter(|b| s(b, "lop") == "trich").count();
                    let dem_doc = sach
                        .iter()
                        .filter(|b| b.get("doc").is_some_and(Value::is_object))
                        .count();
                    nut(h, "", "Tất cả", sach.len(), true);
                    nut(h, "trich", "Đang trích", dem_trich, false);
                    nut(h, "doc", "Đã đọc", dem_doc, false);
                    for m in mon {
                        let ten = s(m, "ten").split([',', ':']).next().unwrap_or_default();
                        let so = sach.iter().filter(|b| s(b, "mon") == s(m, "key")).count();
                        nut(h, s(m, "key"), ten, so, false);
                    }
                },
            );
            h.the("div", &[("class", "ve-sach"), ("id", "ve-sach")], |h| {
                for m in mon {
                    let cua: Vec<&Value> =
                        sach.iter().filter(|b| s(b, "mon") == s(m, "key")).collect();
                    if cua.is_empty() {
                        continue;
                    }
                    h.the(
                        "section",
                        &[("class", "ve-mon"), ("data-mon", s(m, "key"))],
                        |h| {
                            h.the("h3", &[], |h| {
                                h.chu(s(m, "ten"));
                                h.the_chu("small", &[], &cua.len().to_string());
                            });
                            h.the("ul", &[("class", "ve-ds")], |h| {
                                for b in cua {
                                    dong_sach(h, b);
                                }
                            });
                        },
                    );
                }
            });
        },
    );
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "cờ hiển thị riêng lẻ, gọi ở vài chỗ"
)]
fn nut(h: &mut Html, ma: &str, ten: &str, so: usize, bam: bool) {
    h.the(
        "button",
        &[
            ("type", "button"),
            ("class", "chip"),
            ("data-loc", ma),
            ("aria-pressed", if bam { "true" } else { "false" }),
        ],
        |h| {
            h.chu(ten);
            h.the_chu("small", &[], &so.to_string());
        },
    );
}

fn nhom_khac(h: &mut Html, g: &Value) {
    let muc = mang(g, "muc");
    h.the("section", &[("class", "ve-muc")], |h| {
        h.the("h2", &[("class", "ve-h2")], |h| {
            h.chu(s(g, "ten"));
            h.the_chu("small", &[], &muc.len().to_string());
        });
        if !s(g, "ghi").is_empty() {
            h.the_chu("p", &[("class", "mu ve-chu")], s(g, "ghi"));
        }
        h.the("ul", &[("class", "ve-ds")], |h| {
            for m in muc {
                h.the("li", &[("class", "ve-hang")], |h| {
                    let url = s(m, "url");
                    let than = |h: &mut Html| {
                        h.the("span", &[("class", "ve-ten")], |h| {
                            h.the_chu("b", &[], s(m, "ten"));
                            if !s(m, "phu").is_empty() {
                                h.the_chu("span", &[], s(m, "phu"));
                            }
                        });
                        if !s(m, "ghi").is_empty() {
                            h.the_chu("small", &[("class", "ve-soan")], s(m, "ghi"));
                        }
                        if !url.is_empty() {
                            h.the("span", &[("class", "ve-meta")], |h| {
                                nguon_span(h, "Trang gốc", true);
                            });
                        }
                    };
                    if url.is_empty() {
                        h.the("div", &[], than);
                    } else {
                        h.the(
                            "a",
                            &[
                                ("href", url),
                                ("target", "_blank"),
                                ("rel", "noopener noreferrer"),
                            ],
                            than,
                        );
                    }
                });
            }
        });
    });
}

/// Nội dung `<main>` của Về `QMystic`.
pub fn noi_dung(h: &mut Html) {
    let d = nguon();
    let r = &d["doc"];
    let so_sach = mang(d, "sach").len();
    h.the(
        "section",
        &[("class", "scr ve"), ("aria-labelledby", "h-man"), ("data-man", "ve")],
        |h| {
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], "Về QMystic");
                h.the_chu(
                    "p",
                    &[("class", "mu ve-gt")],
                    "QMystic là tên mới của Khảo Huyền Kinh (KHK). Không ai chứng minh được thuật số đúng hay sai, vì vậy QMystic chọn cách kiểm lại được: mỗi phép tính đều chỉ ra sách nào, quyển nào.",
                );
            });
            h.the("div", &[("class", "ve-so")], |h| {
                thong_so(
                    h,
                    &format!("{}/{so_sach}", n(r, "bo")),
                    "bộ sách đã đọc",
                    &format!(
                        "{} đọc hết · {} một phần · {} chưa đọc",
                        n(r, "toan_bo"),
                        n(r, "mot_phan"),
                        n(r, "chua_doc")
                    ),
                );
                // Sách đọc tay (có `phan`) không có số chữ, số câu trích trong sổ.
                let tay = mang(d, "sach").iter().filter(|b| !s(&b["doc"], "phan").is_empty()).count();
                let chua_tinh = format!("chưa tính {tay} bộ đọc tay");
                let trieu = r.get("chu").and_then(Value::as_f64).unwrap_or(0.0) / 1e6;
                thong_so(h, &format!("{} triệu", thap_phan(trieu, 1)), "chữ Hán đã đọc", &chua_tinh);
                thong_so(h, &so_vn(n(r, "phieu")), "câu trích nguyên văn", &chua_tinh);
                thong_so(h, &n(r, "diem").to_string(), "điểm đối chiếu nhiều sách", "");
            });
            h.the("section", &[("class", "wg ve-cach"), ("aria-label", "Cách làm")], |h| {
                for (hinh, han, tieu, loi) in CACH_LAM {
                    h.the("div", &[("class", "ve-cach-o")], |h| {
                        h.the("span", &[("class", "ve-bt"), ("aria-hidden", "true")], |h| {
                            bieu_tuong_cach(h, hinh);
                            h.the_chu("em", &[("lang", "zh-Hant")], han);
                        });
                        h.the("div", &[], |h| {
                            h.the_chu("strong", &[], tieu);
                            h.the_chu("p", &[("class", "mu")], loi);
                        });
                    });
                }
            });
            h.the("section", &[("class", "wg ve-dung"), ("aria-labelledby", "ve-cd")], |h| {
                h.the_chu("h2", &[("id", "ve-cd"), ("class", "ve-h2")], "Cách dùng");
                h.the("ol", &[], |h| {
                    for b in CACH_DUNG {
                        h.the_chu("li", &[], b);
                    }
                });
            });
            thu_tich(h, d);
            for g in mang(d, "nhom") {
                nhom_khac(h, g);
            }
            h.the_chu(
                "p",
                &[("class", "mu ve-cuoi")],
                &format!(
                    "Sổ đọc sách tính đến ngày {}, {}% câu trích khớp từng chữ với bản gốc. Sổ nguồn kiểm ngày {}. Kết quả chỉ để tham khảo.",
                    ngay_vn(s(r, "ngay")),
                    thap_phan(r.get("ty_le_khop").and_then(Value::as_f64).unwrap_or(0.0) * 100.0, 2),
                    ngay_vn(s(d, "cap_nhat"))
                ),
            );
            h.the("p", &[("class", "ve-cuoi ve-gh")], |h| {
                h.chu("Tra cứu theo sách cổ, để tham khảo.");
                h.the(
                    "a",
                    &[
                        ("class", "ve-github"),
                        ("href", GITHUB),
                        ("target", "_blank"),
                        ("rel", "noopener noreferrer"),
                        ("aria-label", "Mã nguồn trên GitHub (mở thẻ mới)"),
                        ("title", "GitHub"),
                    ],
                    |h| {
                        h.the(
                            "svg",
                            &[("viewBox", "0 0 16 16"), ("width", "16"), ("height", "16"), ("aria-hidden", "true")],
                            |h| {
                                h.the("path", &[("fill", "currentColor"), ("d", "M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38v-1.33c-2.23.48-2.7-1.07-2.7-1.07-.36-.92-.89-1.17-.89-1.17-.73-.5.06-.49.06-.49.8.06 1.23.83 1.23.83.72 1.22 1.87.87 2.33.66.07-.52.28-.87.5-1.07-1.78-.2-3.65-.89-3.65-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82a7.6 7.6 0 0 1 4 0c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48v2.2c0 .21.15.46.55.38A8 8 0 0 0 16 8c0-4.42-3.58-8-8-8Z")], |_| {});
                            },
                        );
                    },
                );
            });
        },
    );
}

/// Dựng cả trang Về `QMystic`.
pub fn trang(bc: &BoiCanh<'_>) -> String {
    khung::trang(bc, Man::Ve, noi_dung)
}

#[cfg(test)]
mod tests {
    use super::{nguon, so_vn, thap_phan, trang};
    use crate::bieu_mau::mang;
    use crate::khung::BoiCanh;

    #[test]
    fn so_kieu_viet() {
        assert_eq!(so_vn(6_227_876), "6.227.876");
        assert_eq!(so_vn(47), "47");
        assert_eq!(thap_phan(6.227_876, 1), "6,2");
        assert_eq!(thap_phan(99.83, 2), "99,83");
        assert_eq!(thap_phan(100.0, 2), "100");
    }

    #[test]
    fn du_sach_va_nhom() {
        let html = trang(&BoiCanh::new("/khk", &[("x", "y")]));
        let d = nguon();
        assert_eq!(mang(d, "sach").len(), 161);
        assert_eq!(html.matches("class=\"ve-hang lop-").count(), 161);
        assert!(html.contains("紫微斗數全書"));
        assert!(html.contains("99,83%"));
        assert!(html.contains("22/12/2026"));
        assert!(html.contains("rel=\"noopener noreferrer\""));
        assert!(html.contains("github.com/mquan1192/khao-huyen-kinh"));
        assert!(!html.contains(" style="));
    }
}
