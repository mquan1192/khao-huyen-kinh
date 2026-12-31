//! Trang chủ (`/`, bản D2): huy hiệu âm dương và tên 考玄經 của bản cũ (chạm chữ để xem nghĩa); thẻ
//! Hôm nay (ngày dương, âm lịch, can chi, ngày hoàng đạo hay hắc đạo, vòng 12 giờ hoàng đạo); sáu ô có
//! hình động của bản cũ với icon nét (chữ Hán của ô chỉ hiện khi rê chuột, đưa tiêu điểm hoặc giữ tay);
//! mục "Trong ngày": tứ trụ, tiết khí, quẻ giờ, Kỳ Môn giờ, ô Ngày (nên làm, kiêng), sắp tới (rằm,
//! mùng một, tiết) kèm văn khấn.
//!
//! Dữ liệu đã tính sẵn ở máy chủ: thẻ `GET /api/hom-nay`, lịch `GET /api/lich-ngay`, 12 giờ của ngày
//! và các lễ sắp tới (`khk_tri_thuc::van_khan::sap_toi`). Trang chỉ trình bày, không tính lại.

use std::f64::consts::PI;
use std::fmt::Write as _;

use serde_json::Value;

use crate::giai_nghia;
use crate::hom_nay_cua_toi;
use crate::html::Html;
use crate::khung::{self, BoiCanh, Man, bieu_tuong, chu_han, thuat_ngu};
use crate::ngay::{self, NgayDuong};

/// Dữ liệu của Trang chủ.
#[derive(Debug, Clone, Copy)]
pub struct TrangChu<'a> {
    /// Kết quả của `GET /api/hom-nay` (`KHK_HOM_NAY_V1`).
    pub the: &'a Value,
    /// Kết quả của `GET /api/lich-ngay` cho cùng ngày (`KHK_LICH_NGAY_V1`); `None` khi không tính
    /// được (màn vẫn hiện, bỏ ô Ngày).
    pub lich: Option<&'a Value>,
    /// 12 giờ của ngày, theo thứ tự Tý → Hợi: `{"branch", "branch_vi", "window", "than_vi",
    /// "hoang_dao"}`.
    pub gio: &'a [Value],
    /// Lễ sắp tới (`sap_toi`): `{"id", "ten", "duong", "am": {"day", "month", ...}}`.
    pub sap_toi: &'a [Value],
}

fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn so(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or_default()
}

