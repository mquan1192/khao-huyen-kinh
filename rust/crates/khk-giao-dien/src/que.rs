//! Kết quả Mai Hoa và Lục Hào của "Hỏi một việc": hình quẻ chủ và quẻ biến (vạch động màu đỏ), Thể và
//! Dụng, quẻ hỗ; với Lục Hào là bảng sáu hào (lục thần, lục thân, nạp giáp, thế ứng, ghi chú theo tháng
//! ngày gieo), quái thân, dụng thần và phục thần. Bản chữ đầy đủ do máy dựng nằm dưới, gập sẵn.
//!
//! Dữ liệu là JSON của `POST /api/mai-hoa` và `POST /api/luc-hao`; ở đây chỉ trình bày.

use serde_json::Value;

use crate::bieu_mau::{canh_bao, mang, n, noi_chuoi, s};
use crate::html::Html;
use crate::huong_dan::{
    Buoc, LOI_MAI_HOA, LUC_HAO_THU_TU, MAI_HOA_KQ, MAI_HOA_THU_TU, buoc_chi, han, loi_sach,
    the_huong_dan,
};
use crate::khung::thuat_ngu;

/// Hình một quẻ: sáu vạch từ trên xuống (`bits` đếm từ hào sơ, dưới lên), vạch động đỏ; tên Việt và
/// tên Hán (chạm để xem nghĩa).
fn que_hinh(h: &mut Html, ten_vi: &str, ten_han: &str, bits: &[Value], dong: &[i64], nho: &str) {
    h.the("div", &[("class", "que")], |h| {
        h.the("div", &[("class", "que-v"), ("aria-hidden", "true")], |h| {
            for (i, b) in bits.iter().enumerate().rev() {
                let vach_lien = b.as_i64() == Some(1);
                let la_dong = i64::try_from(i + 1).is_ok_and(|v| dong.contains(&v));
                let lop = match (vach_lien, la_dong) {
                    (true, true) => "d dong",
                    (true, false) => "d",
                    (false, true) => "a dong",
                    (false, false) => "a",
                };
                h.the("i", &[("class", lop)], |_| {});
            }
        });
        h.the_chu("b", &[], ten_vi);
        h.the("span", &[("class", "que-han")], |h| han(h, ten_han));
        if !nho.is_empty() {
            h.the_chu("small", &[("class", "mu")], nho);
        }
    });
}

fn mui_ten(h: &mut Html) {
    h.the_chu(
        "span",
        &[("class", "que-mui"), ("aria-hidden", "true")],
        "→",
    );
}

/// Một hàng của bảng tóm tắt: nhãn (có thể là thuật ngữ) và giá trị.
fn hang(h: &mut Html, id: &str, nhan: impl FnOnce(&mut Html), gia_tri: impl FnOnce(&mut Html)) {
    let tt: &[(&'static str, &str)] = if id.is_empty() {
        &[("class", "kq-hang")]
    } else {
        &[("class", "kq-hang"), ("id", id)]
    };
    h.the("div", tt, |h| {
        h.the("dt", &[], nhan);
        h.the("dd", &[], gia_tri);
    });
}

/// Nhãn là một thuật ngữ, theo sau là chữ thường.
fn nhan_tn(ten: &'static str, them: &'static str) -> impl FnOnce(&mut Html) {
    move |h: &mut Html| {
        thuat_ngu(h, ten, ten);
        if !them.is_empty() {
            h.chu(them);
        }
    }
}

fn chu(t: String) -> impl FnOnce(&mut Html) {
    move |h: &mut Html| {
        h.chu(&t);
    }
}

/// Thẻ "Lưu lại để đọc": JavaScript gọi `api/xuat-md` với đúng dữ liệu đã gửi.
fn xuat_md(h: &mut Html, loai: &str, dau_vao: &str) {
    h.the(
        "section",
        &[
            ("class", "wg xuat"),
            ("aria-label", "Lưu kết quả"),
            ("data-xuat", loai),
            ("data-dau-vao", dau_vao),
        ],
        |h| {
            h.the("div", &[("class", "xuat-txt")], |h| {
                h.the_chu("strong", &[], "Lưu lại để đọc");
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    "File Markdown (.md): mở được bằng Obsidian, Typora, VS Code, GitHub.",
                );
            });
            h.the("div", &[("class", "xuat-nut")], |h| {
                h.the_chu(
                    "button",
                    &[("type", "button"), ("class", "nut"), ("data-xuat-tai", "1")],
                    "Tải file .md",
                );
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut phu"),
                        ("data-xuat-chep", "1"),
                    ],
                    "Chép nội dung",
                );
                h.the("label", &[("class", "xuat-opt")], |h| {
                    h.the_rong(
                        "input",
                        &[
                            ("type", "checkbox"),
                            ("checked", "checked"),
                            ("data-xuat-hinh", "1"),
                        ],
                    );
                    h.the_chu("span", &[], "Kèm hình vẽ Mermaid");
                });
            });
            h.the_chu("small", &[("class", "mu xuat-tb"), ("role", "status")], "");
        },
    );
}

