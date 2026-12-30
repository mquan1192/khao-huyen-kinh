//! Thẻ Tử Vi: lá số 12 ô (4×4, thiên bàn ở giữa), bảng giải thích từng ô, ba cách xem (Gọn, Đủ sao,
//! Đọc từng ô), chú thích, hai thẻ hướng dẫn và hai phần chỉ từng bước. Giữ nội dung của `renderTuVi`
//! (`app-render.js`), `palaceCard`, `tuviTour`, `tuviDoc` (`huong-dan.js`); bố cục theo D2.

use std::collections::HashMap;
use std::fmt::Write as _;

use serde_json::Value;

use super::huong_dan::{self, Cau, Q3};
use super::{Buoc, co, ds, ghi_chu, giai, s, so_chu, the_huong_dan, tour};
use crate::html::{Html, ThuocTinh};

/// Vị trí 12 chi trên lưới 4×4 (Tỵ ở góc trên trái, như lá số giấy).
const BO_TRI: [[Option<&str>; 4]; 4] = [
    [Some("巳"), Some("午"), Some("未"), Some("申")],
    [Some("辰"), None, None, Some("酉")],
    [Some("卯"), None, None, Some("戌")],
    [Some("寅"), Some("丑"), Some("子"), Some("亥")],
];

/// Thứ tự đọc truyền thống, bắt đầu từ Mệnh.
const THU_TU: [&str; 12] = [
    "Mệnh",
    "Huynh Đệ",
    "Phu Thê",
    "Tử Tức",
    "Tài Bạch",
    "Tật Ách",
    "Thiên Di",
    "Nô Bộc",
    "Quan Lộc",
    "Điền Trạch",
    "Phúc Đức",
    "Phụ Mẫu",
];

/// `"Hóa Lộc"` → `"Lộc"`.
fn loai_hoa(t: &str) -> &str {
    t.strip_prefix("Hóa ").unwrap_or(t)
}

/// Tứ hóa theo năm sinh hay theo năm xem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Nam {
    Sinh,
    Luu,
}

/// Lớp CSS của nhãn hóa: `hoa-lộc`, `hoa-quyền`, `hoa-khoa`, `hoa-kỵ`; lưu niên thêm `luu` (viền đứt).
fn lop_hoa(loai: &str, nam: Nam) -> String {
    let l = loai.to_lowercase();
    match nam {
        Nam::Luu => format!("hoa luu hoa-{l}"),
        Nam::Sinh => format!("hoa hoa-{l}"),
    }
}

/// Sao chính hay sao phụ (sao phụ không có lời thì ghi "Sao phụ.").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoaiSao {
    Chinh,
    Phu,
}

/// Dữ liệu chung của một lá số.
struct Ctx<'a> {
    hz: &'a Value,
    sinh: HashMap<&'a str, &'a str>,
    luu: HashMap<&'a str, &'a str>,
    theo_chi: HashMap<&'a str, &'a Value>,
    chi_theo_ten: HashMap<&'a str, &'a str>,
    dai_han: &'a str,
    tieu_han: &'a str,
    thai_tue: &'a str,
}

impl<'a> Ctx<'a> {
    fn new(r: &'a Value) -> Self {
        let c = &r["chart"];
        let hz = &r["horoscope"];
        let hoa = |list: &'a [Value]| -> HashMap<&'a str, &'a str> {
            list.iter()
                .map(|x| (s(x, "star_han"), loai_hoa(s(x, "type"))))
                .collect()
        };
        let cung = ds(c, "palaces");
        Self {
            hz,
            sinh: hoa(ds(c, "year_sihua")),
            luu: hoa(ds(&hz["luu_nien_sihua"], "items")),
            theo_chi: cung.iter().map(|p| (s(p, "branch"), p)).collect(),
            chi_theo_ten: cung
                .iter()
                .map(|p| (s(p, "name_vi"), s(p, "branch")))
                .collect(),
            dai_han: s(&hz["dai_han"], "palace"),
            tieu_han: s(&hz["tieu_han"], "branch"),
            thai_tue: s(&hz["luu_nien"], "thai_tue"),
        }
    }

    /// Cung đối và hai cung tam hợp (theo chi) của một cung.
    fn ban(&self, p: &Value) -> Option<(&'a str, [&'a str; 2])> {
        let tp = &p["tam_phuong_tu_chinh"];
        let chi = |ten: &str| self.chi_theo_ten.get(ten).copied();
        let doi = chi(s(tp, "doi_cung"))?;
        let hop = ds(tp, "tam_hop");
        let h0 = chi(hop.first()?.as_str()?)?;
        let h1 = chi(hop.get(1)?.as_str()?)?;
        Some((doi, [h0, h1]))
    }

    fn nhan(&self, chi: &str) -> Vec<&'static str> {
        let mut m = Vec::new();
        if !self.dai_han.is_empty() && self.dai_han == chi {
            m.push("ĐH");
        }
        if !self.tieu_han.is_empty() && self.tieu_han == chi {
            m.push("TH");
        }
        if !self.thai_tue.is_empty() && self.thai_tue == chi {
            m.push("TT");
        }
        m
    }

    fn nam(&self) -> String {
        so_chu(self.hz, "query_lunar_year")
    }

    fn cung_ten(&self, ten: &str) -> Option<&'a Value> {
        self.chi_theo_ten
            .get(ten)
            .and_then(|c| self.theo_chi.get(c).copied())
    }
}

