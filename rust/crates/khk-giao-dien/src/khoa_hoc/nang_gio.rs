//! Nắng và gió thật theo tám hướng nhà: hoa nắng, hoa gió, cột theo giờ và theo tháng, hình mặt trời đi
//! quanh nhà, và tấm nhỏ đặt cạnh Bát Trạch ở trang Phong thủy.

use serde_json::Value;

use super::{f, lien_ket, o_chon, so_vi, td, thu};
use crate::bieu_mau::{mang, s};
use crate::html::Html;

/// Từ mức này trở lên (W/m² chiếu lên mặt nhà) trang gọi là giờ nắng gắt.
const GAT: f64 = 120.0;
/// Bốn hướng tốt của nhóm Đông tứ; bốn hướng còn lại là của Tây tứ.
const DONG_TU: [&str; 4] = ["坎", "震", "巽", "離"];
/// Hướng mở sẵn: Tây.
const MO_SAN: usize = 6;

/// Cánh hoa hướng thứ `i` (0 là Bắc, theo chiều kim đồng hồ), từ bán kính `trong` tới `ngoai`.
fn canh(i: usize, trong: f64, ngoai: f64) -> String {
    let goc = |d: f64| (thu(i) * 45.0 + d).to_radians();
    let diem = |r: f64, d: f64| {
        let g = goc(d);
        format!("{} {}", td(r * g.sin()), td(-r * g.cos()))
    };
    let (a, b) = (-19.5, 19.5);
    format!(
        "M{}L{}A{r} {r} 0 0 1 {}L{}A{t} {t} 0 0 0 {}Z",
        diem(trong, a),
        diem(ngoai, a),
        diem(ngoai, b),
        diem(trong, b),
        diem(trong, a),
        r = td(ngoai),
        t = td(trong),
    )
}

/// Đại lượng của một hoa: khóa dữ liệu, lớp màu, trị ứng với bán kính lớn nhất.
struct Hoa {
    khoa: &'static str,
    lop: &'static str,
    max: f64,
}

const HOA_NANG: Hoa = Hoa {
    khoa: "nang_chieu",
    lop: "kh-hoa nang",
    max: 264.0,
};
const HOA_GIO: Hoa = Hoa {
    khoa: "gio_nong",
    lop: "kh-hoa gio",
    max: 47.0,
};

/// Hoa tám cánh; `chon` là quẻ của hướng được tô đậm, `tot` cho biết hướng nào là hướng tốt (chấm ngoài).
fn hoa(h: &mut Html, noi: &Value, loai: &Hoa, nhan: &str, chon: &str, tot: &dyn Fn(&str) -> bool) {
    h.the(
        "svg",
        &[
            ("class", loai.lop),
            ("viewBox", "-118 -118 236 236"),
            ("role", "img"),
            ("aria-label", nhan),
        ],
        |h| {
            for r in ["46", "80"] {
                h.the("circle", &[("class", "luoi"), ("r", r)], |_| {});
            }
            for (i, x) in mang(noi, "huong").iter().enumerate() {
                let v = f(&x[loai.khoa]);
                let que = s(x, "que");
                let d = canh(i, 12.0, 13.0 + 67.0 * (v / loai.max).min(1.0));
                let so = i.to_string();
                let mut tt = vec![("d", &*d), ("data-h", &*so)];
                if que == chon {
                    tt.push(("class", "on"));
                }
                h.the("path", &tt, |_| {});
                let g = (thu(i) * 45.0).to_radians();
                let (cx, cy) = (td(94.0 * g.sin()), td(-94.0 * g.cos()));
                h.the_chu(
                    "text",
                    &[("class", "hp"), ("x", &cx), ("y", &cy), ("dy", ".35em")],
                    VIET_TAT[i],
                );
                if tot(que) {
                    let (cx, cy) = (td(113.0 * g.sin()), td(-113.0 * g.cos()));
                    h.the(
                        "circle",
                        &[("class", "tot"), ("cx", &cx), ("cy", &cy), ("r", "3.2")],
                        |_| {},
                    );
                }
            }
        },
    );
}

