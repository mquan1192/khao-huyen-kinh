//! Trang Lá số (`/la-so`, bản D2): nhập ngày giờ sinh một lần, xem Tử Vi, Bát Tự, Sổ vận mệnh; hướng
//! dẫn đọc theo thứ tự; xuất Markdown. Nội dung giữ như bản cũ (`app-laso.js`,
//! `app-render.js`, `huong-dan.js`, `xuat-md.js`), trình bày lại theo D2.
//!
//! - [`trang`]: trang `GET /la-so` (biểu mẫu, thẻ Cách dùng, chỗ chèn kết quả).
//! - [`ket_qua`]: đoạn `POST /phan/la-so` (ba thẻ Tử Vi, Bát Tự, Sổ, thanh xuất Markdown).
//! - [`ket_qua_khong_gio`]: như trên khi không rõ giờ sinh (Bát Tự ba trụ).
//! - [`so`]: đoạn `POST /phan/so` (Sổ vận mệnh, tải khi mở thẻ Sổ).
//!
//! Dữ liệu là JSON của `/api/tu-vi`, `/api/bat-tu`, `/api/van-menh?format=md` cho cùng đầu vào
//! ([`Nhap`]). Trang chỉ trình bày, không tính lại.

mod bat_tu;
mod giai;
mod huong_dan;
mod khong_gio;
mod luu;
mod nhap;
mod so_md;
mod tu_vi;

use serde_json::Value;

pub use khong_gio::ket_qua as ket_qua_khong_gio;
pub use luu::LuuSo;
pub use nhap::{NAM_MAX, NAM_MIN, Nhap, NhapNgay, TyMuon};

use crate::dung_chung::bo_ma_may;
use crate::giai_nghia;
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, Man, bieu_tuong};
use crate::o_ngay::{ONgay, o_ngay};
use huong_dan::{Cau, The};

pub(crate) fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn ds<'v>(v: &'v Value, k: &str) -> &'v [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or_default(Vec::as_slice)
}

/// Giá trị đúng theo JavaScript (`!!x`) cho các trường cờ.
pub(crate) fn co(v: &Value, k: &str) -> bool {
    match v.get(k) {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(x)) => !x.is_empty(),
        Some(_) => true,
    }
}

/// Số của một trường (chuỗi rỗng khi không có), như JavaScript in số.
pub(crate) fn so_chu(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(x)) => x.clone(),
        _ => String::new(),
    }
}

/// Nút chữ Hán (chạm để xem âm Hán Việt và nghĩa); `lop` là lớp CSS thêm.
pub(crate) fn han(h: &mut Html, chu: &str, lop: &str) {
    if chu.is_empty() {
        return;
    }
    let lop = if lop.is_empty() {
        "han".to_owned()
    } else {
        format!("han {lop}")
    };
    h.the_chu(
        "button",
        &[
            ("type", "button"),
            ("class", &lop),
            ("data-h", chu),
            ("lang", crate::dung_chung::ma_han(chu)),
        ],
        chu,
    );
}

/// Câu sách: chữ Hán (chạm để xem nghĩa từng chữ), nghĩa và chỗ trích.
pub(crate) fn cau_sach(h: &mut Html, (chu, nghia, nguon): Cau) {
    h.the("blockquote", &[("class", "cau")], |h| {
        han(h, chu, "cau-han");
        h.the_chu("small", &[], &format!("{nghia} ({nguon})"));
        crate::dung_chung::ghi_chu_gian(h, chu);
    });
}