/// Nhãn tứ hóa của một sao (sinh niên tô nền, lưu niên viền đứt).
fn nhan_hoa(h: &mut Html, ctx: &Ctx<'_>, han: &str) {
    if let Some(l) = ctx.sinh.get(han) {
        h.the_chu("i", &[("class", &lop_hoa(l, Nam::Sinh))], l);
    }
    if let Some(l) = ctx.luu.get(han) {
        let title = format!("Lưu niên Hóa {l}");
        h.the_chu(
            "i",
            &[("class", &lop_hoa(l, Nam::Luu)), ("title", &title)],
            l,
        );
    }
}

fn dong_sao_nho(h: &mut Html, lop: &'static str, list: &[&Value]) {
    if list.is_empty() {
        return;
    }
    h.the("span", &[("class", lop)], |h| {
        for x in list {
            let viet = s(x, "tier") == "SACH_VIET";
            let mut tt: Vec<ThuocTinh<'_>> = Vec::new();
            if viet {
                tt.push(("class", "vn"));
            }
            let note = s(x, "note");
            if !note.is_empty() {
                tt.push(("title", note));
            }
            h.the("span", &tt, |h| {
                h.chu(s(x, "vi"));
                if viet {
                    h.the_chu("sup", &[("aria-label", "theo sách Việt")], "v");
                }
            });
        }
    });
}

/// Một ô trên lá số (nút: chạm để xem giải thích và tam phương tứ chính).
#[expect(
    clippy::too_many_lines,
    reason = "dựng HTML tuần tự theo bố cục của bản cũ"
)]
fn o_cung(h: &mut Html, ctx: &Ctx<'_>, p: &Value, hang: usize, cot: usize, chon: Option<&Value>) {
    let chi = s(p, "branch");
    let ten = s(p, "name_vi");
    let ban = ctx.ban(p);
    let mut lop = format!("cung r{hang} c{cot}");
    if ten == "Mệnh" {
        lop.push_str(" menh");
    }
    if let Some(sel) = chon.and_then(|c| ctx.ban(c).map(|b| (s(c, "branch"), b))) {
        if sel.0 == chi {
            lop.push_str(" is-sel");
        } else if sel.1.0 == chi {
            lop.push_str(" is-doi");
        } else if sel.1.1.contains(&chi) {
            lop.push_str(" is-hop");
        }
    }
    let la_chon = chon.is_some_and(|c| s(c, "branch") == chi);
    let doi = ban.map_or("", |b| b.0);
    let hop = ban.map_or_else(String::new, |b| b.1.join(","));
    h.the(
        "button",
        &[
            ("type", "button"),
            ("class", &lop),
            ("data-b", chi),
            ("data-cung", ten),
            ("data-doi", doi),
            ("data-hop", &hop),
            ("aria-pressed", if la_chon { "true" } else { "false" }),
        ],
        |h| {
            h.the("span", &[("class", "c-top")], |h| {
                h.the_chu("b", &[("class", "c-ten")], ten);
                if co(p, "is_than") {
                    h.the_chu("i", &[("class", "than-m")], "Thân");
                }
            });
            if co(p, "tuan") || co(p, "triet") {
                h.the("span", &[("class", "c-tk")], |h| {
                    if co(p, "tuan") {
                        h.the_chu("em", &[("class", "tk")], "Tuần");
                    }
                    if co(p, "triet") {
                        h.the_chu("em", &[("class", "tk")], "Triệt");
                    }
                });
            }
            h.the("span", &[("class", "c-sao")], |h| {
                for x in ds(p, "main_stars") {
                    let han = s(x, "han");
                    let lop = if ctx.sinh.contains_key(han) {
                        "sao co-hoa"
                    } else {
                        "sao"
                    };
                    h.the("span", &[("class", lop)], |h| {
                        h.chu(s(x, "vi"));
                        let sang = s(&x["brightness"], "vi");
                        if !sang.is_empty() {
                            h.the_chu("small", &[("class", "sang")], sang);
                        }
                        nhan_hoa(h, ctx, han);
                    });
                }
            });
            let phu = ds(p, "aux_stars");
            if !phu.is_empty() {
                h.the("span", &[("class", "c-phu")], |h| {
                    for x in phu {
                        let di_ban = co(x, "profile");
                        let han = s(x, "han");
                        let mut lop = String::new();
                        if di_ban {
                            lop.push_str("var");
                        }
                        if ctx.sinh.contains_key(han) {
                            lop.push_str(if lop.is_empty() { "co-hoa" } else { " co-hoa" });
                        }
                        let mut tt: Vec<ThuocTinh<'_>> = vec![("title", s(x, "vi"))];
                        if !lop.is_empty() {
                            tt.push(("class", &lop));
                        }
                        h.the("span", &tt, |h| {
                            h.chu(giai::bo_ngoac(s(x, "vi")));
                            if di_ban {
                                h.the_chu("sup", &[("aria-label", "dị bản")], "°");
                            }
                            nhan_hoa(h, ctx, han);
                        });
                    }
                });
            }
            let nho = ds(p, "minor_stars");
            let tap: Vec<&Value> = nho.iter().filter(|x| s(x, "group") == "tap_dieu").collect();
            let vong: Vec<&Value> = nho.iter().filter(|x| s(x, "group") != "tap_dieu").collect();
            dong_sao_nho(h, "c-nho", &tap);
            dong_sao_nho(h, "c-vong", &vong);
            let ts = s(p, "trang_sinh");
            if !ts.is_empty() {
                h.the_chu("span", &[("class", "c-ts")], ts);
            }
            h.the("span", &[("class", "c-bot")], |h| {
                h.the_chu("small", &[("class", "c-cc")], s(p, "can_chi_vi"));
                let dh = &p["dai_han"];
                if dh.is_object() {
                    h.the_chu(
                        "small",
                        &[("class", "c-dh")],
                        &format!("{}–{}", so_chu(dh, "age_start"), so_chu(dh, "age_end")),
                    );
                }
            });
            let mk = ctx.nhan(chi);
            if !mk.is_empty() {
                h.the_chu("b", &[("class", "c-mk mk")], &mk.join(" "));
            }
        },
    );
}