const VIET_TAT: [&str; 8] = ["B", "ĐB", "Đ", "ĐN", "N", "TN", "T", "TB"];

/// Cột đứng: mỗi trị một cột, cột lớn nhất ghi số. `nhan` là nhãn dưới trục của từng cột (rỗng là bỏ).
fn cot(h: &mut Html, lop: &str, ten: &str, don_vi: &str, tri: &[f64], max: f64, nhan: &[String]) {
    const CAO: f64 = 84.0;
    let buoc = 320.0 / thu(tri.len());
    let du_lieu = tri.iter().map(|x| so_vi(*x)).collect::<Vec<_>>().join("|");
    let ten_cot = nhan.join("|");
    let dinh = tri.iter().copied().fold(0.0, f64::max);
    h.the(
        "svg",
        &[
            ("class", lop),
            ("viewBox", "0 0 320 122"),
            ("role", "img"),
            ("aria-label", ten),
            ("data-tri", &du_lieu),
            ("data-ten", &ten_cot),
            ("data-dv", don_vi),
        ],
        |h| {
            let mut da_ghi = false;
            for (i, x) in tri.iter().enumerate() {
                let cao = (CAO * x / max).max(if *x > 0.0 { 1.5 } else { 0.0 });
                let x0 = buoc * thu(i);
                if cao > 0.0 {
                    h.the(
                        "rect",
                        &[
                            ("x", &td(x0 + 1.5)),
                            ("y", &td(100.0 - cao)),
                            ("width", &td(buoc - 3.0)),
                            ("height", &td(cao)),
                            ("rx", "3"),
                        ],
                        |_| {},
                    );
                }
                let giua = td(x0 + buoc / 2.0);
                if !da_ghi && dinh > 0.0 && (x - dinh).abs() < 0.01 {
                    da_ghi = true;
                    h.the_chu(
                        "text",
                        &[("class", "dinh"), ("x", &giua), ("y", &td(95.0 - cao))],
                        &so_vi(*x),
                    );
                }
                if tri.len() <= 12 || i % 2 == 1 {
                    h.the_chu("text", &[("x", &giua), ("y", "116")], &nhan[i]);
                }
            }
            h.the("path", &[("class", "truc"), ("d", "M0 100.5H320")], |_| {});
        },
    );
}

fn tri(v: &Value, khoa: &str) -> Vec<f64> {
    mang(v, khoa).iter().map(f).collect()
}

/// "13–17 giờ" hoặc `None` khi không giờ nào tới mức gắt.
fn gio_gat(x: &Value) -> Option<(usize, usize)> {
    let t = tri(x, "nang_theo_gio");
    let dau = t.iter().position(|v| *v >= GAT)?;
    let cuoi = t.iter().rposition(|v| *v >= GAT)?;
    Some((dau + 5, cuoi + 6))
}

fn chu_gio_gat(x: &Value) -> String {
    gio_gat(x).map_or_else(|| "Không có".to_owned(), |(a, b)| format!("{a}–{b} giờ"))
}

fn o_so(h: &mut Html, nhan: &str, so: &str, don_vi: &str) {
    h.the("div", &[], |h| {
        h.the_chu("dt", &[], nhan);
        h.the("dd", &[], |h| {
            h.the_chu("b", &[], so);
            if !don_vi.is_empty() {
                h.chu(" ");
                h.the_chu("small", &[], don_vi);
            }
        });
    });
}

