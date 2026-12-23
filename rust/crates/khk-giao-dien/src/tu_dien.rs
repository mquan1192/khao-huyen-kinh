//! Từ điển (`/tu-dien`, bản D2): toàn bộ thuật ngữ dựng sẵn ở máy chủ (nhóm, lời thường, lời sách,
//! nguồn) và bảng chữ Hán (âm Hán Việt, nghĩa). Ô tìm (không phân biệt dấu), nút lọc nhóm và bộ đếm do
//! `tu-dien.js` lo; không có JavaScript thì cả danh sách vẫn đọc được.
//!
//! Dữ liệu: `web/giao-dien/du-lieu/tu-dien.json` và `chu-han.json`, sinh từ giao diện cũ bằng
//! `khk-cong-cu -- sinh`; `tim-loi-thuong.json` (viết tay) gắn lời thường người dùng
//! hay gõ vào từng thuật ngữ, ra thuộc tính `data-k` để ô tìm khớp được.

use std::sync::OnceLock;

use serde_json::Value;

use crate::giai_nghia;
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man, bieu_tuong};

const TU_DIEN: &str = include_str!("../../../../web/giao-dien/du-lieu/tu-dien.json");
const CHU_HAN: &str = include_str!("../../../../web/giao-dien/du-lieu/chu-han.json");
const LOI_THUONG_TIM: &str = include_str!("../../../../web/giao-dien/du-lieu/tim-loi-thuong.json");

/// Dữ liệu từ điển đã đọc (một lần).
fn du_lieu_tu_dien() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(TU_DIEN).unwrap_or(Value::Null))
}

fn du_lieu_chu_han() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(CHU_HAN).unwrap_or(Value::Null))
}

fn du_lieu_tim() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(LOI_THUONG_TIM).unwrap_or(Value::Null))
}

/// Lời thường để tìm của một thuật ngữ (theo tên đúng cột 2), nối bằng ` | `; rỗng nếu chưa có.
fn loi_tim(ten: &str) -> String {
    du_lieu_tim()["muc"][ten]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Một mục thuật ngữ: [nhóm, tên, lời thường, lời sách, nguồn, [tên khác]].
fn muc() -> &'static [Value] {
    du_lieu_tu_dien()["muc"]
        .as_array()
        .map_or(&[], Vec::as_slice)
}

fn cot(m: &Value, i: usize) -> &str {
    m.get(i).and_then(Value::as_str).unwrap_or_default()
}

/// Tên thuật ngữ đã bỏ phần phân biệt trong ngoặc cuối (`Thần (sao)` → `Thần`).
pub(crate) fn ten_gon(ten: &str) -> &str {
    for hau in [" (sao)", " (Bát Tự)", " (thần)"] {
        if let Some(t) = ten.strip_suffix(hau) {
            return t;
        }
    }
    ten
}

/// Lời thường của một thuật ngữ (tên hoặc tên khác, không phân biệt hoa thường).
pub(crate) fn loi_thuong(ten: &str) -> Option<&'static str> {
    let k = ten.to_lowercase();
    muc().iter().find_map(|m| {
        let khop = cot(m, 1).to_lowercase() == k
            || m.get(5).and_then(Value::as_array).is_some_and(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .any(|x| x.to_lowercase() == k)
            });
        khop.then(|| cot(m, 2))
    })
}

