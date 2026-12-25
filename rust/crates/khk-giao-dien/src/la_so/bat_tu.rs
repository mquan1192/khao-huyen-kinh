//! Thẻ Bát Tự: bốn trụ (thập thần, can chi, hành, nạp âm, Trường Sinh, tuần không, tàng can), hợp
//! xung, thần sát (Dương Nhận chỉ can dương; Nhận can âm ở mục Tham khảo, không tính điểm), đại vận,
//! năm đang xem. Giữ nội dung của `renderBatTu` và `batTuHelp` (`app-render.js`), `battuDoc`
//! (`huong-dan.js`).

use std::fmt::Write as _;

use serde_json::Value;

use super::huong_dan;
use super::{Buoc, co, ds, ghi_chu, giai, han, s, so_chu, the_huong_dan, tour};
use crate::html::{Html, ThuocTinh};

const TRU: [(&str, &str); 4] = [
    ("year", "Trụ năm"),
    ("month", "Trụ tháng"),
    ("day", "Trụ ngày"),
    ("hour", "Trụ giờ"),
];

fn ten_vi_tri(k: &str) -> &str {
    match k {
        "year" => "năm",
        "month" => "tháng",
        "day" => "ngày",
        "hour" => "giờ",
        "liunian" => "năm xem",
        "dayun" => "đại vận",
        _ => k,
    }
}

/// Loại quan hệ → (lớp màu, mục từ điển).
fn quan_he(t: &str) -> (&'static str, &'static str) {
    match t {
        "can_hop" => ("hop", "Can hợp"),
        "luc_hop" => ("hop", "Lục hợp"),
        "tam_hop" => ("hop", "Tam hợp"),
        "luc_xung" => ("xung", "Lục xung"),
        "tam_hinh" | "tam_hinh_du" | "tu_hinh" => ("hinh", "Tam hình"),
        "luc_hai" => ("hai", "Lục hại"),
        _ => ("hop", ""),
    }
}

/// Mục từ điển của một thần sát.
fn tra_sat(id: &str) -> Option<&'static str> {
    Some(match id {
        "loc" => "Lộc (Bát Tự)",
        "hoa_cai" => "Hoa Cái (Bát Tự)",
        "kiep_sat" => "Kiếp Sát (Bát Tự)",
        "co_than" => "Cô Thần (Bát Tự)",
        "qua_tu" => "Quả Tú (Bát Tự)",
        "nguyet_duc" => "Nguyệt Đức (Bát Tự)",
        "thien_duc" => "Thiên Đức (Bát Tự)",
        "khong_vong" => "Tuần không (Bát Tự)",
        "ham_tri" => "Hàm Trì",
        _ => return None,
    })
}

fn can_vi(c: char) -> Option<&'static str> {
    Some(match c {
        '甲' => "Giáp",
        '乙' => "Ất",
        '丙' => "Bính",
        '丁' => "Đinh",
        '戊' => "Mậu",
        '己' => "Kỷ",
        '庚' => "Canh",
        '辛' => "Tân",
        '壬' => "Nhâm",
        '癸' => "Quý",
        '子' => "Tý",
        '丑' => "Sửu",
        '寅' => "Dần",
        '卯' => "Mão",
        '辰' => "Thìn",
        '巳' => "Tỵ",
        '午' => "Ngọ",
        '未' => "Mùi",
        '申' => "Thân",
        '酉' => "Dậu",
        '戌' => "Tuất",
        '亥' => "Hợi",
        _ => return None,
    })
}

/// `"丙午"` → `"Bính Ngọ"` (như `ganzhiVi`).
pub(crate) fn can_chi_vi(gz: &str) -> String {
    gz.chars()
        .map(|c| can_vi(c).map_or_else(|| c.to_string(), str::to_owned))
        .collect::<Vec<_>>()
        .join(" ")
}