fn dung(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

/// `"01:00-02:59"` → `"1–3"`; giờ Tý `"23–1"`.
fn khung_gio(w: &str) -> String {
    let dau: u32 = w.get(..2).and_then(|x| x.parse().ok()).unwrap_or(0);
    format!("{dau}–{}", (dau + 2) % 24)
}

/// Số giây từ `tu` tới `den` (cùng dạng `YYYY-MM-DD HH:MM`), ít nhất 60.
fn giay_con(tu: &str, den: &str) -> i64 {
    let phut = |x: &str| -> Option<i64> {
        let n = NgayDuong::doc(x.get(..10)?)?;
        let gio: i64 = x.get(11..13)?.parse().ok()?;
        let p: i64 = x.get(14..16)?.parse().ok()?;
        Some(n.so_ngay() * 1440 + gio * 60 + p)
    };
    match (phut(tu), phut(den)) {
        (Some(a), Some(b)) => ((b - a) * 60).max(60),
        _ => 600,
    }
}

/// Dựng cả Trang chủ.
pub fn trang(bc: &BoiCanh<'_>, d: &TrangChu<'_>) -> String {
    khung::trang(bc, Man::TrangChu, |h| noi_dung(h, bc, d))
}

/// Ba chữ của tên: chữ Hán, âm, nghĩa (hiện ở dòng dưới khi chạm).
const TEN_HAN: [(&str, &str, &str); 3] = [
    ("考", "Khảo", "考 Khảo: tra xét, tìm cho ra lẽ."),
    (
        "玄",
        "Huyền",
        "玄 Huyền: huyền diệu, điều mắt thường không thấy.",
    ),
    ("經", "Kinh", "經 Kinh: sách xưa được truyền lại làm gốc."),
];

/// Huy hiệu âm dương (mở 1,6 giây, quầng sáng thở, sao lấp lánh) và tên 考玄經 của bản cũ.
fn huy_hieu(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the("div", &[("class", "home-hero")], |h| {
        h.the(
            "span",
            &[("class", "emblem"), ("aria-hidden", "true")],
            |h| {
                let vanh = bc.tai_san("anh/yinyang.svg");
                let loi = bc.tai_san("anh/am-duong.svg");
                h.the_rong(
                    "img",
                    &[
                        ("class", "em-ring"),
                        ("src", &vanh),
                        ("alt", ""),
                        ("width", "128"),
                        ("height", "128"),
                    ],
                );
                h.the_rong(
                    "img",
                    &[
                        ("class", "em-core"),
                        ("src", &loi),
                        ("alt", ""),
                        ("width", "64"),
                        ("height", "64"),
                    ],
                );
                h.the("span", &[("class", "em-sparks")], |h| {
                    for _ in 0..8 {
                        h.the("i", &[], |_| {});
                    }
                });
            },
        );
        h.the(
            "div",
            &[
                ("class", "hk-name"),
                ("role", "group"),
                ("aria-label", "Nghĩa tên Khảo Huyền Kinh"),
            ],
            |h| {
                for (han, am, nghia) in TEN_HAN {
                    h.the(
                        "button",
                        &[
                            ("type", "button"),
                            ("class", "hk-ch"),
                            ("aria-pressed", "false"),
                            ("data-m", nghia),
                        ],
                        |h| {
                            h.the_chu("b", &[("lang", "zh-Hant")], han);
                            h.the_chu("span", &[], am);
                        },
                    );
                }
            },
        );
        h.the_chu(
            "p",
            &[
                ("class", "hk-mean"),
                ("id", "hk-mean"),
                ("aria-live", "polite"),
            ],
            "Tra xét điều huyền diệu theo sách xưa",
        );
    });
}

/// Một ô của trang chủ: trang đích, dòng mô tả, hình động (SVG viết sẵn), chữ Hán và âm.
struct O {
    man: Man,
    mo_ta: &'static str,
    hinh: &'static str,
    han: &'static str,
    am: &'static str,
}

/// Sáu ô của bản cũ (`index.html`, `home-fx.css`); icon nét thay chữ Hán.
const O_TRANG_CHU: [O; 6] = [
    O {
        man: Man::LaSo,
        mo_ta: "Tử Vi, Bát Tự, hướng nhà từ ngày giờ sinh",
        hinh: include_str!("hinh/la-so.svg"),
        han: "命",
        am: "Mệnh",
    },
    O {
        man: Man::Lich,
        mo_ta: "Âm lịch, can chi, giờ hoàng đạo từng ngày",
        hinh: include_str!("hinh/lich.svg"),
        han: "曆",
        am: "Lịch",
    },
    O {
        man: Man::ChonNgay,
        mo_ta: "Ngày hợp cho cưới hỏi, làm nhà, khai trương…",
        hinh: include_str!("hinh/chon-ngay.svg"),
        han: "擇",
        am: "Trạch",
    },
    O {
        man: Man::PhongThuy,
        mo_ta: "Tọa hướng, vận năm, hướng theo tuổi, thế đất",
        hinh: include_str!("hinh/phong-thuy.svg"),
        han: "羅",
        am: "La",
    },
    O {
        man: Man::Hoi,
        mo_ta: "Lập một quẻ Mai Hoa cho việc đang hỏi",
        hinh: include_str!("hinh/hoi.svg"),
        han: "卦",
        am: "Quái",
    },
    O {
        man: Man::VanKhan,
        mo_ta: "Bài khấn, sắm lễ cho Tết, giỗ, rằm",
        hinh: include_str!("hinh/van-khan.svg"),
        han: "祝",
        am: "Chúc",
    },
];

fn cac_o(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the(
        "nav",
        &[("class", "tiles"), ("aria-label", "Các mục")],
        |h| {
            for o in &O_TRANG_CHU {
                let href = bc.lien_ket(o.man.duong_dan());
                h.the("a", &[("class", "tile"), ("href", &href)], |h| {
                    h.the("span", &[("class", "t-ic")], |h| {
                        bieu_tuong(h, o.man.bieu_tuong());
                    });
                    h.the("span", &[("class", "tile-txt")], |h| {
                        let ten = if o.man == Man::LaSo {
                            "Xem lá số"
                        } else {
                            o.man.ten()
                        };
                        h.the_chu("strong", &[], ten);
                        h.the_chu("small", &[("class", "tile-sub")], o.mo_ta);
                    });
                    // Hình động viết sẵn trong crate (không có dữ liệu người dùng).
                    h.chen_html_khong_thoat(o.hinh.trim_end());
                    h.the(
                        "span",
                        &[("class", "t-han"), ("aria-hidden", "true")],
                        |h| {
                            h.the_chu("b", &[("lang", "zh-Hant")], o.han);
                            h.chu(" ");
                            h.chu(o.am);
                        },
                    );
                });
            }
        },
    );
}

/// Nội dung `<main>` của Trang chủ.
pub fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, d: &TrangChu<'_>) {
    let the = d.the;
    let slot = &the["slot"];
    let ngay = NgayDuong::doc(s(slot, "date"));
    // Hết canh giờ thì trang tự tải lại (core.js). Ghi số giây còn lại theo đồng hồ máy chủ, không
    // ghi giờ tuyệt đối, để đồng hồ máy người xem lệch cũng không tải lại liên tục.
    let con = giay_con(s(the, "computed_at"), s(slot, "end")).to_string();
    h.the(
        "section",
        &[
            ("class", "scr trang-chu"),
            ("aria-labelledby", "h-tc"),
            ("data-con", &con),
        ],
        |h| {
            h.the_chu(
                "h1",
                &[("id", "h-tc"), ("class", "vh")],
                "QMystic · Khảo Huyền Kinh",
            );
            h.the("div", &[("class", "tc-hero")], |h| {
                huy_hieu(h, bc);
                h.the(
                    "section",
                    &[("class", "lg hn-card"), ("aria-labelledby", "h-hn")],
                    |h| {
                        h.the(
                            "span",
                            &[("class", "lg__lens"), ("aria-hidden", "true")],
                            |_| {},
                        );
                        h.the("div", &[("class", "hn-top")], |h| {
                            dau_ngay(h, d, ngay);
                            vong_gio(h, d);
                        });
                        hom_nay_cua_toi::loi_vao(h, bc);
                    },
                );
            });
            cac_o(h, bc);
            giai_nghia::the(h, &giai_nghia::TRANG_CHU);
            h.the_chu("h2", &[("class", "tc-h2")], "Trong ngày");
            h.the("div", &[("class", "wg-grid")], |h| {
                tu_tru(h, &the["ganzhi"]);
                tiet_khi(h, &the["solar_term"]);
                // Tháng nhuận không lập được quẻ Mai Hoa: bỏ ô này.
                if the["mai_hoa"]["main"].is_object() {
                    que_gio(h, &the["mai_hoa"]);
                }
                ky_mon(h, &the["qimen"]);
                if let Some(l) = d.lich {
                    o_ngay(h, l);
                }
                sap_toi(h, bc, d, ngay);
            });
            let ghi_chu = s(&the["boundaries"], "note");
            if !ghi_chu.is_empty() {
                h.the_chu("p", &[("class", "hn-note")], ghi_chu);
            }
        },
    );
}