/// Bản chữ đầy đủ do máy dựng, gập sẵn (Mai Hoa) hoặc mở sẵn (Lục Hào, bảng chính).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "cờ hiển thị riêng lẻ, gọi ở vài chỗ"
)]
fn ban_chu(h: &mut Html, ban_chu: &str, mo: bool) {
    if ban_chu.is_empty() {
        return;
    }
    let tt: &[(&'static str, &str)] = if mo {
        &[("class", "kq-json"), ("open", "open")]
    } else {
        &[("class", "kq-json")]
    };
    h.the("details", tt, |h| {
        h.the_chu("summary", &[], "Bản chữ đầy đủ");
        h.the_chu("pre", &[], ban_chu);
    });
}

fn thanh_phan(q: &Value) -> String {
    format!("{}, hành {}", s(q, "vi"), s(q, "element_vi"))
}

/// Kết quả Mai Hoa. `ban_chu_dung` là bản chữ của `format=text`, `dau_vao` là JSON đã gửi.
#[expect(clippy::too_many_lines, reason = "một trang kết quả dựng tuần tự")]
pub fn mai_hoa(r: &Value, ban_chu_dung: &str, dau_vao: &str) -> String {
    let (main, changed, body, dung) = (&r["main"], &r["changed"], &r["body"], &r["use"]);
    let so_dong = n(r, "moving_line");
    let rel = &r["relations"];
    let mut h = Html::new();
    h.the(
        "div",
        &[("class", "kq kq-que"), ("data-kq", "mai-hoa")],
        |h| {
            h.the("div", &[("class", "wg que-cap")], |h| {
                que_hinh(
                    h,
                    s(main, "name_vi"),
                    s(main, "name"),
                    mang(main, "bits"),
                    &[so_dong],
                    "Quẻ chủ",
                );
                mui_ten(h);
                que_hinh(
                    h,
                    s(changed, "name_vi"),
                    s(changed, "name"),
                    mang(changed, "bits"),
                    &[],
                    "Quẻ biến",
                );
            });
            h.the("dl", &[("class", "wg kq-dl")], |h| {
                hang(h, "", nhan_tn("Quẻ chủ", ""), chu(s(main, "name_vi").to_owned()));
                hang(h, "", nhan_tn("Quẻ biến", ""), chu(s(changed, "name_vi").to_owned()));
                hang(h, "mh-the", nhan_tn("Thể", " (người hỏi)"), chu(thanh_phan(body)));
                hang(h, "mh-dung", nhan_tn("Dụng", " (việc hỏi)"), chu(thanh_phan(dung)));
                if let Some(u) = rel.get("use") {
                    hang(
                        h,
                        "mh-quan-he",
                        |h| {
                            thuat_ngu(h, "Thể", "Thể");
                            h.chu(" và ");
                            thuat_ngu(h, "Dụng", "Dụng");
                        },
                        chu(format!("Dụng {}", s(u, "relation_vi"))),
                    );
                }
                hang(
                    h,
                    "",
                    nhan_tn("Hào động", ""),
                    chu(format!("vạch thứ {so_dong}, đếm từ dưới lên")),
                );
                hang(h, "mh-ho", nhan_tn("Quẻ hỗ", ""), |h| han(h, s(&r["mutual"], "name")));
                for (khoa, ten) in [
                    ("mutual_upper", "Hỗ trên"),
                    ("mutual_lower", "Hỗ dưới"),
                    ("changed", "Biến"),
                ] {
                    if let Some(x) = rel.get(khoa) {
                        let tri = format!(
                            "{} → {}",
                            s(&x["trigram"], "vi"),
                            s(x, "relation_vi")
                        );
                        hang(h, if khoa == "changed" { "mh-bien" } else { "" }, chu(ten.to_owned()), chu(tri));
                    }
                }
                if let Some(m) = r.get("season") {
                    hang(h, "", chu("Mùa".to_owned()), chu(s(m, "season_vi").to_owned()));
                }
            });
            // Hướng dẫn: cách đọc, thứ tự đọc, lời sách, nút chỉ từng bước.
            the_huong_dan(h, MAI_HOA_KQ, true);
            h.the("details", &[("class", "wg hd")], |h| {
                h.the("summary", &[], |h| {
                    h.the_chu("span", &[("class", "hd-q"), ("aria-hidden", "true")], "?");
                    h.chu(MAI_HOA_THU_TU.0);
                });
                h.the("ol", &[], |h| {
                    for b in MAI_HOA_THU_TU.1 {
                        h.the_chu("li", &[], b);
                    }
                });
                let b = [
                    Buoc::moi(
                        "mh-the mh-dung",
                        format!(
                            "Xem Thể và Dụng trước. Thể là mình: {}. Dụng là việc: {}.",
                            thanh_phan(body),
                            thanh_phan(dung)
                        ),
                        Some(LOI_MAI_HOA[0]),
                    ),
                    Buoc::moi(
                        "mh-quan-he",
                        format!(
                            "Rồi xem hai bên đối với nhau: Dụng {}. Mở Lời sách để xem sách xét từng trường hợp ra sao.",
                            rel.get("use").map_or("", |u| s(u, "relation_vi"))
                        ),
                        Some(LOI_MAI_HOA[1]),
                    ),
                    Buoc::moi(
                        "mh-ho",
                        "Kế đó xem Quẻ hỗ, phần giữa chừng của việc.".to_owned(),
                        Some(LOI_MAI_HOA[0]),
                    ),
                    Buoc::moi(
                        "mh-bien",
                        format!(
                            "Sau cùng xem Quẻ biến, phần kết của việc: {}.",
                            s(changed, "name_vi")
                        ),
                        Some(LOI_MAI_HOA[0]),
                    ),
                ];
                buoc_chi(h, "tb-mai-hoa", "Chỉ từng bước trên quẻ", "Đọc quẻ Mai Hoa theo thứ tự", &b);
                loi_sach(h, &LOI_MAI_HOA);
            });
            ban_chu(h, ban_chu_dung, false);
            canh_bao(h, r);
            xuat_md(h, "mai-hoa", dau_vao);
        },
    );
    h.xong()
}

/// Tên Việt của lục thân (chữ Hán trong JSON).
fn kin_vi(han_kin: &str) -> &str {
    match han_kin {
        "父母" => "Phụ Mẫu",
        "兄弟" => "Huynh Đệ",
        "官鬼" => "Quan Quỷ",
        "妻財" => "Thê Tài",
        "子孫" => "Tử Tôn",
        khac => khac,
    }
}

/// Một dòng hào của bảng Lục Hào.
fn hao_dong(h: &mut Html, l: &Value, dung: &[i64]) {
    let la_dong = l.get("moving") == Some(&Value::Bool(true));
    let la_lien = l.get("yang") == Some(&Value::Bool(true));
    let so = n(l, "line");
    let lop = if la_dong { "lh-h dong" } else { "lh-h" };
    let co_dung = dung.contains(&so);
    let lop = if co_dung {
        format!("{lop} dung-than")
    } else {
        lop.to_owned()
    };
    h.the("li", &[("class", &lop)], |h| {
        h.the("span", &[("class", "lh-vach")], |h| {
            h.the(
                "span",
                &[("class", "que-v"), ("aria-hidden", "true")],
                |h| {
                    let c = match (la_lien, la_dong) {
                        (true, true) => "d dong",
                        (true, false) => "d",
                        (false, true) => "a dong",
                        (false, false) => "a",
                    };
                    h.the("i", &[("class", c)], |_| {});
                },
            );
            h.the_chu("small", &[], &format!("Hào {so}"));
        });
        h.the_chu("span", &[("class", "lh-than")], s(l, "spirit_vi"));
        h.the_chu("span", &[("class", "lh-kin")], s(l, "label_vi"));
        h.the("span", &[("class", "lh-nap")], |h| {
            han(h, &format!("{}{}", s(l, "stem"), s(l, "branch")));
        });
        h.the("span", &[("class", "lh-the")], |h| {
            if l.get("shi") == Some(&Value::Bool(true)) {
                h.the_chu("b", &[("class", "lh-huy lh-huy-the")], "Thế");
            }
            if l.get("ying") == Some(&Value::Bool(true)) {
                h.the_chu("b", &[("class", "lh-huy lh-huy-ung")], "Ứng");
            }
        });
        h.the("span", &[("class", "lh-ghi")], |h| {
            let mut ghi: Vec<String> = mang(&l["time"], "signals_vi")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            if l["time"].get("xunkong") == Some(&Value::Bool(true)) {
                ghi.push("tuần không".to_owned());
            }
            if co_dung {
                ghi.push("dụng thần".to_owned());
            }
            if !ghi.is_empty() {
                h.the_chu("em", &[], &format!("[{}]", ghi.join(", ")));
            }
            if la_dong {
                if let Some(c) = l.get("changes_to") {
                    h.the("span", &[("class", "lh-doi")], |h| {
                        h.chu(&format!(
                            "Động → {} ({}",
                            s(c, "label_vi"),
                            s(c, "relation_vi")
                        ));
                        for t in mang(c, "tags").iter().filter_map(Value::as_str) {
                            h.chu(", ");
                            han(h, t);
                        }
                        h.chu(")");
                    });
                } else {
                    h.chu("Động");
                }
            }
        });
    });
}

/// Kết quả Lục Hào.
#[expect(clippy::too_many_lines, reason = "một trang kết quả dựng tuần tự")]
#[expect(clippy::many_single_char_names, reason = "tên ngắn theo khóa JSON")]
pub fn luc_hao(r: &Value, ban_chu_dung: &str, dau_vao: &str) -> String {
    let (main, changed, t) = (&r["main"], &r["changed"], &r["time"]);
    let dong: Vec<i64> = mang(r, "moving_lines")
        .iter()
        .filter_map(Value::as_i64)
        .collect();
    let ds_dung: Vec<i64> = mang(&r["useful"], "lines")
        .iter()
        .filter_map(Value::as_i64)
        .collect();
    let mut h = Html::new();
    h.the(
        "div",
        &[("class", "kq kq-que"), ("data-kq", "luc-hao")],
        |h| {
            h.the("div", &[("class", "wg que-cap")], |h| {
                que_hinh(
                    h,
                    s(main, "name_vi"),
                    s(main, "name"),
                    mang(main, "bits"),
                    &dong,
                    "Quẻ chủ",
                );
                if changed.is_object() {
                    mui_ten(h);
                    que_hinh(
                        h,
                        s(changed, "name_vi"),
                        s(changed, "name"),
                        mang(changed, "bits"),
                        &[],
                        "Quẻ biến",
                    );
                }
            });
            h.the("p", &[("class", "wg kq-tt")], |h| {
                h.chu(&format!(
                    "Cung {}, {}. ",
                    s(main, "palace_vi"),
                    s(main, "stage_vi")
                ));
                thuat_ngu(h, "Nguyệt kiến", "Nguyệt kiến");
                h.chu(" ");
                han(h, s(t, "month_ganzhi"));
                h.chu(", ");
                thuat_ngu(h, "Nhật thần", "nhật thần");
                h.chu(" ");
                han(h, s(t, "day_ganzhi"));
                h.chu(", ");
                thuat_ngu(h, "Tuần không", "tuần không");
                h.chu(&format!(" {}.", noi_chuoi(t, "xunkong_vi", " ")));
            });
            h.the("div", &[("class", "wg lh-khung")], |h| {
                h.the("ul", &[("class", "lh-bang")], |h| {
                    h.the("li", &[("class", "lh-dau"), ("aria-hidden", "true")], |h| {
                        for x in [
                            "Hào",
                            "Lục thần",
                            "Lục thân",
                            "Nạp giáp",
                            "Thế, ứng",
                            "Ghi chú",
                        ] {
                            h.the_chu("span", &[], x);
                        }
                    });
                    for l in mang(main, "lines").iter().rev() {
                        hao_dong(h, l, &ds_dung);
                    }
                });
                h.the("p", &[("class", "lh-chu mu")], |h| {
                    thuat_ngu(h, "Lục thần", "Lục thần");
                    h.chu(", ");
                    thuat_ngu(h, "Lục thân", "lục thân");
                    h.chu(", ");
                    thuat_ngu(h, "Nạp giáp", "nạp giáp");
                    h.chu(" và ");
                    thuat_ngu(h, "Thế", "thế ứng");
                    h.chu(" theo sách Tăng San Bốc Dịch. Vạch động màu đỏ.");
                });
            });
            h.the("dl", &[("class", "wg kq-dl")], |h| {
                let u = &r["useful"];
                if !s(u, "kin").is_empty() {
                    hang(h, "", nhan_tn("Dụng thần", ""), |h| {
                        h.chu(&format!("{} ", kin_vi(s(u, "kin"))));
                        han(h, s(u, "kin"));
                        let vi_tri = noi_chuoi_so(&ds_dung);
                        if !vi_tri.is_empty() {
                            h.chu(&format!(", ở hào {vi_tri}"));
                        }
                    });
                    if let Some(f) = u.get("fushen") {
                        hang(h, "", nhan_tn("Phục thần", ""), |h| {
                            if s(f, "state") == "HIDDEN_SPIRIT_LOCATED" {
                                h.chu(&format!(
                                    "{} (hào {}), nằm dưới hào {} ({}); {}",
                                    s(f, "hidden_label_vi"),
                                    n(f, "line"),
                                    n(&f["flying"], "line"),
                                    kin_vi(s(&f["flying"], "kin")),
                                    s(f, "flying_to_hidden"),
                                ));
                            } else {
                                h.chu("không thấy trong quẻ thuần của cung");
                            }
                        });
                    }
                }
                let q = &r["quai_than"];
                if !s(q, "branch_vi").is_empty() {
                    let vt: Vec<i64> = mang(q, "lines").iter().filter_map(Value::as_i64).collect();
                    hang(
                        h,
                        "",
                        chu("Quái thân".to_owned()),
                        chu(format!(
                            "{}, ở hào {}. {}",
                            s(q, "branch_vi"),
                            noi_chuoi_so(&vt),
                            s(&q["variant"], "vi")
                        )),
                    );
                }
            });
            h.the("details", &[("class", "wg hd")], |h| {
                h.the("summary", &[], |h| {
                    h.the_chu("span", &[("class", "hd-q"), ("aria-hidden", "true")], "?");
                    h.chu(LUC_HAO_THU_TU.0);
                });
                h.the("ol", &[], |h| {
                    for b in LUC_HAO_THU_TU.1 {
                        h.the_chu("li", &[], b);
                    }
                });
            });
            ban_chu(h, ban_chu_dung, true);
            canh_bao(h, r);
            let _ = dau_vao;
        },
    );
    h.xong()
}

fn noi_chuoi_so(v: &[i64]) -> String {
    v.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::{luc_hao, mai_hoa};
    use serde_json::json;

    fn mau_mai_hoa(ten: &str) -> serde_json::Value {
        let q = |t: &str, v: &str| json!({"name": t, "name_vi": v, "bits": [0, 1, 1, 0, 0, 1]});
        json!({
            "main": q("山風蠱", ten), "changed": q("山天大畜", "Biến <i>"),
            "body": {"vi": "Cấn", "element_vi": "Thổ"}, "use": {"vi": "Tốn", "element_vi": "Mộc"},
            "moving_line": 1, "mutual": {"name": "雷澤歸妹"},
            "relations": {"use": {"relation_vi": "khắc Thể"}},
            "warnings": ["X_Y: <script>alert(1)</script>"], "season": {"season_vi": "mùa đông"}
        })
    }

    #[test]
    fn mai_hoa_thoat_chu_va_du_muc() {
        let s = mai_hoa(
            &mau_mai_hoa("Cổ <b>"),
            "Hỏi: <img>",
            "{\"question\":\"<x>\"}",
        );
        assert!(s.contains("Cổ &lt;b&gt;"));
        assert!(s.contains("Biến &lt;i&gt;"));
        assert!(!s.contains("<script"));
        assert!(!s.contains("<img>"));
        assert!(s.contains("Dụng khắc Thể"));
        assert!(s.contains("vạch thứ 1, đếm từ dưới lên"));
        assert!(s.contains("data-dau-vao=\"{&quot;question&quot;:&quot;&lt;x&gt;&quot;}\""));
        // vạch động đỏ ở hào 1 (vạch dưới cùng, cuối danh sách)
        assert!(s.contains("<i class=\"a dong\"></i></div>"));
        assert!(!s.contains(" style="));
    }

    #[test]
    fn luc_hao_du_sau_hao() {
        let hao = |i: i64| {
            json!({"line": i, "yang": i % 2 == 0, "moving": i == 3, "shi": i == 5, "ying": i == 2,
                "spirit_vi": "Thanh Long", "label_vi": format!("Tử Tôn {i}"), "stem": "己", "branch": "卯",
                "time": {"signals_vi": ["lâm nguyệt kiến"], "xunkong": i == 1},
                "changes_to": {"label_vi": "Quan Quỷ <b>", "relation_vi": "khắc hào", "tags": ["回頭克"]}})
        };
        let q = json!({"name": "雷火豐", "name_vi": "Phong", "palace_vi": "Khảm", "stage_vi": "Ngũ thế",
            "bits": [1, 0, 1, 1, 0, 0], "lines": (1..=6).map(hao).collect::<Vec<_>>()});
        let r = json!({"main": q, "changed": q, "moving_lines": [3],
            "time": {"month_ganzhi": "己亥", "day_ganzhi": "庚子", "xunkong_vi": ["Thìn", "Tỵ"]},
            "useful": {"kin": "妻財", "lines": [4]}, "quai_than": {"branch_vi": "Tuất", "lines": [6], "variant": {"vi": "ghi chú"}}});
        let s = luc_hao(&r, "bản chữ", "{}");
        assert_eq!(s.matches("<li class=\"lh-h").count(), 6);
        assert!(s.contains("Hào 6") && s.contains("Hào 1"));
        assert!(s.contains("Quan Quỷ &lt;b&gt;"));
        assert!(s.contains("Thế") && s.contains("Ứng"));
        assert!(s.contains("Dụng thần"));
        assert!(s.contains("Tuần không"));
        assert!(s.contains("dụng thần"));
        assert!(s.contains("Thê Tài"));
        // hào 6 ở đầu danh sách
        assert!(s.find("Hào 6").unwrap_or(usize::MAX) < s.find("Hào 1").unwrap_or(0));
    }
}