/// Thiên bàn ở giữa: ngày sinh âm lịch, cục, Mệnh, Thân, tứ hóa, năm xem, tứ hóa lưu niên.
fn thien_ban(h: &mut Html, ctx: &Ctx<'_>, r: &Value) {
    let c = &r["chart"];
    let cal = &r["calendar"];
    let am = &cal["lunar"];
    let hz = ctx.hz;
    h.the("div", &[("class", "ls-mid")], |h| {
        h.the_chu(
            "strong",
            &[("class", "ls-ngay")],
            &format!(
                "{}/{}{} {}, giờ {}",
                so_chu(am, "day"),
                so_chu(am, "month"),
                if co(am, "is_leap_month") {
                    " nhuận"
                } else {
                    ""
                },
                s(am, "year_can_chi_vi"),
                s(cal, "hour_branch_vi")
            ),
        );
        h.the("p", &[("class", "ls-big")], |h| {
            giai::chu(h, "Ngũ hành cục", s(&c["cuc"], "name_vi"));
        });
        h.the("p", &[], |h| {
            giai::chu(h, "Mệnh", "Mệnh");
            h.chu(&format!(" {} · ", s(&c["menh"], "branch_vi")));
            giai::chu(h, "Thân", "Thân cư");
            h.chu(&format!(" {}", s(&c["than"], "palace_vi")));
        });
        let sinh = ds(c, "year_sihua");
        if !sinh.is_empty() {
            h.the(
                "ul",
                &[("class", "ls-th"), ("aria-label", "Tứ hóa năm sinh")],
                |h| {
                    for x in sinh {
                        let l = loai_hoa(s(x, "type"));
                        h.the("li", &[], |h| {
                            h.chu(s(x, "star_vi"));
                            h.the_chu("i", &[("class", &lop_hoa(l, Nam::Sinh))], l);
                        });
                    }
                },
            );
        }
        if c["menh_chu"].is_object() {
            h.the("p", &[("class", "ls-chu")], |h| {
                giai::chu(h, "Mệnh chủ", "Mệnh chủ");
                h.chu(&format!(" {} · ", s(&c["menh_chu"], "vi")));
                giai::chu(h, "Thân chủ", "Thân chủ");
                h.chu(&format!(" {}", s(&c["than_chu"], "vi")));
            });
        }
        let nam = ctx.nam();
        if !nam.is_empty() {
            let mut dong = format!("Năm {nam} · {} tuổi", so_chu(hz, "nominal_age_tuoi_mu"));
            let dh = s(&hz["dai_han"], "palace_vi");
            if !dh.is_empty() {
                let _ = write!(dong, " · đại hạn {dh}");
            } else if s(&hz["dai_han"], "status") == "AFTER_LAST_DAI_HAN" {
                dong.push_str(" · đã đi hết 12 đại hạn");
            }
            if hz["tieu_han"].is_object() {
                let _ = write!(dong, " · tiểu hạn {}", s(&hz["tieu_han"], "palace_vi"));
            }
            h.the_chu("p", &[("class", "mu ls-nam")], &dong);
        }
        let luu = ds(&hz["luu_nien_sihua"], "items");
        if !luu.is_empty() {
            h.the(
                "ul",
                &[("class", "ls-th luu"), ("aria-label", "Tứ hóa lưu niên")],
                |h| {
                    for x in luu {
                        let l = loai_hoa(s(x, "type"));
                        h.the("li", &[], |h| {
                            h.chu(s(x, "star_vi"));
                            h.the_chu("i", &[("class", &lop_hoa(l, Nam::Luu))], l);
                        });
                    }
                },
            );
        }
    });
}

