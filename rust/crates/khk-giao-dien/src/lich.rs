//! Lịch (`/lich`): lịch tháng âm dương và lịch năm, dựng từ `POST /api/lich-thang`. Không có dữ liệu
//! cá nhân nên chuyển tháng bằng liên kết thường (`/lich?thang=2027-01`, `/lich?nam=2027`) và chọn ngày
//! bằng `?ngay=2027-01-15`; JavaScript chỉ làm cho việc chọn ngày tức thì (mọi ngày của tháng có sẵn
//! bảng chi tiết trong trang).
//!
//! Mỗi ô ngày: ngày dương, ngày âm (mùng một ghi `ngày/tháng`), can chi của ngày, dấu hoàng đạo, tiết
//! khí, ngày kỵ dân gian. Bảng chi tiết: can chi ngày tháng năm, nạp âm, tiết khí, trực, giờ hoàng
//! đạo, nhị thập bát tú, tuổi xung, thần sát.

use std::fmt::Write as _;

use serde_json::Value;

use crate::dung_chung::{
    TIEU_DE_THU, dung, khung_gio, mang, ngay_thang, o_trong_dau, s, so, so_ngay_thang, tach_iso,
    thu_so,
};
use crate::giai_nghia;
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man, bieu_tuong, chu_han, thuat_ngu};
use crate::tim_kiem::Dau;

/// Khoảng năm của lịch (như `limits` của API).
pub const NAM_MIN: i64 = 1901;
/// Năm lớn nhất của lịch.
pub const NAM_MAX: i64 = 2100;

/// Lịch một tháng.
#[derive(Debug, Clone, Copy)]
pub struct LichThang<'a> {
    /// Kết quả của `POST /api/lich-thang` (`KHK_LICH_THANG_V1`).
    pub thang: &'a Value,
    /// Hôm nay, `YYYY-MM-DD`.
    pub hom_nay: &'a str,
    /// Ngày đang xem (`YYYY-MM-DD`, thuộc tháng này).
    pub chon: &'a str,
}

/// Lịch cả năm: mười hai tháng.
#[derive(Debug, Clone, Copy)]
pub struct LichNam<'a> {
    /// Năm.
    pub nam: i64,
    /// Mười hai kết quả của `lich-thang`, tháng 1 → 12.
    pub thang: &'a [&'a Value],
    /// Hôm nay, `YYYY-MM-DD`.
    pub hom_nay: &'a str,
}

/// Liên kết tới một tháng (và ngày nếu có).
fn href_thang(bc: &BoiCanh<'_>, nam: i64, thang: i64, ngay: Option<&str>) -> String {
    match ngay {
        Some(n) => bc.lien_ket(&format!("lich?thang={nam}-{thang:02}&ngay={n}")),
        None => bc.lien_ket(&format!("lich?thang={nam}-{thang:02}")),
    }
}

/// Tháng liền trước hoặc sau (`buoc` = -1 hoặc 1).
fn doi_thang(nam: i64, thang: i64, buoc: i64) -> (i64, i64) {
    let t = thang + buoc;
    if t < 1 {
        (nam - 1, 12)
    } else if t > 12 {
        (nam + 1, 1)
    } else {
        (nam, t)
    }
}

fn mo_ta_trang(h: &mut Html) {
    h.the("div", &[("class", "tieu")], |h| {
        h.the_chu("h1", &[("id", "h-man")], "Lịch");
        h.the_chu(
            "p",
            &[("class", "mu")],
            "Âm lịch, can chi, tiết khí, giờ hoàng đạo từng ngày. Chạm một ngày để xem chi tiết.",
        );
    });
    giai_nghia::the(h, &giai_nghia::LICH);
}

/// Nút chuyển bằng liên kết hoặc ô mờ khi hết khoảng năm.
fn nut_chuyen(h: &mut Html, href: Option<String>, nhan: &str, rel: &'static str, icon: &str) {
    match href {
        Some(href) => {
            h.the(
                "a",
                &[
                    ("class", "nut-tron nho"),
                    ("href", &href),
                    ("rel", rel),
                    ("aria-label", nhan),
                ],
                |h| bieu_tuong(h, icon),
            );
        }
        None => {
            h.the(
                "span",
                &[("class", "nut-tron nho tat"), ("aria-hidden", "true")],
                |h| bieu_tuong(h, icon),
            );
        }
    }
}