/// Âm Hán Việt của một chuỗi chữ Hán (`紫微` → `Tử Vi`); chữ chưa có trong bảng giữ nguyên.
pub(crate) fn doc_han(chu: &str) -> String {
    chu.chars()
        .map(|c| {
            du_lieu_chu_han()["chu"][c.to_string().as_str()]
                .get(0)
                .and_then(Value::as_str)
                .map_or_else(|| c.to_string(), str::to_owned)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Mọi tên (và tên khác) thuật ngữ, viết thường: để kiểm `data-t` của các trang có trong từ điển.
pub fn mo_ta_ten() -> Vec<String> {
    let mut v = Vec::new();
    for m in muc() {
        v.push(cot(m, 1).to_lowercase());
        for a in m.get(5).and_then(Value::as_array).into_iter().flatten() {
            if let Some(x) = a.as_str() {
                v.push(x.to_lowercase());
            }
        }
    }
    v
}

/// Các nhóm theo thứ tự xuất hiện, kèm số mục.
fn nhom() -> Vec<(&'static str, usize)> {
    let mut v: Vec<(&str, usize)> = Vec::new();
    for m in muc() {
        let g = cot(m, 0);
        match v.iter_mut().find(|(t, _)| *t == g) {
            Some((_, so)) => *so += 1,
            None => v.push((g, 1)),
        }
    }
    v
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "cờ hiển thị riêng lẻ, gọi ở vài chỗ"
)]
fn nut_loc(h: &mut Html, ma: &str, ten: &str, so: usize, bam: bool) {
    h.the(
        "button",
        &[
            ("type", "button"),
            ("class", "chip"),
            ("data-g", ma),
            ("aria-pressed", if bam { "true" } else { "false" }),
        ],
        |h| {
            h.chu(ten);
            h.the_chu("small", &[], &so.to_string());
        },
    );
}

fn muc_html(h: &mut Html, m: &Value) {
    let (nhom_m, ten, thuong, sach, nguon) =
        (cot(m, 0), cot(m, 1), cot(m, 2), cot(m, 3), cot(m, 4));
    let khac: Vec<&str> = m
        .get(5)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let khac = khac.join(" | ");
    let mut tt: Vec<(&'static str, &str)> = vec![("class", "muc"), ("data-g", nhom_m)];
    if !khac.is_empty() {
        tt.push(("data-a", &khac));
    }
    let tim = loi_tim(ten);
    if !tim.is_empty() {
        tt.push(("data-k", &tim));
    }
    h.the("details", &tt, |h| {
        h.the("summary", &[], |h| {
            h.the_chu("b", &[], ten_gon(ten));
            h.the_chu("span", &[("class", "muc-g")], nhom_m);
        });
        h.the_chu("p", &[], thuong);
        let nho = if thuong == sach {
            format!("Nguồn: {nguon}")
        } else {
            format!("Chi tiết: {sach} · Nguồn: {nguon}")
        };
        h.the_chu("small", &[], &nho);
    });
}

/// Số chữ Hán trong bảng.
fn so_chu_han() -> usize {
    du_lieu_chu_han()["nhom"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|g| {
            g.get(1)
                .and_then(Value::as_str)
                .map_or(0, |s| s.chars().count())
        })
        .sum()
}

fn bang_chu_han(h: &mut Html) {
    let d = du_lieu_chu_han();
    h.the(
        "section",
        &[
            ("class", "wg td-han"),
            ("id", "td-han"),
            ("aria-labelledby", "td-han-t"),
        ],
        |h| {
            h.the("div", &[("class", "td-han-dau")], |h| {
                h.the_chu("h2", &[("id", "td-han-t")], "Chữ Hán");
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    &format!("{} chữ", so_chu_han()),
                );
            });
            h.the_chu(
            "p",
            &[("class", "mu td-han-ghi")],
            "Chạm vào một chữ để xem âm Hán Việt và nghĩa. Chỉ giải nghĩa chữ, không luận tốt xấu.",
        );
            for g in d["nhom"].as_array().into_iter().flatten() {
                let (ten, chu) = (cot(g, 0), cot(g, 1));
                h.the("div", &[("class", "td-nhom")], |h| {
                    h.the_chu("h3", &[], ten);
                    h.the("div", &[("class", "td-luoi")], |h| {
                        for c in chu.chars() {
                            let k = c.to_string();
                            let tra = &d["chu"][k.as_str()];
                            let (am, nghia) = (cot(tra, 0), cot(tra, 1));
                            let tim = format!("{am} {nghia}");
                            h.the(
                                "button",
                                &[
                                    ("type", "button"),
                                    ("class", "td-o"),
                                    ("data-h", &k),
                                    ("data-s", &tim),
                                ],
                                |h| {
                                    h.the_chu("b", &[("lang", "zh-Hant")], &k);
                                    h.the_chu("small", &[], am);
                                },
                            );
                        }
                    });
                });
            }
        },
    );
}

/// Nội dung `<main>` của Từ điển.
pub fn noi_dung(h: &mut Html) {
    let nhom = nhom();
    let tong = muc().len();
    h.the(
        "section",
        &[("class", "scr td"), ("aria-labelledby", "h-man"), ("data-man", "tu-dien")],
        |h| {
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], "Từ điển");
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Gõ một chữ vào ô tìm, ví dụ Mệnh hoặc Tham Lang. Mỗi mục có lời giải thích ngắn; dòng nhỏ bên dưới là phần chi tiết và tên sách.",
                );
            });
            giai_nghia::the(h, &giai_nghia::TU_DIEN);
            h.the("div", &[("class", "lg td-tim"), ("role", "search")], |h| {
                h.the("span", &[("class", "lg__lens"), ("aria-hidden", "true")], |_| {});
                bieu_tuong(h, "i-tim");
                h.the_rong(
                    "input",
                    &[
                        ("id", "td-q"),
                        ("type", "search"),
                        ("placeholder", "Tìm thuật ngữ hoặc chữ Hán"),
                        ("aria-label", "Tìm thuật ngữ hoặc chữ Hán"),
                        ("autocomplete", "off"),
                        ("enterkeyhint", "search"),
                    ],
                );
            });
            h.the(
                "div",
                &[("class", "td-chip"), ("role", "group"), ("aria-label", "Lọc theo nhóm")],
                |h| {
                    nut_loc(h, "", "Tất cả", tong, true);
                    for (g, so) in &nhom {
                        nut_loc(h, g, g, *so, false);
                    }
                    nut_loc(h, "*han", "Chữ Hán", so_chu_han(), false);
                },
            );
            h.the("div", &[("class", "td-wrap")], |h| {
                h.the("div", &[("class", "td-list")], |h| {
                    h.the_chu(
                        "p",
                        &[
                            ("id", "td-dem"),
                            ("class", "mu td-dem"),
                            ("aria-live", "polite"),
                            ("data-tong", &tong.to_string()),
                            ("data-han", &so_chu_han().to_string()),
                        ],
                        &format!("{tong} thuật ngữ, {} chữ Hán", so_chu_han()),
                    );
                    for m in muc() {
                        muc_html(h, m);
                    }
                    h.the_chu(
                        "p",
                        &[("id", "td-rong"), ("class", "mu td-rong"), ("hidden", "hidden")],
                        "Không có mục nào khớp. Thử gõ ngắn hơn hoặc bỏ dấu.",
                    );
                });
                bang_chu_han(h);
            });
        },
    );
}