fn dau_ngay(h: &mut Html, d: &TrangChu<'_>, ngay: Option<NgayDuong>) {
    let the = d.the;
    let lunar = &the["lunar"];
    let gz = &the["ganzhi"];
    h.the("div", &[("class", "hn-date")], |h| {
        let (so_ngay, thu, thang_nam, nhan) = ngay.map_or_else(
            || (String::new(), "", String::new(), "Hôm nay".to_owned()),
            |n| {
                (
                    n.ngay.to_string(),
                    n.thu(),
                    format!("tháng {} · {}", n.thang, n.nam),
                    format!("Hôm nay, {} {}", n.thu(), n.dd_mm_yyyy()),
                )
            },
        );
        h.the_chu("h2", &[("id", "h-hn"), ("class", "vh")], &nhan);
        h.the_chu(
            "strong",
            &[("class", "so-lon"), ("aria-hidden", "true")],
            &so_ngay,
        );
        h.the("p", &[], |h| {
            h.the_chu("b", &[], thu);
            h.the_chu("span", &[], &thang_nam);
        });
        h.the("p", &[("class", "am-l")], |h| {
            let chu_nhuan = if dung(lunar, "is_leap") {
                " nhuận"
            } else {
                ""
            };
            h.the_chu(
                "b",
                &[],
                &format!("{}/{}{chu_nhuan}", so(lunar, "day"), so(lunar, "month")),
            );
            h.chu(" ");
            thuat_ngu(h, "Âm lịch", "âm lịch");
            // Mỗi cụm giữ trên một dòng ("ngày Mậu Thìn" không tách đôi).
            h.chu(" · ");
            h.the_chu("span", &[("class", "nw")], s(lunar, "year_vi"));
            h.chu(" · ");
            h.the_chu(
                "span",
                &[("class", "nw")],
                &format!("ngày {}", s(&gz["day"], "vi")),
            );
        });
        if let Some(l) = d.lich {
            let than = &l["than"];
            let hd = dung(than, "hoang_dao");
            h.the(
                "p",
                &[("class", if hd { "ngay-hd is-hd" } else { "ngay-hd" })],
                |h| {
                    h.the(
                        "span",
                        &[("class", "hd-cham"), ("aria-hidden", "true")],
                        |_| {},
                    );
                    thuat_ngu(
                        h,
                        "Ngày hoàng đạo",
                        if hd { "Hoàng đạo" } else { "Hắc đạo" },
                    );
                    h.chu(&format!(" · {}", s(than, "vi")));
                    let truc = &l["truc"];
                    if truc.is_object() {
                        h.chu(" · ");
                        thuat_ngu(h, "Thập nhị trực", "trực");
                        h.chu(&format!(" {}", s(truc, "vi")));
                    }
                },
            );
        }
    });
}