/// Lời thường của nhãn hóa, bỏ phần "Nhãn X: " ở đầu (như bản cũ).
fn loi_hoa(loai: &str) -> String {
    let tra = if loai == "Kỵ" { "Hóa Kỵ" } else { loai };
    let l = giai::loi(tra);
    match l.strip_prefix("Nhãn ").and_then(|r| r.split_once(": ")) {
        Some((tu, con)) if !tu.contains(' ') => con.to_owned(),
        _ => l.to_owned(),
    }
}

fn dong_hoa(h: &mut Html, ctx: &Ctx<'_>, han: &str) {
    let nam = ctx.nam();
    let nam = if nam.is_empty() {
        "đang xem".to_owned()
    } else {
        nam
    };
    if let Some(l) = ctx.sinh.get(han) {
        h.the("p", &[("class", "pc-hoa")], |h| {
            h.the_chu("i", &[("class", &lop_hoa(l, Nam::Sinh))], l);
            h.chu(&format!(" theo năm sinh: {}", loi_hoa(l)));
        });
    }
    if let Some(l) = ctx.luu.get(han) {
        h.the("p", &[("class", "pc-hoa")], |h| {
            h.the_chu("i", &[("class", &lop_hoa(l, Nam::Luu))], l);
            h.chu(&format!(" theo năm {nam}: {}", loi_hoa(l)));
        });
    }
}

fn sao_trong_the(h: &mut Html, ctx: &Ctx<'_>, x: &Value, kieu: LoaiSao) {
    h.the("li", &[], |h| {
        h.the("div", &[("class", "pc-star")], |h| {
            giai::sao(h, s(x, "vi"));
            if co(x, "profile") {
                h.the_chu("sup", &[("aria-label", "dị bản")], "°");
            }
            let b = &x["brightness"];
            if b.is_object() {
                h.the_chu(
                    "span",
                    &[("class", "pc-bright")],
                    &format!(" {} · bậc {}/7", s(b, "vi"), so_chu(b, "rank")),
                );
            }
        });
        let loi = giai::loi_sao(s(x, "vi"));
        let loi = if loi.is_empty() && kieu == LoaiSao::Phu {
            "Sao phụ."
        } else {
            loi
        };
        h.the_chu("p", &[], loi);
        dong_hoa(h, ctx, s(x, "han"));
    });
}