/// Thẻ hướng dẫn gấp được (`details`); `them` ghi phần thêm sau các bước. Lần đầu vào trang `la-so.js`
/// mở sẵn trên màn rộng (khóa `khk.help.<mã>` như bản cũ).
pub(crate) fn the_huong_dan(h: &mut Html, the: &The, them: impl FnOnce(&mut Html)) {
    h.the(
        "details",
        &[("class", "wg huong"), ("data-help", the.ma)],
        |h| {
            h.the("summary", &[], |h| {
                h.the("span", &[("class", "huong-q")], |h| bieu_tuong(h, "i-ve"));
                h.chu(the.tieu_de);
            });
            h.the("ol", &[], |h| {
                for b in the.buoc {
                    h.the_chu("li", &[], b);
                }
            });
            them(h);
            if !the.hoi.is_empty() {
                h.the("details", &[("class", "faq")], |h| {
                    h.the_chu(
                        "summary",
                        &[],
                        &format!("Câu hỏi hay gặp ({})", the.hoi.len()),
                    );
                    for (hoi, dap) in the.hoi {
                        h.the("details", &[], |h| {
                            h.the_chu("summary", &[], hoi);
                            h.the_chu("p", &[], dap);
                        });
                    }
                });
            }
        },
    );
}

/// Ghi chú của engine (`"MA_MAY: câu"` hoặc `"[Môn] MA_MAY: câu"`): chỉ in câu (viết hoa chữ đầu, giữ
/// tên môn), mã máy để ở `title` (như `warnText` của bản cũ).
pub(crate) fn ghi_chu_dong(x: &str) -> (String, &str) {
    let (mon, than) = match x.strip_prefix('[').and_then(|r| r.split_once("] ")) {
        Some((m, r)) => (Some(m), r),
        None => (None, x),
    };
    let Some((ma, cau)) = than.split_once(": ") else {
        return (x.to_owned(), "");
    };
    let la_ma = ma.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && ma
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !la_ma || ma.len() < 2 {
        return (x.to_owned(), "");
    }
    let mut cs = cau.chars();
    let hoa: String = cs.next().map_or_default(|c| c.to_uppercase().collect());
    let cau = format!("{hoa}{}", cs.as_str());
    (
        mon.map_or_else(|| cau.clone(), |m| format!("{m}: {cau}")),
        ma,
    )
}

/// Mục "Ghi chú nguồn (N)" (gập sẵn).
pub(crate) fn ghi_chu(h: &mut Html, r: &Value) {
    let w = ds(r, "warnings");
    if w.is_empty() {
        return;
    }
    h.the("details", &[("class", "ghi-chu")], |h| {
        h.the_chu("summary", &[], &format!("Ghi chú nguồn ({})", w.len()));
        h.the("ul", &[], |h| {
            for x in w {
                let chu = x.as_str().map_or_else(|| x.to_string(), str::to_owned);
                let chu = bo_ma_may(&chu);
                let (cau, ma) = ghi_chu_dong(&chu);
                let tt: Vec<ThuocTinh<'_>> = if ma.is_empty() {
                    vec![]
                } else {
                    vec![("title", ma)]
                };
                h.the_chu("li", &tt, &cau);
            }
        });
    });
}

/// Câu có tên trường máy (`TECH` của bản cũ: `a_b`, `YYYY`, `JSON`, `--x`, `action`, `year`).
fn ky_thuat(cau: &str) -> bool {
    let b = cau.as_bytes();
    let thuong = |c: u8| c.is_ascii_lowercase();
    let gach = b
        .windows(3)
        .any(|w| thuong(w[0]) && w[1] == b'_' && (thuong(w[2]) || w[2] == b'_'));
    let lenh = b
        .windows(3)
        .any(|w| w[0] == b'-' && w[1] == b'-' && thuong(w[2]));
    let tu = cau
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|w| w == "action" || w == "year");
    gach || lenh || tu || cau.contains("YYYY") || cau.contains("JSON")
}

/// Lời báo dễ hiểu cho lỗi có tên trường máy (`friendly` của bản cũ).
fn loi_de_hieu(ma: &str, cau: &str) -> String {
    if !ky_thuat(cau) {
        return cau.to_owned();
    }
    match ma {
        "DATE_RANGE_REQUIRED" => "chọn ngày bắt đầu và ngày kết thúc",
        "DATE_RANGE_INVALID" => {
            "khoảng ngày chưa đúng: ngày kết thúc phải sau ngày bắt đầu và không quá 400 ngày"
        }
        "DATE_INVALID" => "ngày chưa đúng, chọn lại ngày, tháng, năm",
        "BIRTH_DATE_REQUIRED" => "thiếu ngày sinh dương lịch của một người",
        "PERSON_INVALID" => "thông tin một người chưa đủ, kiểm lại tên, ngày sinh, vai",
        "YEAR_INVALID" => "năm sinh âm lịch chưa đúng, gõ đủ 4 số",
        "ACTION_UNKNOWN" => "chưa chọn việc cần xem",
        _ => "dữ liệu nhập chưa đúng, kiểm lại các ô rồi thử lại",
    }
    .to_owned()
}