/// Đường viền một ô của vòng 12 giờ (tâm 100,100; bán kính 100 và 78; rộng 26,8 độ).
pub(crate) fn cung_tron(i: usize) -> String {
    #[expect(clippy::cast_precision_loss, reason = "i < 12")]
    let giua = (i as f64) * PI / 6.0;
    let nua = 13.4_f64.to_radians();
    let diem = |r: f64, a: f64| (100.0 + r * a.sin(), 100.0 - r * a.cos());
    let (x1, y1) = diem(100.0, giua - nua);
    let (x2, y2) = diem(100.0, giua + nua);
    let (x3, y3) = diem(78.0, giua + nua);
    let (x4, y4) = diem(78.0, giua - nua);
    let mut p = String::new();
    let _ = write!(
        p,
        "M{x1:.2} {y1:.2} A100 100 0 0 1 {x2:.2} {y2:.2} L{x3:.2} {y3:.2} A78 78 0 0 0 {x4:.2} {y4:.2}Z"
    );
    p
}

fn vong_gio(h: &mut Html, d: &TrangChu<'_>) {
    let bay_gio = usize::try_from(so(&d.the["slot"], "index")).unwrap_or(0) % 12;
    let now = bay_gio.to_string();
    h.the("div", &[("class", "dial-card")], |h| {
        h.the(
            "div",
            &[
                ("class", "dial"),
                ("data-now", &now),
                ("role", "group"),
                ("aria-label", "12 canh giờ"),
            ],
            |h| {
                h.the(
                    "svg",
                    &[
                        ("class", "dial-svg"),
                        ("viewBox", "0 0 200 200"),
                        ("aria-hidden", "true"),
                    ],
                    |h| {
                        for (i, g) in d.gio.iter().enumerate().take(12) {
                            let lop = if dung(g, "hoang_dao") {
                                "seg-g hd"
                            } else {
                                "seg-g"
                            };
                            h.the("path", &[("class", lop), ("d", &cung_tron(i))], |_| {});
                        }
                        h.the(
                            "circle",
                            &[("class", "thumb"), ("cx", "100"), ("cy", "11"), ("r", "9")],
                            |_| {},
                        );
                    },
                );
                for (i, g) in d.gio.iter().enumerate().take(12) {
                    let vi = s(g, "branch_vi");
                    let khung = khung_gio(s(g, "window"));
                    let hd = dung(g, "hoang_dao");
                    let than = s(g, "than_vi");
                    let mut lop = format!("gio q{i}");
                    if hd {
                        lop.push_str(" is-hd");
                    }
                    if i == bay_gio {
                        lop.push_str(" is-now");
                    }
                    let nhan = if hd {
                        format!("Giờ {vi} {khung}, hoàng đạo {than}")
                    } else {
                        format!("Giờ {vi} {khung}")
                    };
                    let chon = if i == bay_gio { "true" } else { "false" };
                    h.the_chu(
                        "button",
                        &[
                            ("type", "button"),
                            ("class", &lop),
                            ("data-b", s(g, "branch")),
                            ("data-vi", vi),
                            ("data-w", &khung),
                            ("data-than", if hd { than } else { "" }),
                            ("aria-pressed", chon),
                            ("aria-label", &nhan),
                        ],
                        vi,
                    );
                }
                h.the("div", &[("class", "dial-mid")], |h| {
                    h.the(
                        "p",
                        &[
                            ("id", "gio-ct"),
                            ("class", "gio-ct"),
                            ("aria-live", "polite"),
                        ],
                        |h| {
                            if let Some(g) = d.gio.get(bay_gio) {
                                o_gio(h, g);
                            }
                        },
                    );
                });
            },
        );
        h.the("p", &[("class", "dial-lb")], |h| {
            thuat_ngu(h, "Giờ hoàng đạo", "Giờ hoàng đạo");
        });
    });
}

/// Nội dung giữa vòng giờ (cùng mẫu với `core.js`).
fn o_gio(h: &mut Html, g: &Value) {
    h.the_chu("b", &[], &format!("Giờ {}", s(g, "branch_vi")));
    h.chu(&format!(" {} giờ", khung_gio(s(g, "window"))));
    let chu = if dung(g, "hoang_dao") {
        format!("Hoàng đạo · {}", s(g, "than_vi"))
    } else {
        "Hắc đạo".to_owned()
    };
    h.the_chu("span", &[], &chu);
}