/// Bảng giải thích một ô (như `palaceCard`): nghĩa của ô, các sao, vận, các ô xem cùng.
#[expect(
    clippy::too_many_lines,
    reason = "dựng HTML tuần tự theo bố cục của bản cũ"
)]
fn the_cung(h: &mut Html, ctx: &Ctx<'_>, p: &Value, i: usize, thu_tu: &[&Value]) {
    let chi = s(p, "branch");
    let ten = s(p, "name_vi");
    let nam = ctx.nam();
    let nam_xem = if nam.is_empty() {
        "đang xem".to_owned()
    } else {
        nam.clone()
    };
    let lop = if ten == "Mệnh" { "pc is-sel" } else { "pc" };
    let nhan = format!("Ô {ten}");
    h.the(
        "article",
        &[("class", lop), ("data-b", chi), ("aria-label", &nhan)],
        |h| {
            let n = thu_tu.len();
            h.the("div", &[("class", "pc-nav")], |h| {
                if n > 1 {
                    let truoc = thu_tu[(i + n - 1) % n];
                    let sau = thu_tu[(i + 1) % n];
                    h.the_chu(
                        "button",
                        &[
                            ("type", "button"),
                            ("class", "nut-nho"),
                            ("data-chon", s(truoc, "branch")),
                        ],
                        &format!("‹ {}", s(truoc, "name_vi")),
                    );
                    h.the_chu(
                        "button",
                        &[
                            ("type", "button"),
                            ("class", "nut-nho"),
                            ("data-chon", s(sau, "branch")),
                        ],
                        &format!("{} ›", s(sau, "name_vi")),
                    );
                }
            });
            h.the("header", &[("class", "ct-h")], |h| {
                h.the("h2", &[("class", "ct-ten")], |h| giai::chu(h, ten, ten));
                h.the_chu("span", &[], s(p, "can_chi_vi"));
                let mk = ctx.nhan(chi);
                if !mk.is_empty() {
                    h.the_chu("b", &[("class", "mk")], &mk.join(" "));
                }
            });
            h.the_chu("p", &[("class", "pc-what")], giai::loi(ten));
            if co(p, "is_than") {
                h.the("p", &[], |h| {
                    giai::chu(h, "Thân", "Thân");
                    h.chu(&format!(" cũng ở ô này. {}", giai::loi("Thân")));
                });
            }
            if co(p, "tuan") {
                h.the_chu("p", &[("class", "pc-note")], giai::loi("Tuần"));
            }
            if co(p, "triet") {
                h.the_chu("p", &[("class", "pc-note")], giai::loi("Triệt"));
            }
            h.the_chu("h3", &[], "Sao chính");
            let chinh = ds(p, "main_stars");
            if chinh.is_empty() {
                h.the_chu("p", &[("class", "pc-hint")], "Ô này không có sao chính.");
            } else {
                h.the_chu(
                    "p",
                    &[("class", "pc-hint")],
                    "Bậc sáng từ 1 (Miếu, sáng nhất) tới 7 (Hãm, tối nhất).",
                );
                h.the("ul", &[("class", "pc-stars")], |h| {
                    for x in chinh {
                        sao_trong_the(h, ctx, x, LoaiSao::Chinh);
                    }
                });
            }
            let phu = ds(p, "aux_stars");
            if !phu.is_empty() {
                h.the_chu("h3", &[], "Sao phụ");
                h.the("ul", &[("class", "pc-stars aux")], |h| {
                    for x in phu {
                        sao_trong_the(h, ctx, x, LoaiSao::Phu);
                    }
                });
            }
            let nho = ds(p, "minor_stars");
            if !nho.is_empty() {
                h.the("details", &[("class", "pc-minor")], |h| {
                    h.the_chu("summary", &[], &format!("Sao nhỏ khác ({})", nho.len()));
                    h.the("ul", &[("class", "pc-stars minor")], |h| {
                        for x in nho {
                            h.the("li", &[], |h| {
                                h.the("div", &[("class", "pc-star")], |h| {
                                    giai::sao(h, s(x, "vi"));
                                    if s(x, "tier") == "SACH_VIET" {
                                        h.the_chu("sup", &[("aria-label", "theo sách Việt")], "v");
                                    }
                                });
                                h.the_chu("p", &[], giai::loi_sao(s(x, "vi")));
                            });
                        }
                    });
                });
            }
            h.the_chu("h3", &[], "Vận");
            let dh = &p["dai_han"];
            if dh.is_object() {
                h.the_chu(
                    "p",
                    &[],
                    &format!(
                        "Vận 10 năm của ô này: từ {} tới {} tuổi (tuổi mụ).",
                        so_chu(dh, "age_start"),
                        so_chu(dh, "age_end")
                    ),
                );
            }
            for m in ctx.nhan(chi) {
                let loi = match m {
                    "ĐH" if nam.is_empty() => "Đây là vận 10 năm đang đi.".to_owned(),
                    "ĐH" => format!("Đây là vận 10 năm đang đi (năm {nam})."),
                    "TH" => format!("Tiểu hạn năm {nam_xem} ở ô này."),
                    _ => format!("Thái Tuế năm {nam_xem} ở ô này."),
                };
                h.the("p", &[], |h| {
                    h.the_chu("b", &[("class", "mk")], m);
                    h.chu(&format!(" {loi}"));
                });
            }
            let ts = s(p, "trang_sinh");
            if !ts.is_empty() {
                h.the("p", &[], |h| {
                    h.chu("Vòng Tràng Sinh ở ô này: ");
                    giai::chu(h, "Tràng Sinh", ts);
                    h.chu(".");
                });
            }
            let tp = &p["tam_phuong_tu_chinh"];
            let doi = s(tp, "doi_cung");
            if !doi.is_empty() {
                h.the_chu("h3", &[], "Ô xem cùng");
                h.the("p", &[], |h| {
                    h.chu("Sách xét ô này cùng ô đối diện và hai ô tam hợp (");
                    giai::chu(h, "Tam phương tứ chính", "tam phương tứ chính");
                    h.chu("):");
                });
                h.the("div", &[("class", "chips pc-jumps")], |h| {
                    let hop = ds(tp, "tam_hop").iter().filter_map(Value::as_str);
                    for t in std::iter::once(doi).chain(hop) {
                        let chi = ctx.chi_theo_ten.get(t).copied().unwrap_or_default();
                        h.the_chu(
                            "button",
                            &[("type", "button"), ("class", "chip"), ("data-chon", chi)],
                            t,
                        );
                    }
                });
            }
            h.the_chu(
                "p",
                &[("class", "pc-foot")],
                "Đây là giải nghĩa từng chữ trên lá số, không phải lời đoán.",
            );
        },
    );
}

/// Ô Mệnh và chi của nó (nếu có).
fn chi_cua(ctx: &Ctx<'_>, ten: &str) -> String {
    ctx.chi_theo_ten
        .get(ten)
        .copied()
        .unwrap_or_default()
        .to_owned()
}

fn chon_cung(chi: &str) -> String {
    format!(".cung[data-b=\"{chi}\"]")
}

fn buoc(dich: &[String], loi: impl Into<String>, cau: Option<Cau>) -> Buoc {
    Buoc {
        dich: dich.join("|"),
        loi: loi.into(),
        cau,
    }
}