/// Dựng cả trang Từ điển.
pub fn trang(bc: &BoiCanh<'_>) -> String {
    khung::trang(bc, Man::TuDien, noi_dung)
}

#[cfg(test)]
mod tests {
    use super::{du_lieu_tim, loi_thuong, mo_ta_ten, muc, nhom, so_chu_han, ten_gon, trang};
    use crate::khung::BoiCanh;

    #[test]
    fn day_du_muc_va_chu_han() {
        assert!(muc().len() > 300);
        assert!(so_chu_han() > 300);
        assert_eq!(nhom().iter().map(|(_, n)| n).sum::<usize>(), muc().len());
        let html = trang(&BoiCanh::new("/khk/", &[("x", "y")]));
        assert_eq!(html.matches("class=\"muc\"").count(), muc().len());
        assert!(html.contains("data-h=\"甲\""));
        assert!(html.contains("Tham Lang"));
        assert!(html.contains("href=\"/khk/tu-dien\""));
        assert!(!html.contains(" style="));
        assert_eq!(ten_gon("Thái Âm (thần)"), "Thái Âm");
        assert!(loi_thuong("quẻ hỗ").is_some());
        assert!(mo_ta_ten().contains(&"hỗ".to_owned()));
    }

    #[test]
    fn loi_thuong_tim_tro_dung_thuat_ngu() {
        let bang = du_lieu_tim()["muc"]
            .as_object()
            .expect("tim-loi-thuong.json: muc");
        assert!(bang.len() >= 100);
        for (ten, cum) in bang {
            assert!(
                muc().iter().any(|m| super::cot(m, 1) == ten),
                "tim-loi-thuong.json: không có thuật ngữ {ten}"
            );
            let cum = cum.as_array().expect("danh sách cụm");
            assert!(!cum.is_empty(), "{ten}: chưa có cụm nào");
            for c in cum {
                let c = c.as_str().expect("cụm là chuỗi");
                assert!(
                    !c.trim().is_empty() && !c.contains('|'),
                    "{ten}: cụm sai {c:?}"
                );
            }
        }
        let html = trang(&BoiCanh::new("", &[("x", "y")]));
        assert!(html.contains("data-k=\"tiền bạc | tiền tài"));
        assert_eq!(html.matches(" data-k=").count(), bang.len());
    }

    #[test]
    fn so_dong_phan_nhom_bang_so_chu() {
        let html = trang(&BoiCanh::new("", &[("x", "y")]));
        assert_eq!(html.matches("class=\"td-o\"").count(), so_chu_han());
    }
}