fn thanh_dieu_huong_thang(h: &mut Html, bc: &BoiCanh<'_>, nam: i64, thang: i64, hom_nay: &str) {
    let truoc = doi_thang(nam, thang, -1);
    let sau = doi_thang(nam, thang, 1);
    let co = |(n, _): (i64, i64)| (NAM_MIN..=NAM_MAX).contains(&n);
    let action = bc.lien_ket("lich");
    let (hn_n, hn_t, _) = tach_iso(hom_nay);
    h.the("div", &[("class", "lv-nav")], |h| {
        nut_chuyen(
            h,
            co(truoc).then(|| href_thang(bc, truoc.0, truoc.1, None)),
            "Tháng trước",
            "prev",
            "i-trai",
        );
        h.the(
            "form",
            &[("class", "lv-chon"), ("method", "get"), ("action", &action)],
            |h| {
                h.the("label", &[], |h| {
                    h.the_chu("span", &[("class", "vh")], "Tháng");
                    h.the("select", &[("name", "m")], |h| {
                        for m in 1..=12 {
                            let v = m.to_string();
                            let mut tt = vec![("value", v.as_str())];
                            if m == thang {
                                tt.push(("selected", "selected"));
                            }
                            h.the_chu("option", &tt, &format!("Tháng {m}"));
                        }
                    });
                });
                h.the("label", &[], |h| {
                    h.the_chu("span", &[("class", "vh")], "Năm");
                    let (mn, mx, v) = (NAM_MIN.to_string(), NAM_MAX.to_string(), nam.to_string());
                    h.the_rong(
                        "input",
                        &[
                            ("name", "y"),
                            ("type", "number"),
                            ("min", &mn),
                            ("max", &mx),
                            ("step", "1"),
                            ("inputmode", "numeric"),
                            ("value", &v),
                        ],
                    );
                });
                h.the_chu("button", &[("type", "submit"), ("class", "nut-phu")], "Xem");
            },
        );
        nut_chuyen(
            h,
            co(sau).then(|| href_thang(bc, sau.0, sau.1, None)),
            "Tháng sau",
            "next",
            "i-phai",
        );
        h.the("div", &[("class", "lv-lien")], |h| {
            if (hn_n, hn_t) != (nam, thang) {
                let href = href_thang(bc, hn_n, hn_t, Some(hom_nay));
                h.the_chu("a", &[("class", "nut-phu"), ("href", &href)], "Hôm nay");
            }
            let href = bc.lien_ket(&format!("lich?nam={nam}"));
            h.the_chu(
                "a",
                &[("class", "nut-phu"), ("href", &href)],
                &format!("Cả năm {nam}"),
            );
        });
    });
}

/// Trang lịch một tháng.
pub fn trang_thang(bc: &BoiCanh<'_>, d: &LichThang<'_>) -> String {
    khung::trang(bc, Man::Lich, |h| noi_dung_thang(h, bc, d))
}

fn noi_dung_thang(h: &mut Html, bc: &BoiCanh<'_>, d: &LichThang<'_>) {
    let r = d.thang;
    let (nam, thang) = (so(r, "year"), so(r, "month"));
    h.the(
        "section",
        &[
            ("class", "scr lv"),
            ("aria-labelledby", "h-man"),
            ("data-man", "lich"),
            ("data-chon", d.chon),
        ],
        |h| {
            mo_ta_trang(h);
            h.the("div", &[("class", "lv-bo-cuc")], |h| {
                h.the("div", &[("class", "lg lv-lich")], |h| {
                    h.the(
                        "span",
                        &[("class", "lg__lens"), ("aria-hidden", "true")],
                        |_| {},
                    );
                    thanh_dieu_huong_thang(h, bc, nam, thang, d.hom_nay);
                    tom_tat(h, r);
                    h.the(
                        "div",
                        &[
                            ("class", "lv-luoi"),
                            ("role", "group"),
                            ("aria-label", &format!("Tháng {thang}/{nam}")),
                        ],
                        |h| {
                            for t in TIEU_DE_THU {
                                h.the_chu("span", &[("class", "thu"), ("aria-hidden", "true")], t);
                            }
                            for _ in 0..o_trong_dau(nam, thang) {
                                h.the(
                                    "span",
                                    &[("class", "ngay trong"), ("aria-hidden", "true")],
                                    |_| {},
                                );
                            }
                            for (i, x) in mang(r, "days").iter().enumerate() {
                                o_ngay(h, bc, x, i == 0, nam, thang, d);
                            }
                        },
                    );
                    chu_giai(h);
                });
                h.the("div", &[("class", "lv-cts"), ("id", "lv-cts")], |h| {
                    for x in mang(r, "days") {
                        chi_tiet(h, bc, r, x, s(x, "date") == d.chon);
                    }
                });
            });
            crate::dung_chung::ghi_chu_nguon(h, mang(r, "warnings"));
        },
    );
}