/// Các bước "Chỉ từng bước trên lá số" (như `tuviTour`).
fn buoc_cach_doc() -> Vec<Buoc> {
    let m = ".cung.menh".to_owned();
    vec![
        buoc(
            &[".laso".into()],
            "Lá số có 12 ô. Mỗi ô nói về một mảng đời: bản thân, anh em, vợ chồng, con cái, tiền bạc…",
            None,
        ),
        buoc(
            std::slice::from_ref(&m),
            "Bắt đầu từ ô Mệnh, ô có viền đậm. Ô này nói về chính người xem.",
            None,
        ),
        buoc(
            &[format!("{m} .c-sao")],
            "Chữ đậm là sao chính. Chữ nhỏ bên cạnh cho biết sao sáng hay tối ở ô này: Miếu sáng nhất, Hãm tối nhất.",
            None,
        ),
        buoc(
            &[".laso .co-hoa".into()],
            "Nhãn màu tính theo năm sinh: Lộc (tiền bạc, thuận lợi), Quyền (quyền hành), Khoa (danh tiếng, học hành), Kỵ (vướng mắc).",
            None,
        ),
        buoc(
            &[format!("{m} .c-phu")],
            "Chữ thường bên dưới là sao phụ, đi kèm sao chính.",
            None,
        ),
        buoc(
            &[format!("{m} .c-bot")],
            "Số như 5–14 là vận 10 năm theo tuổi. Ô có nhãn ĐH là vận đang đi, TH là năm đang xem.",
            None,
        ),
        buoc(
            &[".ls-mid".into()],
            "Ô giữa ghi ngày sinh âm lịch và năm đang xem.",
            None,
        ),
        buoc(
            &[m],
            "Chạm một ô bất kỳ để đọc giải thích của ô đó. Chạm chữ có gạch chấm để xem nghĩa của chữ.",
            None,
        ),
    ]
}

/// Các bước "Đọc theo thứ tự sách dặn" (như `tuviDoc`, Toàn Thư quyển 3, bài 論男女命同異).
#[expect(
    clippy::too_many_lines,
    reason = "dựng HTML tuần tự theo bố cục của bản cũ"
)]
fn buoc_sach_dan(ctx: &Ctx<'_>, r: &Value) -> Vec<Buoc> {
    let cell = |ten: &str| {
        let chi = chi_cua(ctx, ten);
        if chi.is_empty() {
            String::new()
        } else {
            chon_cung(&chi)
        }
    };
    let ke = |ten: &str| {
        let sao: Vec<String> = ctx.cung_ten(ten).map_or_default(|p| {
            ds(p, "main_stars")
                .iter()
                .map(|x| {
                    let b = s(&x["brightness"], "vi");
                    if b.is_empty() {
                        s(x, "vi").to_owned()
                    } else {
                        format!("{} ({b})", s(x, "vi"))
                    }
                })
                .collect()
        });
        if sao.is_empty() {
            format!("{ten} không có sao chính")
        } else {
            format!("{ten} có {}", sao.join(", "))
        }
    };
    let than = ds(&r["chart"], "palaces").iter().find(|p| co(p, "is_than"));
    let gioi = s(&r["normalized_input"], "sex").to_lowercase();
    let nu = matches!(gioi.as_str(), "f" | "female" | "女" | "nữ");
    let mut b1 = vec![cell("Mệnh")];
    if let Some(t) = than {
        b1.push(cell(s(t, "name_vi")));
    }
    let loi1 = format!(
        "Xem Mệnh và Thân trước. Ô {}.{} Miếu, Vượng là sao sáng; Hãm là sao tối.",
        ke("Mệnh"),
        than.map_or_else(String::new, |t| format!(
            " Thân nằm ở ô {}.",
            s(t, "name_vi")
        ))
    );
    let phuc = format!(
        "Xem ô Phúc Đức, nói về phúc phần và đời sống tinh thần. Ô {}.",
        ke("Phúc Đức")
    );
    let mut ds_buoc = if nu {
        vec![
            buoc(
                &b1,
                loi1,
                Some(("女命先看身命吉凶", "Với nữ, trước hết xem Mệnh và Thân", Q3)),
            ),
            buoc(
                &[cell("Phúc Đức")],
                phuc,
                Some(("次看福德宫吉凶", "Kế đó xem ô Phúc Đức", Q3)),
            ),
            buoc(
                &[cell("Phu Thê")],
                format!("Xem ô Phu Thê, chuyện vợ chồng. Ô {}.", ke("Phu Thê")),
                Some(("三看夫君", "Thứ ba xem ô chồng", Q3)),
            ),
            buoc(
                &[cell("Tử Tức"), cell("Tài Bạch"), cell("Điền Trạch")],
                "Xem ba ô Tử Tức (con cái), Tài Bạch (tiền bạc), Điền Trạch (nhà đất).",
                Some((
                    "四看子媳财帛田宅",
                    "Thứ tư xem con cái, dâu rể, tiền bạc, nhà đất",
                    Q3,
                )),
            ),
        ]
    } else {
        vec![
            buoc(
                &b1,
                loi1,
                Some(("男命先看身命", "Với nam, trước hết xem Mệnh và Thân", Q3)),
            ),
            buoc(
                &[cell("Tài Bạch"), cell("Quan Lộc"), cell("Thiên Di")],
                "Xem ba ô chiếu về Mệnh: Tài Bạch (tiền bạc), Quan Lộc (công việc), Thiên Di (ra ngoài). Sao sáng là tốt. Sao tối lại thêm sao dữ là xấu.",
                Some((
                    "次看财帛宫禄迁移，俱要庙旺为吉，落陷聚凶为凶",
                    "Kế đó xem Tài Bạch, Quan Lộc, Thiên Di: đều cần sao sáng mới tốt; sao tối lại tụ sao dữ thì xấu",
                    Q3,
                )),
            ),
            buoc(
                &[cell("Phúc Đức")],
                phuc,
                Some(("三看福德", "Thứ ba xem ô Phúc Đức", Q3)),
            ),
            buoc(
                &[cell("Điền Trạch"), cell("Nô Bộc"), cell("Tật Ách")],
                "Xem tiếp Điền Trạch (nhà đất), Nô Bộc (bạn bè, người giúp việc), Tật Ách (sức khỏe).",
                Some((
                    "又看田宅奴仆疾厄宫吉凶",
                    "Lại xem Điền Trạch, Nô Bộc, Tật Ách",
                    Q3,
                )),
            ),
        ]
    };
    let ten_chi = |chi: &str| {
        ctx.theo_chi
            .get(chi)
            .map_or("", |p| s(p, "name_vi"))
            .to_owned()
    };
    let o = |chi: &str| {
        if chi.is_empty() {
            String::new()
        } else {
            chon_cung(chi)
        }
    };
    // Trẻ chưa tới tuổi khởi hạn và người đã hết 12 đại hạn không có ô ĐH.
    if !ctx.dai_han.is_empty() {
        ds_buoc.push(buoc(
            &[o(ctx.dai_han)],
            format!(
                "Xem vận 10 năm đang đi: ô {}, có nhãn ĐH. Đọc ô này như đã đọc ô Mệnh.",
                ten_chi(ctx.dai_han)
            ),
            Some((
                "如宫分星缠全吉庙旺得地，无擎羊陀罗火铃空劫者，主十年安静",
                "Ô của vận toàn sao tốt, sáng, không có sáu sao dữ thì mười năm yên ổn",
                Q3,
            )),
        ));
    }
    ds_buoc.push(buoc(
        &[o(ctx.tieu_han), o(ctx.thai_tue)],
        if ctx.tieu_han.is_empty() {
            format!(
                "Sau cùng xem năm đang xem: ô có nhãn TT ({}). Nhãn viền đứt là tứ hóa của riêng năm ấy.",
                ten_chi(ctx.thai_tue)
            )
        } else {
            format!(
                "Sau cùng xem năm đang xem: ô có nhãn TH ({}) và ô có nhãn TT ({}). Nhãn viền đứt là tứ hóa của riêng năm ấy.",
                ten_chi(ctx.tieu_han),
                ten_chi(ctx.thai_tue)
            )
        },
        Some((
            "加凑大小岁月日时五者参详吉凶推断",
            "Gộp vận 10 năm, vận năm, Thái Tuế, tháng, ngày, giờ mà xét rồi mới luận",
            Q3,
        )),
    ));
    ds_buoc.push(buoc(
        &[".laso".into()],
        "Đọc đủ các bước rồi mới gộp lại. Chạm một ô bất kỳ để đọc nghĩa từng sao trong ô đó.",
        None,
    ));
    for b in &mut ds_buoc {
        b.dich = b
            .dich
            .split('|')
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join("|");
    }
    ds_buoc.retain(|b| !b.dich.is_empty());
    ds_buoc
}