fn tu_tru(h: &mut Html, gz: &Value) {
    h.the("article", &[("class", "wg wg-tru")], |h| {
        h.the("h2", &[], |h| thuat_ngu(h, "Tứ Trụ", "Tứ trụ"));
        h.the("ul", &[("class", "tru")], |h| {
            for (nhan, k) in [
                ("Năm", "year"),
                ("Tháng", "month"),
                ("Ngày", "day"),
                ("Giờ", "hour"),
            ] {
                let tru = &gz[k];
                h.the("li", &[], |h| {
                    h.the_chu("small", &[], nhan);
                    chu_han(h, s(tru, "han"), "han");
                    h.the_chu("span", &[], s(tru, "vi"));
                });
            }
        });
    });
}

fn tiet_khi(h: &mut Html, st: &Value) {
    let cur = &st["current"];
    let nxt = &st["next"];
    let tien_do = st
        .get("progress")
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    #[expect(clippy::cast_possible_truncation, reason = "0..=100")]
    let pt = (tien_do * 100.0).round() as i64;
    let chu_vi = 2.0 * PI * 26.0;
    let vach = format!("{:.1} {:.1}", tien_do * chu_vi, chu_vi);
    h.the("article", &[("class", "wg wg-tiet")], |h| {
        h.the("h2", &[], |h| thuat_ngu(h, "Tiết khí", "Tiết khí"));
        let nhan = format!("Đã qua {pt}% tiết {}", s(cur, "vi"));
        h.the(
            "div",
            &[("class", "vong"), ("role", "img"), ("aria-label", &nhan)],
            |h| {
                h.the(
                    "svg",
                    &[("viewBox", "0 0 60 60"), ("aria-hidden", "true")],
                    |h| {
                        h.the(
                            "circle",
                            &[("cx", "30"), ("cy", "30"), ("r", "26"), ("class", "v0")],
                            |_| {},
                        );
                        h.the(
                            "circle",
                            &[
                                ("cx", "30"),
                                ("cy", "30"),
                                ("r", "26"),
                                ("class", "v1"),
                                ("stroke-dasharray", &vach),
                            ],
                            |_| {},
                        );
                    },
                );
                h.the_chu("b", &[("aria-hidden", "true")], &format!("{pt}%"));
            },
        );
        h.the("p", &[], |h| {
            h.the("b", &[], |h| {
                h.chu(s(cur, "vi"));
                h.chu(" ");
                chu_han(h, s(cur, "han"), "han nho");
            });
            let at = s(nxt, "at");
            let ngay =
                NgayDuong::doc(at.get(..10).unwrap_or_default()).map_or_default(NgayDuong::dd_mm);
            let con = nxt.get("days_left").and_then(Value::as_f64).unwrap_or(0.0);
            let con_chu = if con < 1.0 {
                #[expect(clippy::cast_possible_truncation, reason = "dưới 24 giờ")]
                let gio = ((con * 24.0).round() as i64).max(1);
                format!("còn {gio} giờ")
            } else {
                #[expect(clippy::cast_possible_truncation, reason = "dưới 16 ngày")]
                let ngay_con = con.ceil() as i64;
                format!("còn {ngay_con} ngày")
            };
            h.the_chu(
                "small",
                &[],
                &format!("{} {ngay} · {con_chu}", s(nxt, "vi")),
            );
        });
    });
}

/// Các hào từ trên xuống (hào 6 → hào 1); `bits[0]` là hào 1.
fn que(h: &mut Html, bits: &Value, dong: i64) {
    let hao: Vec<i64> = bits
        .as_array()
        .map_or_default(|a| a.iter().map(|b| b.as_i64().unwrap_or(0)).collect());
    h.the("span", &[("class", "hex"), ("aria-hidden", "true")], |h| {
        for (i, b) in hao.iter().enumerate().rev() {
            let so_hao = i64::try_from(i).unwrap_or(0) + 1;
            let lop = match (*b == 1, so_hao == dong) {
                (true, true) => "hao duong is-dong",
                (true, false) => "hao duong",
                (false, true) => "hao am is-dong",
                (false, false) => "hao am",
            };
            h.the("i", &[("class", lop)], |_| {});
        }
    });
}

/// Một quái đơn: chữ Hán, tên, ngũ hành.
fn tri(h: &mut Html, v: &Value) {
    chu_han(h, s(v, "han"), "han");
    h.chu(&format!(" {} · {}", s(v, "vi"), s(v, "element_vi")));
}