/// Dòng "Âm lịch tháng 11, 12 · Bính Ngọ" và các tiết khí trong tháng.
fn tom_tat(h: &mut Html, r: &Value) {
    let am = mang(r, "lunar_months");
    let ten: Vec<String> = am
        .iter()
        .map(|m| {
            format!(
                "{}{}",
                so(m, "month"),
                if dung(m, "is_leap") { " nhuận" } else { "" }
            )
        })
        .collect();
    let mut nam_am: Vec<&str> = am.iter().map(|m| s(m, "year_vi")).collect();
    nam_am.dedup();
    h.the("div", &[("class", "lv-sum")], |h| {
        h.the("span", &[], |h| {
            thuat_ngu(h, "Âm lịch", "Âm lịch");
            h.chu(&format!(
                " tháng {} · {}",
                ten.join(", "),
                nam_am.join(", ")
            ));
        });
        let tiet: Vec<String> = mang(r, "terms")
            .iter()
            .map(|t| format!("{} {}", s(t, "vi"), tach_iso(s(t, "date")).2))
            .collect();
        h.the("span", &[("class", "tk")], |h| {
            thuat_ngu(h, "Tiết khí", "Tiết khí");
            h.chu(&format!(": {}", tiet.join(" · ")));
        });
    });
}

fn chu_giai(h: &mut Html) {
    h.the("ul", &[("class", "lv-chu-giai")], |h| {
        for (lop, chu) in [
            ("m-hd", "hoàng đạo"),
            ("m-tk", "tiết khí"),
            ("m-fk", "ngày kỵ dân gian"),
        ] {
            h.the("li", &[], |h| {
                h.the("i", &[("class", lop), ("aria-hidden", "true")], |_| {});
                h.chu(chu);
            });
        }
    });
}

/// Nhãn đọc của một ngày.
fn nhan_ngay(x: &Value, thang: i64) -> String {
    let l = &x["lunar"];
    let (_, _, n) = tach_iso(s(x, "date"));
    let mut t = format!(
        "{n}/{thang}, âm lịch {}/{}{}, ngày {}",
        so(l, "day"),
        so(l, "month"),
        if dung(l, "is_leap") { " nhuận" } else { "" },
        s(&x["ganzhi"]["day"], "vi")
    );
    if dung(&x["than"], "hoang_dao") {
        t.push_str(", hoàng đạo");
    }
    if let Some(tk) = x.get("term").filter(|t| t.is_object()) {
        let _ = write!(t, ", {}", s(tk, "vi"));
    }
    for f in mang(x, "folk") {
        let _ = write!(t, ", {}", s(f, "vi"));
    }
    t
}