fn the_quan_he(h: &mut Html, x: &Value) {
    let (lop, tra) = quan_he(s(x, "type"));
    let lop = format!("chip rel rel-{lop}");
    h.the("span", &[("class", &lop)], |h| {
        h.the("b", &[], |h| giai::chu(h, tra, s(x, "vi")));
        h.chu(&format!(" {}", s(x, "text_vi")));
        let hoa = s(x, "transforms_to");
        if !hoa.is_empty() {
            h.chu(&format!(" (hóa {hoa})"));
        }
        h.chu(" ");
        let giua: Vec<&str> = ds(x, "between")
            .iter()
            .filter_map(Value::as_str)
            .map(ten_vi_tri)
            .collect();
        h.the_chu("i", &[], &giua.join(" · "));
    });
}

fn the_sat(h: &mut Html, id: &str, vi: &str, o: &str, title: &str) {
    let mut tt: Vec<ThuocTinh<'_>> = vec![("class", "chip sat")];
    if !title.is_empty() {
        tt.push(("title", title));
    }
    h.the("span", &tt, |h| {
        h.the("b", &[], |h| giai::chu(h, tra_sat(id).unwrap_or(vi), vi));
        if !o.is_empty() {
            h.the_chu("i", &[], o);
        }
    });
}

/// Thần sát gộp theo mã: tên, các trụ, căn cứ (theo thứ tự gặp).
struct Sat<'a> {
    id: &'a str,
    vi: String,
    o: Vec<&'a str>,
    vi_sao: Vec<String>,
}

fn gop<'a, 'v>(ds_sat: &'v mut Vec<Sat<'a>>, id: &'a str, vi: String) -> &'v mut Sat<'a> {
    let i = ds_sat.iter().position(|x| x.id == id).unwrap_or_else(|| {
        ds_sat.push(Sat {
            id,
            vi,
            o: Vec::new(),
            vi_sao: Vec::new(),
        });
        ds_sat.len() - 1
    });
    &mut ds_sat[i]
}

fn o_theo_thu_tu(o: &[&str]) -> String {
    TRU.iter()
        .map(|(k, _)| *k)
        .filter(|k| o.contains(k))
        .map(ten_vi_tri)
        .collect::<Vec<_>>()
        .join(" · ")
}

fn cot(h: &mut Html, k: &str, nhan: &str, p: &Value) {
    let lop = format!("pillar {k}");
    h.the("div", &[("class", &lop)], |h| {
        h.the("span", &[("class", "lbl")], |h| giai::chu(h, nhan, nhan));
        h.the("span", &[("class", "god")], |h| {
            if k == "day" {
                giai::chu(h, "Nhật chủ", "Nhật chủ");
            } else {
                let tg = s(&p["stem_ten_god"], "vi");
                giai::chu(h, tg, tg);
            }
        });
        let ec = s(p, "stem_element");
        let eb = s(p, "branch_element");
        han(h, s(p, "stem"), &format!("big el-{ec}"));
        h.the_chu("span", &[("class", "el")], ec);
        han(h, s(p, "branch"), &format!("big el-{eb}"));
        h.the_chu("span", &[("class", "el")], eb);
        h.the_chu("span", &[("class", "vi")], s(p, "vi"));
        let na = &p["nap_am"];
        if na.is_object() {
            let mut tt: Vec<ThuocTinh<'_>> = vec![("class", "na")];
            let note = s(na, "note");
            if !note.is_empty() {
                tt.push(("title", note));
            }
            h.the_chu("span", &tt, s(na, "vi"));
        }
        let ts = &p["truong_sinh"];
        if ts.is_object() {
            h.the("span", &[("class", "ts")], |h| {
                h.the("span", &[], |h| {
                    giai::chu(h, "Trường Sinh (Bát Tự)", s(ts, "vi"));
                });
                if co(p, "void_by_day") {
                    h.the("em", &[("class", "tk")], |h| {
                        giai::chu(h, "Tuần không (Bát Tự)", "Không");
                    });
                }
            });
        }
        h.the("div", &[("class", "hidden")], |h| {
            for x in ds(p, "hidden_stems") {
                let chinh = co(x, "main_qi");
                let tt: Vec<ThuocTinh<'_>> = if chinh {
                    vec![("class", "main-qi"), ("title", "bản khí")]
                } else {
                    vec![]
                };
                h.the("span", &tt, |h| {
                    han(h, s(x, "stem"), &format!("glyph el-{}", s(x, "element")));
                    let tg = s(&x["ten_god"], "vi");
                    h.the("small", &[], |h| giai::chu(h, tg, tg));
                });
            }
        });
    });
}