fn que_gio(h: &mut Html, mh: &Value) {
    let dong = so(mh, "moving_line");
    let chu = &mh["main"];
    let bien = &mh["changed"];
    h.the("article", &[("class", "wg wg-que")], |h| {
        h.the("h2", &[], |h| thuat_ngu(h, "Mai Hoa Dịch Số", "Quẻ giờ"));
        let nhan = format!(
            "Quẻ {} biến {}, hào {dong} động",
            s(chu, "vi"),
            s(bien, "vi")
        );
        h.the(
            "div",
            &[("class", "que-row"), ("role", "img"), ("aria-label", &nhan)],
            |h| {
                que(h, &chu["bits"], dong);
                h.the_chu("span", &[("class", "mu"), ("aria-hidden", "true")], "→");
                que(h, &bien["bits"], 0);
            },
        );
        h.the("p", &[], |h| {
            h.the_chu("b", &[], s(chu, "vi"));
            h.the_chu(
                "small",
                &[],
                &format!("biến {} · hào {dong}", s(bien, "vi")),
            );
        });
        h.the("details", &[("class", "ct-nho")], |h| {
            h.the_chu("summary", &[], "Thể, dụng");
            h.the("dl", &[], |h| {
                let dong_dl = |h: &mut Html, ten: &str, nhan: &str, f: &dyn Fn(&mut Html)| {
                    h.the("dt", &[], |h| thuat_ngu(h, ten, nhan));
                    h.the("dd", &[], |h| f(h));
                };
                dong_dl(h, "Quẻ chủ", "Chủ", &|h: &mut Html| {
                    chu_han(h, s(chu, "han"), "han");
                });
                dong_dl(h, "Quẻ hỗ", "Hỗ", &|h: &mut Html| {
                    chu_han(h, s(mh, "mutual"), "han");
                });
                dong_dl(h, "Quẻ biến", "Biến", &|h: &mut Html| {
                    chu_han(h, s(bien, "han"), "han");
                });
                dong_dl(h, "Thể", "Thể", &|h: &mut Html| tri(h, &mh["body"]));
                dong_dl(h, "Dụng", "Dụng", &|h: &mut Html| tri(h, &mh["use"]));
            });
            let rel = &mh["relations_vi"];
            let mut dong_rel: Vec<String> = Vec::new();
            for (k, nhan) in [("use", "Dụng"), ("changed", "Biến")] {
                let r = s(rel, k);
                if !r.is_empty() {
                    dong_rel.push(format!("{nhan} {r}"));
                }
            }
            let mua = s(mh, "season_vi");
            if !mua.is_empty() {
                dong_rel.push(format!("Khí {mua}"));
            }
            if !dong_rel.is_empty() {
                h.the_chu("p", &[("class", "mu")], &dong_rel.join(" · "));
            }
        });
    });
}

/// Thứ tự Lạc Thư khi vẽ 3×3: hàng trên 4 9 2, giữa 3 5 7, dưới 8 1 6.
const LAC_THU: [i64; 9] = [4, 9, 2, 3, 5, 7, 8, 1, 6];

fn ky_mon(h: &mut Html, qm: &Value) {
    let cung: Vec<&Value> = qm["palaces"]
        .as_array()
        .map_or_default(|a| a.iter().collect());
    let tim = |so_cung: i64| cung.iter().copied().find(|p| so(p, "palace") == so_cung);
    let su = s(qm, "zhishi_vi");
    let phu = s(qm, "zhifu_vi");
    h.the("article", &[("class", "wg wg-km")], |h| {
        h.the("h2", &[], |h| thuat_ngu(h, "Kỳ Môn Độn Giáp", "Kỳ Môn"));
        h.the(
            "div",
            &[
                ("class", "km"),
                ("role", "group"),
                ("aria-label", "Bát môn theo cửu cung"),
            ],
            |h| {
                for so_cung in LAC_THU {
                    let p = tim(so_cung);
                    let cua = p.map_or_default(|p| s(p, "door_vi"));
                    let sao: Vec<&str> = p
                        .and_then(|p| p["stars_vi"].as_array())
                        .map_or_default(|a| a.iter().filter_map(Value::as_str).collect());
                    let mut lop = String::from("km-o");
                    if so_cung == 5 {
                        lop.push_str(" km-giua");
                    }
                    if !cua.is_empty() && cua == su {
                        lop.push_str(" is-su");
                    }
                    if sao.contains(&phu) {
                        lop.push_str(" is-phu");
                    }
                    h.the("span", &[("class", &lop)], |h| {
                        h.the_chu("small", &[], p.map_or_default(|p| s(p, "palace_vi")));
                        h.the_chu("b", &[], cua);
                        h.the_chu("i", &[("class", "km-sao")], &sao.join(", "));
                        h.the_chu(
                            "i",
                            &[("class", "km-than")],
                            p.map_or_default(|p| s(p, "spirit_vi")),
                        );
                    });
                }
            },
        );
        h.the("p", &[], |h| {
            h.the_chu(
                "small",
                &[],
                &format!(
                    "{} {} cục · {}",
                    s(qm, "dun_vi"),
                    so(qm, "ju"),
                    s(qm, "yuan_vi")
                ),
            );
        });
        h.the("details", &[("class", "ct-nho km-ct")], |h| {
            h.the_chu("summary", &[], "Sao, thần");
            h.the("dl", &[], |h| {
                h.the("dt", &[], |h| thuat_ngu(h, "Trực Phù", "Trực Phù"));
                h.the_chu("dd", &[], phu);
                h.the("dt", &[], |h| thuat_ngu(h, "Trực Sử", "Trực Sử"));
                h.the_chu("dd", &[], &format!("{su} môn"));
            });
        });
    });
}