/// Ô ngày của lịch tháng.
#[expect(clippy::fn_params_excessive_bools, reason = "cờ ngày đầu tháng")]
fn o_ngay(
    h: &mut Html,
    bc: &BoiCanh<'_>,
    x: &Value,
    dau_thang: bool,
    nam: i64,
    thang: i64,
    ngu: &LichThang<'_>,
) {
    let iso = s(x, "date");
    let am_l = &x["lunar"];
    let (_, _, ngay) = tach_iso(iso);
    let mut lop = String::from("ngay");
    if iso == ngu.hom_nay {
        lop.push_str(" is-today");
    }
    if iso == ngu.chon {
        lop.push_str(" is-sel");
    }
    if so(x, "weekday") == 7 {
        lop.push_str(" chu-nhat");
    }
    let nhan = nhan_ngay(x, thang);
    let href = href_thang(bc, nam, thang, Some(iso));
    let mut tt = vec![
        ("href", href.as_str()),
        ("class", lop.as_str()),
        ("data-d", iso),
        ("aria-label", nhan.as_str()),
        ("title", nhan.as_str()),
    ];
    if iso == ngu.chon {
        tt.push(("aria-current", "true"));
    }
    h.the("a", &tt, |h| {
        h.the_chu("span", &[("class", "d")], &ngay.to_string());
        let ld = so(am_l, "day");
        let am = if ld == 1 || dau_thang {
            format!(
                "{ld}/{}{}",
                so(am_l, "month"),
                if dung(am_l, "is_leap") { "n" } else { "" }
            )
        } else {
            ld.to_string()
        };
        let lop_am = if ld == 1 || ld == 15 { "am key" } else { "am" };
        h.the_chu("span", &[("class", lop_am)], &am);
        h.the_chu("span", &[("class", "cz")], s(&x["ganzhi"]["day"], "vi"));
        h.the("span", &[("class", "mk"), ("aria-hidden", "true")], |h| {
            if dung(&x["than"], "hoang_dao") {
                h.the("i", &[("class", "m-hd")], |_| {});
            }
            if x.get("term").is_some_and(Value::is_object) {
                h.the("i", &[("class", "m-tk")], |_| {});
            }
            if !mang(x, "folk").is_empty() {
                h.the("i", &[("class", "m-fk")], |_| {});
            }
        });
    });
}

/// Tên ngắn của loại xung tuổi.
fn loai_xung(k: &str) -> &str {
    match k {
        "天剋地衝" => "thiên khắc",
        "天比地衝" => "thiên tỷ",
        "納音剋" => "nạp âm khắc",
        other => other,
    }
}

fn dt(h: &mut Html, chu: &str) {
    h.the_chu("dt", &[], chu);
}

fn dt_term(h: &mut Html, term: &str, chu: &str) {
    h.the("dt", &[], |h| thuat_ngu(h, term, chu));
}