/// Cột của trụ chưa biết: `hai` là hai khả năng của ngày giao tiết, trống khi thiếu giờ sinh.
fn cot_thieu(h: &mut Html, k: &str, nhan: &str, hai: &[Value]) {
    let lop = format!("pillar {k} thieu");
    h.the("div", &[("class", &lop)], |h| {
        h.the("span", &[("class", "lbl")], |h| giai::chu(h, nhan, nhan));
        h.the_chu("span", &[("class", "big"), ("aria-hidden", "true")], "?");
        if let [truoc, sau] = hai {
            h.the_chu(
                "span",
                &[("class", "vi")],
                truoc.as_str().unwrap_or_default(),
            );
            h.the_chu("small", &[("class", "mu")], "hoặc");
            h.the_chu("span", &[("class", "vi")], sau.as_str().unwrap_or_default());
        } else {
            h.the_chu("small", &[("class", "mu")], "Cần giờ sinh");
        }
    });
}

/// `"4 tuổi 9.9 tháng (tuổi thực)"` → `"4 tuổi 9,9 tháng"`.
fn tuoi_khoi_van(s: &str) -> String {
    let s = super::giai::bo_ngoac(s);
    let b: Vec<char> = s.chars().collect();
    let mut ra = String::with_capacity(s.len());
    let mut da_doi = false;
    for (i, c) in b.iter().enumerate() {
        if *c == '.'
            && !da_doi
            && i > 0
            && b[i - 1].is_ascii_digit()
            && b.get(i + 1).is_some_and(char::is_ascii_digit)
        {
            ra.push(',');
            da_doi = true;
        } else {
            ra.push(*c);
        }
    }
    ra
}

/// Các bước "Chỉ từng cột theo thứ tự" (như `battuDoc`).
fn buoc_doc(r: &Value) -> Vec<Buoc> {
    let ngay = &r["pillars"]["day"];
    let can = s(ngay, "stem");
    let el = s(ngay, "stem_element");
    let mut loi1 = "Tìm Nhật chủ trước: chữ trên của cột Trụ ngày".to_owned();
    if !can.is_empty() {
        let _ = write!(loi1, ", ở đây là {can}");
        if !el.is_empty() {
            let _ = write!(loi1, " (hành {el})");
        }
    }
    loi1.push_str(". Chữ ấy là mình.");
    let cau1 = huong_dan::nhat_chu(can).map(|(c, v)| (c, v, "Trích Thiên Tủy, bài Thiên can"));
    let co_van = ds(&r["dayun"], "pillars")
        .iter()
        .any(|p| s(p, "ganzhi") == s(&r["liunian"], "dayun_in_effect_mid_year"));
    let mut ra = vec![
        Buoc {
            dich: ".pillar.day".into(),
            loi: loi1,
            cau: cau1,
        },
        Buoc {
            dich: ".pillar.month".into(),
            loi: "Rồi xem cột Trụ tháng. Sách gọi tháng là đề cương, cái khung của cả bảng.".into(),
            cau: Some(huong_dan::BAT_TU_Q[0]),
        },
        Buoc {
            dich: ".pillar.year .god|.pillar.month .god|.pillar.hour .god".into(),
            loi: "Đọc tên nhỏ trên các cột còn lại. Tên ấy cho biết chữ đó là gì với mình. Chạm tên để xem nghĩa.".into(),
            cau: None,
        },
    ];
    if r["relations"].is_array() {
        ra.push(Buoc {
            dich: ".bt-hop".into(),
            loi: "Xem mục Hợp xung: chữ nào hợp nhau, chữ nào xung nhau. Hợp chưa chắc đã hóa."
                .into(),
            cau: None,
        });
    }
    ra.push(Buoc {
        dich: if co_van {
            ".dayun .step.now".into()
        } else {
            ".dayun".into()
        },
        loi: "Xem hàng Đại vận. Ô viền vàng là vận 10 năm đang đi. Sách dặn đại vận xem chữ dưới."
            .into(),
        cau: Some(huong_dan::BAT_TU_Q[1]),
    });
    ra.push(Buoc {
        dich: ".ln".into(),
        loi: "Sau cùng xem thẻ năm đang xem. Với năm thì xem chữ trên.".into(),
        cau: None,
    });
    ra
}