fn danh_sach(h: &mut Html, ten: &str, nhan: &str, v: &Value) {
    let ds: Vec<&str> = v
        .as_array()
        .map_or_default(|a| a.iter().filter_map(Value::as_str).collect());
    if ds.is_empty() {
        return;
    }
    h.the("p", &[("class", "viec")], |h| {
        h.the("b", &[("class", "lb")], |h| thuat_ngu(h, ten, nhan));
        h.chu(" ");
        // Tên việc đứng giữa câu nên viết thường.
        let ds: Vec<String> = ds.iter().map(|x| chu_dau_thuong(x)).collect();
        h.chu(&ds.join(", "));
    });
}

/// Chữ đầu viết thường: "Cầu phúc" thành "cầu phúc".
fn chu_dau_thuong(x: &str) -> String {
    let mut c = x.chars();
    c.next()
        .map_or_else(String::new, |d| d.to_lowercase().chain(c).collect())
}

fn o_ngay(h: &mut Html, l: &Value) {
    let than = &l["than"];
    let hd = dung(than, "hoang_dao");
    h.the("article", &[("class", "wg wg-ngay")], |h| {
        h.the("h2", &[], |h| thuat_ngu(h, "Ngày hoàng đạo", "Ngày"));
        h.the(
            "p",
            &[("class", if hd { "ngay-tt is-hd" } else { "ngay-tt" })],
            |h| {
                h.the_chu("b", &[], if hd { "Hoàng đạo" } else { "Hắc đạo" });
                let truc = &l["truc"];
                let mut phu = s(than, "vi").to_owned();
                if truc.is_object() {
                    let _ = write!(phu, " · trực {}", s(truc, "vi"));
                }
                h.the_chu("small", &[], &phu);
            },
        );
        danh_sach(h, "Nghi", "Nên", &l["hop"]);
        danh_sach(h, "Kỵ", "Kiêng", &l["ky"]);
        let folk: Vec<&str> = l["folk"]
            .as_array()
            .map_or_default(|a| a.iter().map(|f| s(f, "vi")).collect());
        if !folk.is_empty() {
            h.the("p", &[("class", "viec tuc")], |h| {
                for (i, f) in folk.iter().enumerate() {
                    if i > 0 {
                        h.chu(", ");
                    }
                    thuat_ngu(h, f, f);
                }
                h.chu(" (tục dân gian)");
            });
        }
        let huong = &l["huong"];
        if huong.is_object() {
            h.the("details", &[("class", "ct-nho")], |h| {
                h.the_chu("summary", &[], "Hướng xuất hành");
                h.the("dl", &[], |h| {
                    for (k, nhan) in [
                        ("hy_than", "Hỷ thần"),
                        ("tai_than", "Tài thần"),
                        ("phuc_than", "Phúc thần"),
                    ] {
                        h.the_chu("dt", &[], nhan);
                        h.the_chu("dd", &[], s(&huong[k], "vi"));
                    }
                });
                let nap = &l["nap_am"];
                if nap.is_object() {
                    h.the("p", &[("class", "mu")], |h| {
                        thuat_ngu(h, "Nạp âm", "Nạp âm");
                        h.chu(&format!(" {}", s(nap, "vi")));
                    });
                }
            });
        }
    });
}

/// Tên tháng âm lịch theo lối gọi thường ngày.
fn thang_am(m: i64) -> String {
    match m {
        1 => "Giêng".to_owned(),
        12 => "Chạp".to_owned(),
        _ => m.to_string(),
    }
}