/// Thẻ "Chưa tính được" cho kết quả `ok: false` của một môn (lời báo, các câu hỏi `ask_user`).
pub(crate) fn loi_tinh(h: &mut Html, r: &Value) {
    let e = &r["error"];
    let cau = loi_de_hieu(s(e, "code"), &bo_ma_may(s(e, "message")));
    let mut cs = cau.chars();
    let cau: String = match cs.next() {
        Some(c) => c.to_uppercase().chain(cs).collect(),
        None => "Lỗi không rõ".to_owned(),
    };
    h.the(
        "div",
        &[("class", "loi"), ("role", "alert"), ("title", s(e, "code"))],
        |h| {
            h.the_chu("strong", &[], "Chưa tính được");
            h.the_chu("p", &[], &cau);
            let hoi = ds(r, "ask_user");
            if !hoi.is_empty() {
                h.the("ul", &[], |h| {
                    for q in hoi {
                        h.the_chu("li", &[], &bo_ma_may(q.as_str().unwrap_or_default()));
                    }
                });
            }
        },
    );
}

/// Một bước của phần chỉ từng bước: chỗ chỉ (bộ chọn CSS trong thẻ, cách nhau `|`), lời chỉ, câu sách.
pub(crate) struct Buoc {
    pub(crate) dich: String,
    pub(crate) loi: String,
    pub(crate) cau: Option<Cau>,
}

/// Các bước để `la-so.js` chạy phần chỉ từng bước (`<template data-tour>`, không hiện khi chưa chạy).
pub(crate) fn tour(h: &mut Html, ma: &str, nhan: &str, buoc: &[Buoc]) {
    h.the("template", &[("data-tour", ma), ("data-nhan", nhan)], |h| {
        for b in buoc {
            let mut tt: Vec<ThuocTinh<'_>> = vec![("data-dich", &b.dich)];
            if let Some((chu, nghia, nguon)) = b.cau {
                tt.extend([("data-qh", chu), ("data-qv", nghia), ("data-qs", nguon)]);
            }
            h.the_chu("li", &tt, &b.loi);
        }
    });
}

/// Dựng cả trang Lá số; `ket_qua` là đoạn đã dựng (biểu mẫu gửi không có JavaScript).
pub fn trang(bc: &BoiCanh<'_>, nam_nay: i32, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::LaSo, |h| noi_dung(h, bc, nam_nay, ket_qua))
}

fn chon(h: &mut Html, ten: &'static str, nhan: &str, cac: &[(&str, &str)]) {
    h.the("fieldset", &[("class", "o")], |h| {
        h.the_chu("legend", &[], nhan);
        h.the("div", &[("class", "chon")], |h| {
            for (i, (gt, chu)) in cac.iter().enumerate() {
                h.the("label", &[], |h| {
                    let mut tt: Vec<ThuocTinh<'_>> =
                        vec![("type", "radio"), ("name", ten), ("value", gt)];
                    if i == 0 {
                        tt.push(("checked", "checked"));
                    }
                    h.the_rong("input", &tt);
                    h.the_chu("span", &[], chu);
                });
            }
        });
    });
}

/// Giờ sinh có được để trống không.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GioSinh {
    /// Phải có giờ.
    BatBuoc,
    /// Thêm ô chọn "Không rõ giờ sinh" (`kg`). Ô giờ không gắn `required` (không có JavaScript vẫn gửi
    /// được); máy chủ báo lỗi nếu cả hai đều trống.
    ChoThieu,
}