/// Thẻ "Dễ hiểu lầm (4)".
fn de_hieu_lam(h: &mut Html) {
    h.the("details", &[("class", "faq doc-sai")], |h| {
        h.the_chu(
            "summary",
            &[],
            &format!("Dễ hiểu lầm ({})", huong_dan::DE_HIEU_LAM.len()),
        );
        for (hoi, dap, cau) in huong_dan::DE_HIEU_LAM {
            h.the("details", &[], |h| {
                h.the_chu("summary", &[], hoi);
                h.the_chu("p", &[], dap);
                super::cau_sach(h, cau);
            });
        }
    });
}

/// Ba cách xem: Gọn, Đủ sao (khi có sao nhỏ), Đọc từng ô. CSS đổi cách xem theo nút đang chọn (chạy cả
/// khi không có JavaScript); `la-so.js` nhớ lựa chọn (khóa `khk-laso-full` như bản cũ).
fn che_do(h: &mut Html, cac: &[(&str, &str)]) {
    h.the(
        "div",
        &[
            ("class", "seg ls-che-do"),
            ("role", "radiogroup"),
            ("aria-label", "Cách xem lá số"),
        ],
        |h| {
            for (gt, chu) in cac {
                h.the("label", &[], |h| {
                    let mut tt: Vec<ThuocTinh<'_>> =
                        vec![("type", "radio"), ("name", "tuvi-mode"), ("value", gt)];
                    if *gt == "0" {
                        tt.push(("checked", "checked"));
                    }
                    h.the_rong("input", &tt);
                    h.the_chu("span", &[], chu);
                });
            }
        },
    );
}