/// Hợp xung, thần sát, Nhận can âm (tham khảo), tuần không của trụ ngày.
#[expect(
    clippy::too_many_lines,
    reason = "dựng HTML tuần tự theo bố cục của bản cũ"
)]
fn hop_xung(h: &mut Html, r: &Value) {
    let p = &r["pillars"];
    if r["relations"].is_array() {
        h.the("h3", &[("class", "divider")], |h| {
            giai::chu(h, "Hợp xung", "Hợp xung");
        });
        let qh = ds(r, "relations");
        if qh.is_empty() {
            h.the_chu(
                "p",
                &[("class", "mu none bt-hop")],
                if co(r, "ba_tru") {
                    "Các trụ đã biết không có hợp, xung, hình, hại."
                } else {
                    "Bốn trụ không có hợp, xung, hình, hại."
                },
            );
        } else {
            h.the("div", &[("class", "chips bt-hop")], |h| {
                for x in qh {
                    the_quan_he(h, x);
                }
            });
        }
        h.the("h3", &[("class", "divider")], |h| {
            giai::chu(h, "Thần sát", "Thần sát");
        });
        let mut sat: Vec<Sat<'_>> = Vec::new();
        for t in ds(r, "than_sat") {
            let at = ds(t, "at");
            if at.is_empty() {
                continue;
            }
            let e = gop(&mut sat, s(t, "id"), s(t, "vi").to_owned());
            for k in at.iter().filter_map(Value::as_str) {
                if !e.o.contains(&k) {
                    e.o.push(k);
                }
            }
            let dich: Vec<&str> = ds(t, "targets_vi")
                .iter()
                .filter_map(Value::as_str)
                .collect();
            e.vi_sao
                .push(format!("{}: {}", s(t, "basis_vi"), dich.join(", ")));
        }
        if sat.is_empty() {
            h.the_chu(
                "p",
                &[("class", "mu none")],
                if co(r, "ba_tru") {
                    "Không có thần sát nào rơi vào các trụ đã biết."
                } else {
                    "Không có thần sát nào rơi vào bốn trụ."
                },
            );
        } else {
            h.the("div", &[("class", "chips")], |h| {
                for e in &sat {
                    the_sat(h, e.id, &e.vi, &o_theo_thu_tu(&e.o), &e.vi_sao.join("; "));
                }
            });
        }
        // Nhận can âm: dị bản, chỉ tham khảo, không tính điểm; chỉ khi chi ấy có trong bốn trụ.
        let mut tk: Vec<Sat<'_>> = Vec::new();
        for t in ds(r, "than_sat_tham_khao") {
            let dich: Vec<&str> = ds(t, "targets").iter().filter_map(Value::as_str).collect();
            let at: Vec<&str> = TRU
                .iter()
                .map(|(k, _)| *k)
                .filter(|k| dich.contains(&s(&p[*k], "branch")))
                .collect();
            if at.is_empty() {
                continue;
            }
            let e = gop(&mut tk, s(t, "id"), "Nhận can âm".to_owned());
            for k in at {
                if !e.o.contains(&k) {
                    e.o.push(k);
                }
            }
            let dich_vi: Vec<&str> = ds(t, "targets_vi")
                .iter()
                .filter_map(Value::as_str)
                .collect();
            e.vi_sao.push(format!(
                "{}, {}: {}",
                s(t, "basis_vi"),
                s(t, "position_vi"),
                dich_vi.join(", ")
            ));
        }
        if !tk.is_empty() {
            h.the("div", &[("class", "chips ref")], |h| {
                h.the_chu("span", &[("class", "ref-tag")], "Tham khảo");
                for e in &tk {
                    let title = format!("{}. Dị bản, không tính điểm.", e.vi_sao.join("; "));
                    the_sat(h, e.id, &e.vi, &o_theo_thu_tu(&e.o), &title);
                }
            });
        }
        let tkd = &r["tuan_khong"]["day"];
        if tkd.is_object() {
            let khong: Vec<&str> = ds(tkd, "void_vi")
                .iter()
                .filter_map(Value::as_str)
                .collect();
            h.the_chu(
                "p",
                &[("class", "mu tuan")],
                &format!(
                    "Trụ ngày thuộc tuần {}, không vong ở {}.",
                    s(tkd, "tuan_vi"),
                    khong.join(", ")
                ),
            );
        }
    }
}