/// Các ô ngày giờ sinh (`cal`, `d`, `m`, `y`, `leap`, `t`, `g`, `late`), dùng chung với phần Thử mù.
pub(crate) fn cac_o_ngay_sinh(h: &mut Html, gio: GioSinh) {
    chon(
        h,
        "cal",
        "Lịch",
        &[("solar", "Dương lịch"), ("lunar", "Âm lịch")],
    );
    h.the("fieldset", &[("class", "o o-ngay")], |h| {
        h.the_chu("legend", &[], "Ngày sinh");
        o_ngay(
            h,
            &ONgay {
                ten: ("d", "m", Some("y")),
                nhan: "Ngày sinh",
                lich: ("cal", "lunar"),
                bat_buoc: true,
            },
        );
    });
    h.the("label", &[("class", "o o-nhuan")], |h| {
        h.the_rong(
            "input",
            &[("type", "checkbox"), ("name", "leap"), ("value", "1")],
        );
        h.the_chu("span", &[], "Tháng nhuận");
    });
    h.the("label", &[("class", "o o-gio")], |h| {
        h.the_chu("span", &[], "Giờ sinh");
        let mut tt: Vec<ThuocTinh<'_>> = vec![("type", "time"), ("name", "t")];
        if gio == GioSinh::ChoThieu {
            tt.extend([("data-can", "1"), ("data-loi", nhap::THIEU_GIO)]);
        } else {
            tt.push(("required", "required"));
        }
        h.the_rong("input", &tt);
    });
    if gio == GioSinh::ChoThieu {
        h.the("label", &[("class", "o o-kg")], |h| {
            h.the_rong(
                "input",
                &[("type", "checkbox"), ("name", "kg"), ("value", "1")],
            );
            h.the("span", &[], |h| {
                h.the_chu("b", &[], "Không rõ giờ sinh");
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    "Vẫn xem được Bát Tự, trừ trụ giờ",
                );
            });
        });
    }
    chon(h, "g", "Giới tính", &[("nam", "Nam"), ("nữ", "Nữ")]);
    h.the("label", &[("class", "o o-ty")], |h| {
        h.the_chu("span", &[], "Sinh 23:00–23:59 thì");
        h.the("select", &[("name", "late")], |h| {
            for (gt, chu) in [
                ("", "(chọn)"),
                ("next_day", "tính sang ngày hôm sau"),
                ("same_day", "giữ ngày cũ"),
            ] {
                h.the_chu("option", &[("value", gt)], chu);
            }
        });
    });
}

/// Biểu mẫu ngày giờ sinh (các ô như bản cũ: `cal`, `d`, `m`, `y`, `leap`, `t`, `g`, `late`, `qy`, `utc`).
fn bieu_mau(h: &mut Html, bc: &BoiCanh<'_>, nam_nay: i32) {
    let action = bc.lien_ket("phan/la-so");
    h.the(
        "form",
        &[
            ("class", "wg ls-form"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", ""),
            ("data-dich", "#ket-qua"),
            ("aria-label", "Ngày giờ sinh"),
        ],
        |h| {
            cac_o_ngay_sinh(h, GioSinh::ChoThieu);
            h.the("details", &[("class", "o-them")], |h| {
                h.the_chu("summary", &[], "Tùy chọn");
                h.the("div", &[("class", "o-them-l")], |h| {
                    let nam = nam_nay.to_string();
                    let (lo, hi) = (NAM_MIN.to_string(), NAM_MAX.to_string());
                    h.the("label", &[("class", "o")], |h| {
                        h.the_chu("span", &[], "Năm xem");
                        h.the_rong(
                            "input",
                            &[
                                ("type", "number"),
                                ("name", "qy"),
                                ("inputmode", "numeric"),
                                ("min", &lo),
                                ("max", &hi),
                                ("value", &nam),
                            ],
                        );
                    });
                    h.the("label", &[("class", "o")], |h| {
                        h.the_chu("span", &[], "Múi giờ (UTC+)");
                        h.the_rong(
                            "input",
                            &[
                                ("type", "number"),
                                ("name", "utc"),
                                ("inputmode", "decimal"),
                                ("min", "-12"),
                                ("max", "14"),
                                ("step", "0.5"),
                                ("value", "7"),
                            ],
                        );
                    });
                });
            });
            h.the("div", &[("class", "nut")], |h| {
                h.the_chu(
                    "button",
                    &[("type", "submit"), ("class", "nut-chinh")],
                    "Xem lá số",
                );
            });
        },
    );
}

/// Nội dung `<main>` của trang Lá số.
pub fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, nam_nay: i32, ket_qua: Option<&str>) {
    h.the(
        "section",
        &[
            ("class", "scr la-so"),
            ("aria-labelledby", "h-ls"),
            ("data-man", "la-so"),
        ],
        |h| {
            h.the("header", &[("class", "tieu ls-gt")], |h| {
                h.the_chu("h1", &[("id", "h-ls")], "Xem lá số");
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Nhập ngày giờ sinh một lần, xem Tử Vi, Bát Tự và Sổ vận mệnh. Không rõ giờ sinh vẫn xem được Bát Tự.",
                );
            });
            h.the("div", &[("class", "ls-nhap")], |h| {
                bieu_mau(h, bc, nam_nay);
                giai_nghia::the(h, &giai_nghia::LA_SO);
                h.the("p", &[("class", "mu ls-thu")], |h| {
                    h.the_chu("span", &[], "Muốn biết lá số có nhận ra mình không?");
                    h.chu(" ");
                    let dich = format!("{}#thu-mu", bc.lien_ket("khoa-hoc"));
                    h.the_chu("a", &[("href", &dich)], "Thử mù trước khi xem");
                });
            });
            h.the("div", &[("id", "ket-qua"), ("class", "ket-qua")], |h| {
                if let Some(html) = ket_qua {
                    h.chen_html_khong_thoat(html);
                }
            });
        },
    );
}