/// Bảng chi tiết của một ngày.
#[expect(
    clippy::too_many_lines,
    clippy::fn_params_excessive_bools,
    reason = "dựng một bảng HTML liền một khối; cờ hiện sẵn"
)]
fn chi_tiet(h: &mut Html, bc: &BoiCanh<'_>, r: &Value, x: &Value, hien: bool) {
    let iso = s(x, "date");
    let id = format!("d-{iso}");
    let (nam, thang, ngay) = tach_iso(iso);
    let l = &x["lunar"];
    let gz = &x["ganzhi"];
    let la_hd = dung(&x["than"], "hoang_dao");
    let lop = if la_hd { "lv-ct wg is-hd" } else { "lv-ct wg" };
    let nhan = format!("Ngày {ngay}/{thang}/{nam}");
    let mut tt = vec![
        ("id", id.as_str()),
        ("class", lop),
        ("aria-label", nhan.as_str()),
    ];
    if !hien {
        tt.push(("hidden", "hidden"));
    }
    h.the("section", &tt, |h| {
        h.the("header", &[("class", "lv-ct-dau")], |h| {
            h.the("div", &[], |h| {
                h.the_chu(
                    "h2",
                    &[("class", "lv-ct-ten")],
                    &format!("{}, {ngay}/{thang}/{nam}", thu_so(so(x, "weekday"))),
                );
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    &format!(
                        "{} tháng {}{} năm {}",
                        so(l, "day"),
                        so(l, "month"),
                        if dung(l, "is_leap") { " nhuận" } else { "" },
                        s(l, "year_vi")
                    ),
                );
            });
            h.the("div", &[("class", "diem")], |h| {
                h.the_chu("b", &[], s(&x["than"], "vi"));
                h.the("small", &[], |h| {
                    thuat_ngu(h, "Ngày hoàng đạo", if la_hd { "hoàng đạo" } else { "hắc đạo" });
                });
            });
        });
        h.the("dl", &[("class", "cn-dl")], |h| {
            // Tháng, năm can chi đổi theo tiết khí (năm đổi ở Lập Xuân), không theo ngày âm lịch ở dòng trên.
            dt(h, "Can chi");
            h.the("dd", &[("class", "dd-doc")], |h| {
                h.chu(&format!(
                    "Ngày {} · tháng {} · năm {} ",
                    s(&gz["day"], "vi"),
                    s(&gz["month"], "vi"),
                    s(&gz["year"], "vi")
                ));
                thuat_ngu(h, "Lập Xuân", "(theo tiết khí)");
                for k in ["day", "month", "year"] {
                    h.chu(" ");
                    chu_han(h, s(&gz[k], "han"), "han nho");
                }
                if s(&gz["year"], "vi") != s(l, "year_vi") {
                    h.the_chu(
                        "small",
                        &[("class", "ghi-chu-nho")],
                        &format!(
                            "Năm âm lịch ({}) đổi ở mùng 1 Tết; năm can chi ({}) đổi ở Lập Xuân, khoảng 4/2.",
                            s(l, "year_vi"),
                            s(&gz["year"], "vi")
                        ),
                    );
                }
            });
            dt_term(h, "Nạp âm", "Nạp âm");
            h.the_chu("dd", &[], s(&x["nap_am"], "vi"));
            dt_term(h, "Tiết khí", "Tiết khí");
            let tiet = &x["tiet"];
            let hien_tai = if let Some(tk) = x.get("term").filter(|t| t.is_object()) {
                format!("{} lúc {}", s(tk, "vi"), s(tk, "time"))
            } else {
                format!(
                    "{} từ {}",
                    s(&tiet["current"], "vi"),
                    ngay_thang(s(&tiet["current"], "since"))
                )
            };
            h.the_chu(
                "dd",
                &[],
                &format!(
                    "{hien_tai} · {} {}",
                    s(&tiet["next"], "vi"),
                    ngay_thang(s(&tiet["next"], "at"))
                ),
            );
            if x.get("truc").is_some_and(Value::is_object) {
                dt_term(h, "Thập nhị trực", "Trực");
                h.the_chu("dd", &[], s(&x["truc"], "vi"));
            }
            let chi: String = s(&gz["day"], "han").chars().nth(1).map_or_default(String::from);
            let gio = r
                .get("hoang_dao")
                .and_then(|m| m.get(&chi))
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice);
            if !gio.is_empty() {
                dt_term(h, "Giờ hoàng đạo", "Giờ hoàng đạo");
                h.the("dd", &[], |h| {
                    for g in gio {
                        h.the("span", &[("class", "chip hd"), ("title", s(g, "than_vi"))], |h| {
                            h.chu(s(g, "branch_vi"));
                            h.the_chu("small", &[], &khung_gio(s(g, "window")));
                        });
                    }
                });
            }
            if let Some(tu) = x.get("tu").filter(|t| t.is_object()) {
                dt_term(h, "Nhị thập bát tú", "Sao");
                h.the("dd", &[], |h| {
                    h.chu(s(tu, "vi"));
                    h.the_chu("small", &[("class", "ghi-chu-nho")], s(&tu["chinh"], "vi"));
                    h.chu(" ");
                    chu_han(h, s(tu, "han"), "han nho");
                    chu_han(h, s(&tu["chinh"], "han"), "han nho");
                });
            }
            let tuoi = mang(&x["xung"], "ages");
            if !tuoi.is_empty() {
                dt_term(h, "Xung mệnh", "Xung tuổi");
                h.the("dd", &[], |h| {
                    for a in tuoi {
                        let nam_sinh: Vec<String> = mang(a, "years")
                            .iter()
                            .filter_map(Value::as_i64)
                            .map(|y| y.to_string())
                            .collect();
                        let goi_y = nam_sinh.join(", ");
                        h.the("span", &[("class", "chip"), ("title", &goi_y)], |h| {
                            h.chu(s(a, "vi"));
                            let kinds: Vec<&str> = mang(a, "kinds")
                                .iter()
                                .filter_map(Value::as_str)
                                .map(loai_xung)
                                .collect();
                            if !kinds.is_empty() {
                                h.the_chu("small", &[], &kinds.join(", "));
                            }
                        });
                    }
                });
            }
            let dan_gian = mang(x, "folk");
            if !dan_gian.is_empty() {
                dt_term(h, "Ngày kỵ dân gian", "Ngày kỵ dân gian");
                h.the("dd", &[], |h| {
                    for f in dan_gian {
                        h.the_chu("span", &[("class", "chip warn")], s(f, "vi"));
                    }
                });
            }
            let than_sat = mang(x, "factors");
            if !than_sat.is_empty() {
                dt_term(h, "Thần sát trong ngày", "Thần sát");
                h.the("dd", &[], |h| {
                    for f in than_sat {
                        h.the("span", &[("class", "chip")], |h| {
                            h.chu(s(f, "vi"));
                            h.chu(" ");
                            chu_han(h, s(f, "han"), "han nho");
                        });
                    }
                });
            }
        });
        if let Some(alt) = x.get("alt").filter(|a| a.is_object()) {
            h.the_chu(
                "p",
                &[("class", "mu ghi-chu-nho")],
                &format!(
                    "Giao tiết sau 12 giờ. Lịch in tính cả ngày theo tháng mới, nên ghi trực {}, {}.",
                    s(&alt["truc"], "vi"),
                    s(&alt["than"], "vi")
                ),
            );
        }
        h.the("p", &[("class", "lv-them")], |h| {
            let href = bc.lien_ket("chon-ngay");
            h.the_chu("a", &[("href", &href), ("class", "nut-phu")], "Chọn ngày cho một việc");
        });
    });
}