fn chi_tiet(h: &mut Html, noi: &Value, i: usize, x: &Value, che: &Value) {
    let khoa = format!("{}-{i}", s(noi, "id"));
    let que = s(x, "que");
    h.the("article", &[("class", "kh-ct"), ("data-k", &khoa)], |h| {
        h.the("h3", &[], |h| {
            h.the_chu("span", &[], &format!("Nhà hướng {}", s(x, "phuong")));
            h.chu(" ");
            h.the_chu("small", &[], s(noi, "ten"));
        });
        h.the("dl", &[("class", "kh-so")], |h| {
            o_so(h, "Giờ nắng gắt", &chu_gio_gat(x), "");
            o_so(
                h,
                "Nắng chiều cả năm",
                &so_vi(f(&x["nang_chieu"])),
                "kWh/m²",
            );
            o_so(
                h,
                "Gió mùa nóng",
                &format!("{}%", so_vi(f(&x["gio_nong"]))),
                "",
            );
        });
        h.the("div", &[("class", "kh-doi")], |h| {
            h.the("figure", &[], |h| {
                let ten: Vec<String> = (5..19).map(|g| g.to_string()).collect();
                h.the_chu("figcaption", &[], "Nắng chiếu lên mặt nhà theo giờ, W/m²");
                cot(
                    h,
                    "kh-cot nang",
                    "Nắng chiếu lên mặt nhà theo giờ, W/m²",
                    "W/m²",
                    &tri(x, "nang_theo_gio"),
                    304.0,
                    &ten,
                );
            });
            h.the("figure", &[], |h| {
                let ten: Vec<String> = (1..13).map(|g| g.to_string()).collect();
                h.the_chu(
                    "figcaption",
                    &[],
                    "Gió thổi tới từ hướng này theo tháng, % số giờ",
                );
                cot(
                    h,
                    "kh-cot gio",
                    "Gió thổi tới từ hướng này theo tháng, % số giờ",
                    "%",
                    &tri(x, "gio_theo_thang"),
                    59.0,
                    &ten,
                );
            });
        });
        h.the("div", &[("class", "kh-ba")], |h| {
            h.the("p", &[], |h| {
                h.the_chu("b", &[], "Đo được");
                h.the_chu("span", &[], s(che, que));
            });
            h.the("p", &[], |h| {
                h.the_chu("b", &[], "Sách nói");
                h.the_chu(
                    "span",
                    &[],
                    if DONG_TU.contains(&que) {
                        "Hướng tốt của người Đông tứ, hướng xấu của người Tây tứ (Bát Trạch)."
                    } else {
                        "Hướng tốt của người Tây tứ, hướng xấu của người Đông tứ (Bát Trạch)."
                    },
                );
            });
        });
    });
}

/// Nhà nhìn từ trên xuống, mặt trời đi quanh theo giờ; `khoa-hoc.js` vẽ theo thanh giờ.
fn canh_nha(h: &mut Html, d: &Value) {
    h.the("div", &[("class", "wg kh-nha can-js")], |h| {
        h.the_chu("h2", &[], "Mặt trời đi quanh nhà");
        h.the(
            "svg",
            &[
                ("viewBox", "-150 -150 300 300"),
                ("aria-hidden", "true"),
                ("id", "kh-nha"),
            ],
            |h| {
                h.the("circle", &[("class", "luoi"), ("r", "118")], |_| {});
                for (x, y, t) in [
                    ("0", "-134", "B"),
                    ("136", "0", "Đ"),
                    ("0", "134", "N"),
                    ("-136", "0", "T"),
                ] {
                    h.the_chu(
                        "text",
                        &[("class", "hp"), ("x", x), ("y", y), ("dy", ".35em")],
                        t,
                    );
                }
                h.the("path", &[("class", "tia"), ("d", "")], |_| {});
                h.the("g", &[("class", "nha")], |h| {
                    h.the(
                        "rect",
                        &[
                            ("class", "san"),
                            ("x", "-34"),
                            ("y", "-46"),
                            ("width", "68"),
                            ("height", "92"),
                            ("rx", "6"),
                        ],
                        |_| {},
                    );
                    h.the(
                        "path",
                        &[
                            ("class", "mai"),
                            ("d", "M-34 -46L0 -14L34 -46M-34 46L0 14L34 46M0 -14V14"),
                        ],
                        |_| {},
                    );
                    h.the("path", &[("class", "mat"), ("d", "M-34 -47H34")], |_| {});
                    h.the("path", &[("class", "cua"), ("d", "M-9 -47H9")], |_| {});
                });
                h.the("circle", &[("class", "mt-quang"), ("r", "20")], |_| {});
                h.the("circle", &[("class", "mt"), ("r", "10")], |_| {});
            },
        );
        h.the("p", &[("class", "kh-doc"), ("role", "status")], |h| {
            h.the_chu("b", &[("data-doc", "gio")], "");
            h.the_chu("span", &[("data-doc", "nang")], "");
        });
        h.the("div", &[("class", "kh-gio")], |h| {
            h.the_rong(
                "input",
                &[
                    ("type", "range"),
                    ("id", "kh-gio"),
                    ("min", "0"),
                    ("max", "13"),
                    ("value", "10"),
                    ("aria-label", "Giờ trong ngày"),
                    ("autocomplete", "off"),
                ],
            );
            h.the_chu(
                "button",
                &[("type", "button"), ("class", "nut phu"), ("data-chay", "")],
                "Chạy một ngày",
            );
        });
        for noi in mang(d, "noi") {
            h.the(
                "p",
                &[
                    ("class", "mu kh-nho"),
                    ("data-noi", s(noi, "id")),
                    ("data-mt", &noi["mat_troi"].to_string()),
                ],
                |h| {
                    h.the_chu("span", &[], "Vị trí mặt trời lấy vào");
                    h.chu(" ");
                    h.the_chu("span", &[], s(noi, "ngay"));
                },
            );
        }
    });
}