/// Hàng đại vận (cuộn ngang; vận đang đi có viền vàng).
fn dai_van(h: &mut Html, r: &Value) {
    let dy = &r["dayun"];
    let ln = &r["liunian"];
    h.the("h3", &[("class", "divider")], |h| {
        giai::chu(h, "Đại vận", "Đại vận");
    });
    if !dy.is_object() {
        h.the_chu(
            "p",
            &[("class", "mu none")],
            "Ngày này có giờ giao tiết, đại vận đi từ trụ tháng nên phải có giờ sinh mới tính được.",
        );
        return;
    }
    let dang = s(ln, "dayun_in_effect_mid_year");
    h.the(
        "div",
        &[
            ("class", "dayun"),
            ("tabindex", "0"),
            ("aria-label", "Đại vận"),
        ],
        |h| {
            for x in ds(dy, "pillars") {
                let lop = if !dang.is_empty() && s(x, "ganzhi") == dang {
                    "step now"
                } else {
                    "step"
                };
                h.the("div", &[("class", lop)], |h| {
                    han(h, s(x, "ganzhi"), "gz");
                    h.the_chu("div", &[], s(x, "vi"));
                    let tuoi = match s(x, "tuoi_vi") {
                        "" => x["start_age_years"]
                            .as_f64()
                            .map_or(0.0, f64::floor)
                            .to_string(),
                        khoang => khoang.to_owned(),
                    };
                    h.the("small", &[], |h| {
                        h.chu(&format!("{tuoi} tuổi · "));
                        let tg = s(&x["stem_ten_god"], "vi");
                        giai::chu(h, tg, tg);
                    });
                    let ts = &x["truong_sinh"];
                    if ts.is_object() {
                        h.the("small", &[("class", "ts")], |h| {
                            giai::chu(h, "Trường Sinh (Bát Tự)", s(ts, "vi"));
                        });
                    }
                });
            }
        },
    );
}

/// Thẻ năm đang xem.
fn luu_nien(h: &mut Html, r: &Value) {
    let ln = &r["liunian"];
    let dang = s(ln, "dayun_in_effect_mid_year");
    let nam = so_chu(ln, "year");
    if !nam.is_empty() {
        h.the("div", &[("class", "wg ln")], |h| {
            let gz = s(ln, "ganzhi");
            let na = &ln["nap_am"];
            let na = if na.is_object() {
                format!(", nạp âm {}", s(na, "vi"))
            } else {
                String::new()
            };
            h.the("p", &[("class", "summary")], |h| {
                h.chu(&format!("Năm {nam} {} ", can_chi_vi(gz)));
                han(h, gz, "");
                h.chu(&format!("{na}: "));
                let tg = s(&ln["stem_ten_god"], "vi");
                giai::chu(h, tg, tg);
                if dang.is_empty() {
                    // Không rõ giờ sinh: đại vận đang đi còn tùy giờ.
                } else if dang.is_ascii() {
                    // Engine trả một mã khi tuổi còn nhỏ hơn tuổi khởi vận.
                    h.chu(" · chưa vào đại vận đầu tiên");
                } else {
                    h.chu(&format!(" · đại vận đang đi {} ", can_chi_vi(dang)));
                    han(h, dang, "");
                }
            });
            let mut sat: Vec<Sat<'_>> = Vec::new();
            for x in ds(ln, "than_sat_hits") {
                let e = gop(&mut sat, s(x, "id"), s(x, "vi").to_owned());
                e.vi_sao.push(s(x, "basis_vi").to_owned());
            }
            let qh = ds(ln, "relations");
            if !qh.is_empty() || !sat.is_empty() {
                h.the("div", &[("class", "chips")], |h| {
                    for x in qh {
                        the_quan_he(h, x);
                    }
                    for e in &sat {
                        the_sat(h, e.id, &e.vi, "", &e.vi_sao.join("; "));
                    }
                });
            }
        });
    }
}