const THE: [(&str, &str); 3] = [("tv", "Tử Vi"), ("bt", "Bát Tự"), ("so", "Sổ")];

/// Đầu kết quả: dòng người xem, nút Sửa, hàng thẻ (`mo` là thẻ mở sẵn).
fn dau_kq(h: &mut Html, ai: &str, dong_am: &str, mo: &str, luu: impl FnOnce(&mut Html)) {
    h.the("div", &[("class", "ls-dau")], |h| {
        h.the("div", &[("class", "tieu")], |h| {
            h.the_chu(
                "h2",
                &[("class", "ls-ai"), ("id", "h-kq"), ("tabindex", "-1")],
                ai,
            );
            h.the_chu("p", &[("class", "mu")], dong_am);
        });
        h.the_chu(
            "button",
            &[("type", "button"), ("class", "nut-phu"), ("data-sua", "")],
            "Sửa",
        );
    });
    luu(h);
    h.the(
        "div",
        &[
            ("class", "sub ls-tab"),
            ("role", "tablist"),
            ("aria-label", "Môn"),
        ],
        |h| {
            for (k, ten) in THE {
                let id = format!("tab-{k}");
                let pane = format!("ls-{k}");
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("role", "tab"),
                        ("id", &id),
                        ("aria-controls", &pane),
                        ("aria-selected", if k == mo { "true" } else { "false" }),
                        ("data-k", k),
                    ],
                    ten,
                );
            }
        },
    );
}