fn bang_so(h: &mut Html, d: &Value) {
    h.the("details", &[("class", "wg kh-bang")], |h| {
        h.the_chu("summary", &[], "Bảng số của tám hướng");
        for noi in mang(d, "noi") {
            h.the("table", &[], |h| {
                h.the("caption", &[], |h| {
                    h.the_chu("span", &[], s(noi, "ten"));
                });
                h.the("tr", &[], |h| {
                    for t in [
                        "Hướng",
                        "Giờ nắng gắt",
                        "Nắng chiều, kWh/m²",
                        "Gió mùa nóng, %",
                    ] {
                        h.the_chu("th", &[("scope", "col")], t);
                    }
                });
                for x in mang(noi, "huong") {
                    h.the("tr", &[], |h| {
                        h.the_chu("th", &[("scope", "row")], s(x, "phuong"));
                        h.the_chu("td", &[], &chu_gio_gat(x));
                        h.the_chu("td", &[], &so_vi(f(&x["nang_chieu"])));
                        h.the_chu("td", &[], &so_vi(f(&x["gio_nong"])));
                    });
                }
            });
        }
    });
}

fn nguon_so(h: &mut Html, d: &Value) {
    h.the("p", &[("class", "mu kh-nho")], |h| {
        lien_ket(h, &d["nguon"]);
        h.chu(" ");
        h.the_chu("span", &[], "Số liệu theo giờ của ba năm 2022–2024, tính cho cả một vùng rộng. Nhà bên che, hẻm hẹp hay tầng cao đều làm kết quả khác đi.");
    });
}

/// Phần Nắng gió của trang Khoa học.
pub(super) fn dung(h: &mut Html, du_lieu: &Value) {
    let d = &du_lieu["nang_gio"];
    let noi = mang(d, "noi");
    let khong = |_: &str| false;
    h.the("div", &[("class", "kh-ng-khung")], |h| {
        h.the("div", &[("class", "wg kh-dieu")], |h| {
            let o: Vec<(&str, &str)> = noi.iter().map(|n| (s(n, "id"), s(n, "ten"))).collect();
            o_chon(h, "noi", "Thành phố", 0, &o);
            let so: Vec<String> = (0..8).map(|i| i.to_string()).collect();
            let huong: Vec<(&str, &str)> = mang(&noi[0], "huong")
                .iter()
                .zip(&so)
                .map(|(x, i)| (i.as_str(), s(x, "phuong")))
                .collect();
            o_chon(h, "huong", "Mặt nhà quay về hướng", MO_SAN, &huong);
        });
        for n in noi {
            h.the(
                "div",
                &[("class", "wg kh-hai-hoa"), ("data-noi", s(n, "id"))],
                |h| {
                    h.the("figure", &[], |h| {
                        h.the_chu("figcaption", &[], "Nắng chiều");
                        hoa(h, n, &HOA_NANG, "Nắng chiều theo tám hướng", "", &khong);
                    });
                    h.the("figure", &[], |h| {
                        h.the("figcaption", &[], |h| {
                            h.the_chu("span", &[], "Gió mùa nóng");
                            h.chu(" ");
                            h.the_chu("small", &[], s(n, "mua_nong"));
                        });
                        hoa(h, n, &HOA_GIO, "Gió mùa nóng theo tám hướng", "", &khong);
                    });
                },
            );
        }
        canh_nha(h, d);
        h.the("div", &[("class", "wg kh-cts")], |h| {
            for n in noi {
                for (i, x) in mang(n, "huong").iter().enumerate() {
                    chi_tiet(h, n, i, x, &d["cach_che"]);
                }
            }
        });
        bang_so(h, d);
        nguon_so(h, d);
    });
}