/// Một dòng của "Sắp tới".
struct SuKien {
    ngay: String,
    tieu_de: String,
    phu: String,
    van_khan: Option<String>,
}

fn sap_toi(h: &mut Html, bc: &BoiCanh<'_>, du_lieu: &TrangChu<'_>, hom_nay: Option<NgayDuong>) {
    let mut ds: Vec<SuKien> = Vec::new();
    for le in du_lieu.sap_toi {
        let am = &le["am"];
        let (ngay_am, thang) = (so(am, "day"), so(am, "month"));
        let tieu_de = match (s(le, "id"), ngay_am) {
            ("mung_mot_ram", 15) => format!("Rằm tháng {}", thang_am(thang)),
            ("mung_mot_ram", _) => format!("Mùng 1 tháng {}", thang_am(thang)),
            _ => s(le, "ten").to_owned(),
        };
        let nhuan = if dung(am, "is_leap") { " nhuận" } else { "" };
        let duong = s(le, "duong").to_owned();
        let href = format!(
            "{}?bai={}&ngay={duong}",
            bc.lien_ket(Man::VanKhan.duong_dan()),
            s(le, "id")
        );
        ds.push(SuKien {
            ngay: duong,
            tieu_de,
            phu: format!("Âm {ngay_am}/{thang}{nhuan}"),
            van_khan: Some(href),
        });
    }
    let nxt = &du_lieu.the["solar_term"]["next"];
    let at = s(nxt, "at");
    if at.len() >= 10 {
        ds.push(SuKien {
            ngay: at[..10].to_owned(),
            tieu_de: s(nxt, "vi").to_owned(),
            phu: format!("Tiết khí · {} giờ", at.get(11..16).unwrap_or_default()),
            van_khan: None,
        });
    }
    ds.sort_by(|a, b| a.ngay.cmp(&b.ngay));
    ds.truncate(4);
    if ds.is_empty() {
        return;
    }
    h.the("article", &[("class", "wg wg-sap")], |h| {
        h.the_chu("h2", &[], "Sắp tới");
        h.the("ul", &[("class", "sap")], |h| {
            for sk in &ds {
                let nd = NgayDuong::doc(&sk.ngay);
                // Chỉ ghi ngày/tháng: mục này chỉ tính 45 ngày tới, dòng phụ đã có "còn N ngày".
                let nhan_ngay = nd.map_or_else(|| sk.ngay.clone(), NgayDuong::dd_mm);
                let con = match (nd, hom_nay) {
                    (Some(n), Some(t)) => match ngay::cach(t, n) {
                        0 => "Hôm nay".to_owned(),
                        1 => "Ngày mai".to_owned(),
                        k => format!("còn {k} ngày"),
                    },
                    _ => String::new(),
                };
                h.the("li", &[], |h| {
                    h.the_chu("b", &[], &nhan_ngay);
                    h.the("span", &[], |h| {
                        h.chu(&sk.tieu_de);
                        h.the_chu("small", &[], &format!("{} · {con}", sk.phu));
                    });
                    match &sk.van_khan {
                        Some(href) => {
                            h.the_chu("a", &[("href", href), ("class", "pill")], "Văn khấn");
                        }
                        None => {
                            h.the("span", &[("aria-hidden", "true")], |_| {});
                        }
                    }
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::{cung_tron, giay_con, khung_gio, thang_am};

    #[test]
    fn giay_toi_het_canh() {
        assert_eq!(giay_con("2026-12-19 08:30", "2026-12-19 09:00"), 1800);
        assert_eq!(giay_con("2026-12-19 23:59", "2026-12-20 01:00"), 3660);
        assert_eq!(giay_con("2026-12-19 09:00", "2026-12-19 09:00"), 60);
        assert_eq!(giay_con("", "x"), 600);
    }

    #[test]
    fn khung_gio_ngan() {
        assert_eq!(khung_gio("23:00-00:59"), "23–1");
        assert_eq!(khung_gio("07:00-08:59"), "7–9");
    }

    #[test]
    fn cung_dau_nhu_ban_mau() {
        // Bản mẫu D: M76.83 2.72 A100 100 0 0 1 123.17 2.72 L118.08 24.12 A78 78 0 0 0 81.92 24.12Z
        assert_eq!(
            cung_tron(0),
            "M76.83 2.72 A100 100 0 0 1 123.17 2.72 L118.08 24.12 A78 78 0 0 0 81.92 24.12Z"
        );
    }

    #[test]
    fn ten_thang() {
        assert_eq!(thang_am(1), "Giêng");
        assert_eq!(thang_am(11), "11");
        assert_eq!(thang_am(12), "Chạp");
    }
}