/// Thẻ Tử Vi (kết quả `/api/tu-vi` đã `ok`).
#[expect(
    clippy::too_many_lines,
    reason = "dựng HTML tuần tự theo bố cục của bản cũ"
)]
pub(crate) fn pane(h: &mut Html, r: &Value) {
    let ctx = Ctx::new(r);
    let c = &r["chart"];
    let cung = ds(c, "palaces");
    let co_sao_nho = cung.iter().any(|p| !ds(p, "minor_stars").is_empty());
    let menh = cung.iter().find(|p| s(p, "name_vi") == "Mệnh");
    h.the("div", &[("class", "help-pair")], |h| {
        the_huong_dan(h, &huong_dan::TU_VI, |h| {
            h.the("div", &[("class", "help-actions")], |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut-phu"),
                        ("data-tour-chay", "tv-buoc"),
                    ],
                    "Chỉ từng bước trên lá số",
                );
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    "Muốn đọc lần lượt từng ô bằng chữ, chọn Đọc từng ô ở dưới.",
                );
            });
        });
        the_huong_dan(h, &huong_dan::TU_VI_DOC, |h| {
            h.the("div", &[("class", "help-actions")], |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut-phu"),
                        ("data-tour-chay", "tv-doc"),
                    ],
                    "Đọc theo thứ tự sách dặn",
                );
            });
            de_hieu_lam(h);
        });
    });
    let mut cach = vec![("0", "Gọn")];
    if co_sao_nho {
        cach.push(("1", "Đủ sao"));
    }
    cach.push(("2", "Đọc từng ô"));
    che_do(h, &cach);
    h.the("div", &[("class", "ls-wrap")], |h| {
        h.the("div", &[("class", "ls-trai")], |h| {
            h.the(
                "div",
                &[
                    (
                        "class",
                        if menh.is_some() {
                            "laso has-sel"
                        } else {
                            "laso"
                        },
                    ),
                    ("role", "group"),
                    ("aria-label", "Lá số 12 ô"),
                ],
                |h| {
                    h.chen_html_khong_thoat("<svg class=\"ls-lines\" aria-hidden=\"true\"></svg>");
                    for (hang, dong) in BO_TRI.iter().enumerate() {
                        for (cot, o) in dong.iter().enumerate() {
                            match o {
                                Some(chi) => {
                                    if let Some(p) = ctx.theo_chi.get(chi) {
                                        o_cung(h, &ctx, p, hang + 1, cot + 1, menh);
                                    }
                                }
                                None if hang == 1 && cot == 1 => thien_ban(h, &ctx, r),
                                None => {}
                            }
                        }
                    }
                },
            );
            h.the("p", &[("class", "legend")], |h| {
                h.the("span", &[], |h| {
                    h.chu("ĐH ");
                    giai::chu(h, "Đại hạn", "đại hạn");
                    h.chu(" · TH ");
                    giai::chu(h, "Tiểu hạn", "tiểu hạn");
                    h.chu(" · TT ");
                    giai::chu(h, "Thái Tuế", "Thái Tuế");
                });
                if !ds(&ctx.hz["luu_nien_sihua"], "items").is_empty() {
                    h.the("span", &[], |h| {
                        h.chu("Viền đứt: ");
                        giai::chu(h, "Tứ hóa lưu niên", "tứ hóa lưu niên");
                    });
                }
                h.the_chu(
                    "span",
                    &[("class", "pick-note")],
                    "Chạm một ô để đọc giải thích và xem tam phương tứ chính",
                );
                if cung
                    .iter()
                    .any(|p| ds(p, "aux_stars").iter().any(|x| co(x, "profile")))
                {
                    h.the("span", &[("class", "var-note")], |h| {
                        giai::chu(h, "Dị bản", "° dị bản");
                    });
                }
                if cung.iter().any(|p| {
                    ds(p, "minor_stars")
                        .iter()
                        .any(|x| s(x, "tier") == "SACH_VIET")
                }) {
                    h.the("span", &[("class", "vn-note")], |h| {
                        giai::chu(h, "Sách Việt", "ᵛ sách Việt");
                    });
                }
            });
        });
        let thu_tu: Vec<&Value> = THU_TU.iter().filter_map(|t| ctx.cung_ten(t)).collect();
        h.the(
            "aside",
            &[
                ("class", "lg ct"),
                ("aria-label", "Giải thích từng ô"),
                ("aria-live", "polite"),
            ],
            |h| {
                h.the(
                    "span",
                    &[("class", "lg__lens"), ("aria-hidden", "true")],
                    |_| {},
                );
                h.the_chu(
                    "p",
                    &[("class", "pc-list-hint mu")],
                    "Đọc lần lượt từ ô Mệnh. Mỗi ô ghi nghĩa của ô, các sao trong ô và vận 10 năm.",
                );
                for (i, p) in thu_tu.iter().enumerate() {
                    the_cung(h, &ctx, p, i, &thu_tu);
                }
            },
        );
    });
    ghi_chu(h, r);
    tour(h, "tv-buoc", "Cách đọc lá số, từng bước", &buoc_cach_doc());
    tour(
        h,
        "tv-doc",
        "Đọc lá số theo thứ tự sách dặn",
        &buoc_sach_dan(&ctx, r),
    );
}

#[cfg(test)]
mod tests {
    use super::{Nam, loai_hoa, lop_hoa};

    #[test]
    fn nhan_hoa() {
        assert_eq!(loai_hoa("Hóa Kỵ"), "Kỵ");
        assert_eq!(lop_hoa("Lộc", Nam::Sinh), "hoa hoa-lộc");
        assert_eq!(lop_hoa("Kỵ", Nam::Luu), "hoa luu hoa-kỵ");
    }
}