/// Tấm "Đo được" ở bước Hướng nhà của trang Phong thủy: nắng gió thật của hướng nhà ở hai thành phố, chấm
/// ngoài hoa là hướng tốt theo cung chủ nhà (`tot`), để thấy sách và số đo có cùng chiều không.
pub fn tam_phong_thuy(h: &mut Html, du_lieu: &Value, que: &str, tot: &[&str], href: &str) {
    let d = &du_lieu["nang_gio"];
    let la_tot = |q: &str| tot.contains(&q);
    h.the("section", &[("class", "kh-tam")], |h| {
        h.the_chu("h4", &[], "Đo được: nắng và gió của hướng này");
        h.the("div", &[("class", "kh-tam-l")], |h| {
            for n in mang(d, "noi") {
                let Some(x) = mang(n, "huong").iter().find(|x| s(x, "que") == que) else {
                    continue;
                };
                h.the("figure", &[], |h| {
                    h.the_chu("figcaption", &[], s(n, "ten"));
                    h.the("div", &[("class", "kh-cap")], |h| {
                        hoa(h, n, &HOA_NANG, "Nắng chiều theo tám hướng", que, &la_tot);
                        hoa(h, n, &HOA_GIO, "Gió mùa nóng theo tám hướng", que, &la_tot);
                    });
                    h.the("dl", &[("class", "kh-so")], |h| {
                        o_so(h, "Giờ nắng gắt", &chu_gio_gat(x), "");
                        o_so(
                            h,
                            "Gió mùa nóng",
                            &format!("{}%", so_vi(f(&x["gio_nong"]))),
                            "",
                        );
                    });
                });
            }
        });
        h.the("p", &[("class", "kh-chu-giai")], |h| {
            h.the_chu("span", &[("class", "nang")], "Nắng chiều");
            h.the_chu("span", &[("class", "gio")], "Gió mùa nóng");
            if !tot.is_empty() {
                h.the_chu("span", &[("class", "tot")], "Hướng tốt theo sách");
            }
        });
        h.the_chu("p", &[], s(&d["cach_che"], que));
        h.the_chu("a", &[("href", href)], "Xem nắng gió từng giờ, từng tháng");
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{canh, gio_gat};

    #[test]
    fn canh_huong_bac_nam_tren() {
        let d = canh(0, 12.0, 80.0);
        assert!(d.starts_with("M-4.0 -11.3L-26.7 -75.4A80.0"), "{d}");
        // Hướng Đông (thứ 2) nằm bên phải.
        assert!(canh(2, 12.0, 80.0).starts_with("M11.3 -4.0L75.4 -26.7"));
    }

    #[test]
    fn khoang_gio_gat() {
        let x = json!({"nang_theo_gio": [0, 0, 0, 0, 0, 0, 0, 56, 149, 189, 250, 211, 74, 0]});
        assert_eq!(gio_gat(&x), Some((13, 17)));
        assert_eq!(gio_gat(&json!({"nang_theo_gio": [10, 20]})), None);
    }
}