// ---------------------------------------------------------------------------------------------
// Lịch năm

/// Trang lịch cả năm.
pub fn trang_nam(bc: &BoiCanh<'_>, d: &LichNam<'_>) -> String {
    let nam = d.nam;
    let ten = format!("Lịch năm {nam}");
    let dau = Dau {
        tieu_de: format!("Lịch âm dương năm {nam} · QMystic").into(),
        mo_ta: format!(
            "Lịch âm dương cả năm {nam}: ngày âm, tiết khí, ngày hoàng đạo và ngày kỵ dân gian của mười hai tháng."
        )
        .into(),
        duong_dan: format!("lich?nam={nam}").into(),
        trang_con: Some(&ten),
    };
    khung::trang_rieng(bc, Man::Lich, &dau, |h| noi_dung_nam(h, bc, d))
}

fn noi_dung_nam(h: &mut Html, bc: &BoiCanh<'_>, d: &LichNam<'_>) {
    let (hn_n, hn_t, _) = tach_iso(d.hom_nay);
    let action = bc.lien_ket("lich");
    h.the(
        "section",
        &[
            ("class", "scr lv lv-nam"),
            ("aria-labelledby", "h-man"),
            ("data-man", "lich"),
        ],
        |h| {
            mo_ta_trang(h);
            h.the("div", &[("class", "lg lv-lich")], |h| {
                h.the(
                    "span",
                    &[("class", "lg__lens"), ("aria-hidden", "true")],
                    |_| {},
                );
                h.the("div", &[("class", "lv-nav")], |h| {
                    let truoc =
                        (d.nam > NAM_MIN).then(|| bc.lien_ket(&format!("lich?nam={}", d.nam - 1)));
                    let sau =
                        (d.nam < NAM_MAX).then(|| bc.lien_ket(&format!("lich?nam={}", d.nam + 1)));
                    nut_chuyen(h, truoc, "Năm trước", "prev", "i-trai");
                    h.the(
                        "form",
                        &[("class", "lv-chon"), ("method", "get"), ("action", &action)],
                        |h| {
                            h.the("label", &[], |h| {
                                h.the_chu("span", &[("class", "vh")], "Năm");
                                let (mn, mx, v) =
                                    (NAM_MIN.to_string(), NAM_MAX.to_string(), d.nam.to_string());
                                h.the_rong(
                                    "input",
                                    &[
                                        ("name", "nam"),
                                        ("type", "number"),
                                        ("min", &mn),
                                        ("max", &mx),
                                        ("step", "1"),
                                        ("inputmode", "numeric"),
                                        ("value", &v),
                                    ],
                                );
                            });
                            h.the_chu("button", &[("type", "submit"), ("class", "nut-phu")], "Xem");
                        },
                    );
                    nut_chuyen(h, sau, "Năm sau", "next", "i-phai");
                    h.the("div", &[("class", "lv-lien")], |h| {
                        let href = href_thang(bc, hn_n, hn_t, Some(d.hom_nay));
                        h.the_chu("a", &[("class", "nut-phu"), ("href", &href)], "Tháng này");
                    });
                });
                h.the("div", &[("class", "lv-nam-luoi")], |h| {
                    for (i, r) in d.thang.iter().enumerate() {
                        let m = i64::try_from(i).unwrap_or(0) + 1;
                        mini_thang(h, bc, r, d.nam, m, d.hom_nay);
                    }
                });
                chu_giai(h);
            });
        },
    );
}