/// Đoạn kết quả của `POST /phan/la-so`: dòng người xem, ba thẻ (Tử Vi, Bát Tự, Sổ), thanh xuất
/// Markdown. `tv` là kết quả `/api/tu-vi` (đã `ok`), `bt` là kết quả `/api/bat-tu` (có thể `ok: false`);
/// `luu_so`: người này đủ tuổi để lưu lá số vào sổ hay chưa.
pub fn ket_qua(bc: &BoiCanh<'_>, nhap: &Nhap, tv: &Value, bt: &Value, luu_so: LuuSo) -> String {
    let mut h = Html::new();
    let [ngay, gio, gioi] = nhap.tom_tat();
    let cal = &tv["calendar"];
    let am = &cal["lunar"];
    let dong_am = format!(
        "{}/{}{} {} · giờ {}",
        so_chu(am, "day"),
        so_chu(am, "month"),
        if co(am, "is_leap_month") {
            " nhuận"
        } else {
            ""
        },
        s(am, "year_can_chi_vi"),
        s(cal, "hour_branch_vi")
    );
    h.the("div", &[("class", "ls-kq")], |h| {
        dau_kq(
            h,
            &format!("{gioi} · {ngay} · {gio}"),
            &dong_am,
            "tv",
            |h| {
                luu::phan(h, bc, luu_so, nhap.luu());
            },
        );
        pane(&mut *h, "tv", |h| tu_vi::pane(h, tv));
        pane(&mut *h, "bt", |h| {
            if co(bt, "ok") {
                bat_tu::pane(h, bt);
            } else {
                loi_tinh(h, bt);
            }
        });
        pane(&mut *h, "so", |h| {
            let action = bc.lien_ket("phan/so");
            h.the(
                "form",
                &[
                    ("class", "ls-so-form"),
                    ("method", "post"),
                    ("action", &action),
                    ("data-phan", ""),
                    ("data-dich", "#ls-so-nd"),
                ],
                |h| {
                    nhap.o_an(h);
                    h.the_chu(
                        "button",
                        &[("type", "submit"), ("class", "nut-chinh")],
                        "Mở Sổ vận mệnh",
                    );
                },
            );
            h.the("div", &[("id", "ls-so-nd")], |_| {});
        });
        xuat_md(&mut *h, nhap, &bc.lien_ket("api/xuat-md"));
    });
    h.xong()
}

fn pane(h: &mut Html, k: &str, noi_dung: impl FnOnce(&mut Html)) {
    let id = format!("ls-{k}");
    let tab = format!("tab-{k}");
    h.the(
        "section",
        &[
            ("class", "ls-pane"),
            ("id", &id),
            ("role", "tabpanel"),
            ("aria-labelledby", &tab),
            ("data-k", k),
        ],
        noi_dung,
    );
}

/// Thẻ "Lưu lại để đọc": tải file `.md` hoặc chép nội dung (`la-so.js` gọi `POST /api/xuat-md` với
/// `input` là dữ liệu Tử Vi như bản cũ).
fn xuat_md(h: &mut Html, nhap: &Nhap, url: &str) {
    let input = nhap.tu_vi().to_string();
    h.the(
        "section",
        &[
            ("class", "wg xuat-md"),
            ("aria-label", "Lưu kết quả"),
            ("data-xuat", &input),
            ("data-url", url),
        ],
        |h| {
            h.the("div", &[("class", "xuat-txt")], |h| {
                h.the_chu("strong", &[], "Lưu lại để đọc");
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    "Tệp Markdown (.md): mở được bằng Obsidian, Typora, VS Code, GitHub.",
                );
            });
            h.the("div", &[("class", "xuat-act")], |h| {
                h.the_chu(
                    "button",
                    &[("type", "button"), ("class", "nut-chinh"), ("data-xuat-tai", "")],
                    "Tải tệp .md",
                );
                h.the_chu(
                    "button",
                    &[("type", "button"), ("class", "nut-phu"), ("data-xuat-chep", "")],
                    "Chép nội dung",
                );
                h.the(
                    "label",
                    &[
                        ("class", "xuat-opt"),
                        (
                            "title",
                            "Bỏ chọn nếu ứng dụng đọc chỉ hiện mã thay cho hình. Nội dung vẫn đủ ở dạng bảng.",
                        ),
                    ],
                    |h| {
                        h.the_rong(
                            "input",
                            &[("type", "checkbox"), ("checked", "checked"), ("data-xuat-ve", "")],
                        );
                        h.the_chu("span", &[], "Kèm hình vẽ Mermaid");
                    },
                );
            });
            h.the(
                "p",
                &[("class", "xuat-msg mu"), ("role", "status")],
                |_| {},
            );
        },
    );
}

/// Đoạn "Chưa tính được" cho kết quả `ok: false` của một môn.
pub fn loi(r: &Value) -> String {
    let mut h = Html::new();
    loi_tinh(&mut h, r);
    h.xong()
}