/// Thẻ Bát Tự (kết quả `/api/bat-tu` đã `ok`).
pub(crate) fn pane(h: &mut Html, r: &Value) {
    let p = &r["pillars"];
    let dy = &r["dayun"];
    h.the("div", &[("class", "help-pair")], |h| {
        the_huong_dan(h, &huong_dan::BAT_TU, |_| {});
        the_huong_dan(h, &huong_dan::BAT_TU_DOC, |h| {
            h.the("div", &[("class", "help-actions")], |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut-phu"),
                        ("data-tour-chay", "bt-doc"),
                    ],
                    "Chỉ từng cột theo thứ tự",
                );
            });
            h.the("details", &[("class", "faq doc-sai")], |h| {
                h.the_chu(
                    "summary",
                    &[],
                    &format!("Lời sách ({})", huong_dan::BAT_TU_Q.len()),
                );
                for c in huong_dan::BAT_TU_Q {
                    super::cau_sach(h, c);
                }
            });
        });
    });
    h.the("div", &[("class", "bt")], |h| {
        // Dòng tóm tắt.
        let dm = &r["day_master"];
        let mq = ds(&p["month"], "hidden_stems")
            .iter()
            .find(|x| co(x, "main_qi"));
        let thang = mq
            .map(|x| s(&x["ten_god"], "vi"))
            .filter(|x| !x.is_empty())
            .unwrap_or_else(|| s(&r["month_command"], "month_ten_god"));
        let huong = if s(dy, "direction") == "FORWARD" {
            "thuận"
        } else {
            "nghịch"
        };
        let mut tom = format!(
            "Nhật chủ {} {} ({} {})",
            can_chi_vi(s(dm, "stem")),
            s(dm, "stem"),
            s(dm, "polarity"),
            s(dm, "element"),
        );
        if p["month"]["ganzhi"].is_string() {
            let _ = write!(tom, " · nguyệt lệnh {thang}");
        }
        if dy.is_object() {
            let _ = write!(
                tom,
                " · khởi vận {}, {huong}",
                tuoi_khoi_van(s(dy, "start_age_vi"))
            );
        }
        h.the_chu("p", &[("class", "wg bt-sum")], &tom);
        if co(r, "ba_tru") {
            h.the_chu(
                "p",
                &[("class", "mu bt-thieu")],
                "Không rõ giờ sinh nên trang chỉ ghi những điều đúng với mọi giờ trong ngày. Nếu sinh từ 23 giờ trở đi, có cách tính lấy trụ ngày của hôm sau.",
            );
        }
        h.the("div", &[("class", "wg pillars")], |h| {
            for (k, nhan) in TRU {
                match p[k]["hai"].as_array() {
                    Some(hai) => cot_thieu(h, k, nhan, hai),
                    None => cot(h, k, nhan, &p[k]),
                }
            }
        });
        hop_xung(h, r);
        dai_van(h, r);
        luu_nien(h, r);
    });
    ghi_chu(h, r);
    tour(h, "bt-doc", "Đọc Bát Tự theo thứ tự", &buoc_doc(r));
}

#[cfg(test)]
mod tests {
    use super::{can_chi_vi, tuoi_khoi_van};

    #[test]
    fn chu_viet() {
        assert_eq!(can_chi_vi("丙午"), "Bính Ngọ");
        assert_eq!(can_chi_vi(""), "");
        assert_eq!(
            tuoi_khoi_van("4 tuổi 9.9 tháng (tuổi thực)"),
            "4 tuổi 9,9 tháng"
        );
        assert_eq!(tuoi_khoi_van("7 tuổi"), "7 tuổi");
    }
}