#[expect(clippy::too_many_lines, reason = "dựng một khối HTML")]
fn mini_thang(h: &mut Html, bc: &BoiCanh<'_>, r: &Value, nam: i64, thang: i64, hom_nay: &str) {
    h.the(
        "section",
        &[
            ("class", "lv-mini wg"),
            ("aria-label", &format!("Tháng {thang}/{nam}")),
        ],
        |h| {
            h.the("h2", &[("class", "cn-mt")], |h| {
                let href = href_thang(bc, nam, thang, None);
                h.the_chu(
                    "a",
                    &[("href", &href), ("class", "cn-mt-nut")],
                    &format!("Tháng {thang}"),
                );
                let am = mang(r, "lunar_months");
                let ten: Vec<String> = am
                    .iter()
                    .map(|m| {
                        format!(
                            "{}{}",
                            so(m, "month"),
                            if dung(m, "is_leap") { "n" } else { "" }
                        )
                    })
                    .collect();
                h.the_chu(
                    "span",
                    &[("class", "cn-mt-nam")],
                    &format!("âm {}", ten.join(", ")),
                );
            });
            let tiet: Vec<String> = mang(r, "terms")
                .iter()
                .map(|t| format!("{} {}", s(t, "vi"), tach_iso(s(t, "date")).2))
                .collect();
            h.the_chu("p", &[("class", "lv-tiet mu")], &tiet.join(" · "));
            h.the("div", &[("class", "lv-luoi")], |h| {
                for t in TIEU_DE_THU {
                    h.the_chu("span", &[("class", "thu"), ("aria-hidden", "true")], t);
                }
                for _ in 0..o_trong_dau(nam, thang) {
                    h.the(
                        "span",
                        &[("class", "ngay trong"), ("aria-hidden", "true")],
                        |_| {},
                    );
                }
                for (i, x) in mang(r, "days")
                    .iter()
                    .enumerate()
                    .take(usize::try_from(so_ngay_thang(nam, thang)).unwrap_or(31))
                {
                    let iso = s(x, "date");
                    let l = &x["lunar"];
                    let mut lop = String::from("ngay");
                    if iso == hom_nay {
                        lop.push_str(" is-today");
                    }
                    if so(x, "weekday") == 7 {
                        lop.push_str(" chu-nhat");
                    }
                    let nhan = nhan_ngay(x, thang);
                    let href = href_thang(bc, nam, thang, Some(iso));
                    h.the(
                        "a",
                        &[
                            ("href", &href),
                            ("class", &lop),
                            ("title", &nhan),
                            ("aria-label", &nhan),
                        ],
                        |h| {
                            h.the_chu("span", &[("class", "d")], &tach_iso(iso).2.to_string());
                            let ld = so(l, "day");
                            let am = if ld == 1 || i == 0 {
                                format!("{ld}/{}", so(l, "month"))
                            } else {
                                ld.to_string()
                            };
                            h.the_chu(
                                "span",
                                &[("class", if ld == 1 || ld == 15 { "am key" } else { "am" })],
                                &am,
                            );
                            h.the("span", &[("class", "mk"), ("aria-hidden", "true")], |h| {
                                if dung(&x["than"], "hoang_dao") {
                                    h.the("i", &[("class", "m-hd")], |_| {});
                                }
                                if x.get("term").is_some_and(Value::is_object) {
                                    h.the("i", &[("class", "m-tk")], |_| {});
                                }
                                if !mang(x, "folk").is_empty() {
                                    h.the("i", &[("class", "m-fk")], |_| {});
                                }
                            });
                        },
                    );
                }
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{LichNam, LichThang, doi_thang, trang_nam, trang_thang};
    use crate::khung::BoiCanh;
    use serde_json::{Value, json};

    const BANG: [(&str, &str); 0] = [];

    fn ngay(d: &str, w: i64, am: i64) -> Value {
        json!({"date": d, "weekday": w, "lunar": {"day": am, "month": 11, "year": 2026, "is_leap": false, "year_ganzhi": "丙午", "year_vi": "Bính Ngọ"},
            "ganzhi": {"day": {"han": "甲申", "vi": "Giáp Thân"}, "month": {"han": "庚子", "vi": "Canh Tý"}, "year": {"han": "丙午", "vi": "Bính Ngọ"}},
            "than": {"han": "青龍", "vi": "<Thanh Long>", "hoang_dao": true}, "term": null, "folk": [],
            "nap_am": {"vi": "Tuyền Trung Thủy"}, "truc": {"vi": "Thành"},
            "tiet": {"current": {"vi": "Tiểu Hàn", "since": "2027-01-05"}, "next": {"vi": "Đại Hàn", "at": "2027-01-20"}},
            "tu": {"vi": "Dực", "han": "翼", "chinh": {"vi": "Hỏa", "han": "火"}},
            "xung": {"ages": [{"vi": "Giáp Dần", "years": [1974], "kinds": ["天比地衝"]}]}, "factors": [{"han": "月恩", "vi": "Nguyệt Ân"}], "alt": null})
    }

    fn thang() -> Value {
        let days: Vec<Value> = (1..=31)
            .map(|n| ngay(&format!("2027-01-{n:02}"), (n + 4) % 7 + 1, n))
            .collect();
        json!({"year": 2027, "month": 1, "days": days, "terms": [], "lunar_months": [{"month": 11, "is_leap": false, "year_vi": "Bính Ngọ"}],
            "hoang_dao": {"申": [{"branch_vi": "Dần", "than_vi": "Kim Quỹ", "window": "03:00-04:59"}]}, "warnings": []})
    }

    #[test]
    fn thang_co_du_o_va_bang() {
        let t = thang();
        let bc = BoiCanh::new("/khk", &BANG);
        let html = trang_thang(
            &bc,
            &LichThang {
                thang: &t,
                hom_nay: "2027-01-05",
                chon: "2027-01-05",
            },
        );
        assert_eq!(
            html.matches("class=\"ngay").count() - html.matches("ngay trong").count(),
            31
        );
        assert!(html.contains("href=\"/khk/lich?thang=2027-02\""));
        assert!(html.contains("href=\"/khk/lich?thang=2026-12\""));
        assert!(html.contains("href=\"/khk/lich?nam=2027\""));
        assert_eq!(html.matches("id=\"d-2027-01-").count(), 31);
        assert_eq!(
            html.matches(" hidden=\"hidden\"").count(),
            30,
            "chỉ ngày chọn hiện"
        );
        assert!(
            html.contains("&lt;Thanh Long&gt;"),
            "tên thần phải được thoát"
        );
        assert!(html.contains("is-today"));
        assert!(!html.contains(" style="));
    }

    #[test]
    fn nam_co_muoi_hai_thang() {
        let t = thang();
        let ds: Vec<&Value> = (0..12).map(|_| &t).collect();
        let bc = BoiCanh::new("", &BANG);
        let html = trang_nam(
            &bc,
            &LichNam {
                nam: 2027,
                thang: &ds,
                hom_nay: "2027-01-05",
            },
        );
        assert_eq!(html.matches("class=\"lv-mini wg\"").count(), 12);
        assert!(html.contains("href=\"/lich?thang=2027-12\""));
        assert!(html.contains("href=\"/lich?nam=2028\""));
    }

    #[test]
    fn chuyen_thang_qua_nam() {
        assert_eq!(doi_thang(2027, 1, -1), (2026, 12));
        assert_eq!(doi_thang(2027, 12, 1), (2028, 1));
        assert_eq!(doi_thang(2027, 6, 1), (2027, 7));
    }
}