/// Đoạn của `POST /phan/so`: Sổ vận mệnh (bản Markdown của `/api/van-menh?format=md`), mỗi mục lớn gập
/// lại được.
pub fn so(r: &Value) -> String {
    let mut h = Html::new();
    if co(r, "ok") {
        the_huong_dan(&mut h, &huong_dan::SO, |_| {});
        so_md::md(&mut h, s(r, "text"), so_md::Gap::Co);
    } else {
        loi_tinh(&mut h, r);
    }
    h.xong()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ghi_chu_dong, loi_de_hieu, so};

    #[test]
    fn ghi_chu_bo_ma() {
        assert_eq!(
            ghi_chu_dong("CUNG_NGHICH: 12 ô xếp nghịch"),
            ("12 ô xếp nghịch".to_owned(), "CUNG_NGHICH")
        );
        assert_eq!(
            ghi_chu_dong("[Bát Tự] X1_Y: câu"),
            ("Bát Tự: Câu".to_owned(), "X1_Y")
        );
        assert_eq!(ghi_chu_dong("không mã: x"), ("không mã: x".to_owned(), ""));
    }

    #[test]
    fn loi_de_doc() {
        assert_eq!(
            loi_de_hieu("X", "năm xem phải từ 1900"),
            "năm xem phải từ 1900"
        );
        assert_eq!(
            loi_de_hieu("DATE_INVALID", "birth_time sai dạng YYYY-MM-DD"),
            "ngày chưa đúng, chọn lại ngày, tháng, năm"
        );
    }

    #[test]
    fn so_thoat_chu() {
        let html = so(
            &json!({"ok": true, "text": "## Mục <b>\n\n- **đậm** <i>x</i>\n| a | b |\n|---|---|\n| <c> | d |"}),
        );
        assert!(!html.contains("<b>") && !html.contains("<i>x") && !html.contains("<c>"));
        assert!(html.contains("&lt;b&gt;") && html.contains("<strong>đậm</strong>"));
        let loi = so(&json!({"ok": false, "error": {"code": "X", "message": "<script>"}}));
        assert!(loi.contains("&lt;script&gt;") && !loi.contains("<script"));
    }

    /// Chữ lạ trong kết quả (tên sao, ghi chú, lời sách) luôn được thoát, cả trong thuộc tính.
    #[test]
    fn ket_qua_thoat_chu() {
        let bm: Vec<(String, String)> = [
            ("cal", "solar"),
            ("d", "21"),
            ("m", "4"),
            ("y", "1990"),
            ("t", "14:00"),
            ("g", "nam"),
        ]
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
        let nhap = super::Nhap::doc(&bm, 2026).expect("nhập");
        let x = "<img src=x onerror=1>\"'";
        let cung: Vec<_> = ["子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥"]
            .iter()
            .map(|b| {
                json!({"branch": b, "name_vi": if *b == "子" { "Mệnh" } else { x }, "can_chi_vi": x,
                    "main_stars": [{"vi": x, "han": x, "brightness": {"vi": x, "rank": 1}, "sihua": x}],
                    "aux_stars": [{"vi": x, "han": x}], "minor_stars": [{"group": x, "tier": x, "vi": x, "note": x}],
                    "dai_han": {"age_start": 2, "age_end": 11}, "tam_phuong_tu_chinh": {"doi_cung": x, "tam_hop": [x]}})
            })
            .collect();
        let tv = json!({"ok": true, "chart": {"palaces": cung, "cuc": {"name_vi": x}}, "menh": {"branch_vi": x},
            "calendar": {"lunar": {"day": 1, "month": 1, "year_can_chi_vi": x}, "hour_branch_vi": x},
            "warnings": [format!("A_B: {x}")]});
        let bt = json!({"ok": false, "error": {"code": "X", "message": x}});
        let bang = [("css/nen.css", "nen.0.css")];
        let html = super::ket_qua(
            &crate::BoiCanh::new("/", &bang),
            &nhap,
            &tv,
            &bt,
            super::LuuSo::Duoc,
        );
        assert!(!html.contains("<img"), "chữ lạ lọt ra HTML");
        assert!(html.contains("&lt;img src=x onerror=1&gt;"));
        assert!(!html.contains("onerror=1>") && !html.contains("onerror=1&gt;\"'"));
    }
}
