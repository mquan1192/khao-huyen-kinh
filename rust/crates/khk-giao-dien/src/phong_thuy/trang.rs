//! Trang `GET /phong-thuy`: biểu mẫu năm bước của bản cũ (người ở, hướng nhà, trong và ngoài nhà, thời
//! vận, tổng hợp), thẻ Kết luận, các danh mục không có dữ liệu cá nhân (thế đất, trong nhà, sông rạch,
//! bồi bổ và giữ mạch, Thước Lỗ Ban) và vòng 24 sơn. Kết quả tính đi bằng `POST /phan/phong-thuy`
//! (xem [`super::doan`]); JavaScript chuyển từng phần của đoạn vào chỗ của nó trong các bước.

use std::fmt::Write as _;

use serde_json::Value;

use super::chung::{
    CUNG, cung_vi, doan_quet, ds, f, ghi_chu, goi_y, goi_y_quet, han, kl_trong, n, phuong, s, so1,
    thuat,
};
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, Man};

/// Danh mục tĩnh của trang (không có dữ liệu cá nhân), lấy từ `POST /api/phong-thuy`.
#[derive(Debug, Clone, Copy)]
pub struct DanhMuc<'a> {
    /// `{"action": "son"}`: 24 sơn.
    pub son: &'a Value,
    /// `{"action": "the_dat"}`.
    pub the_dat: &'a Value,
    /// `{"action": "noi_hinh"}`.
    pub noi_hinh: &'a Value,
    /// `{"action": "the_nuoc"}`.
    pub the_nuoc: &'a Value,
    /// `{"action": "boi_mach"}`.
    pub boi_mach: &'a Value,
    /// `{"action": "thuoc_lo_ban"}` không số đo: bảng tám cung.
    pub thuoc: &'a Value,
    /// Các thế nhà nên tránh của Bát Trạch Minh Kính.
    pub the_nha: &'a Value,
    /// Năm hiện tại (giá trị sẵn của ô Năm cần xem).
    pub nam_nay: i32,
}

/// Năm bước, theo thứ tự trên trang.
const BUOC: [(&str, &str); 5] = [
    (
        "Người ở",
        "Năm sinh âm lịch của người sẽ ở. Người thứ nhất là chủ nhà.",
    ),
    (
        "Hướng nhà",
        "Đứng trong nhà, nhìn thẳng ra cửa chính, đo độ bằng la bàn.",
    ),
    (
        "Trong và ngoài nhà",
        "Chọn chỗ đặt cửa, bếp, phòng ngủ, rồi bấm những điều đúng với căn nhà.",
    ),
    (
        "Thời vận",
        "Năm nay thuộc vận nào, căn nhà xây vận nào, sao bay tới đâu.",
    ),
    (
        "Tổng hợp và cách sửa",
        "Điều sách nói hợp, điều sách nói kỵ, và cách sửa có trong sách.",
    ),
];

/// "Cách dùng" của bản cũ (`huong-dan.js`, mục `phong-thuy`).
const CACH_DUNG: [&str; 5] = [
    "Chọn lối vào: Đang chọn nhà để so 2 đến 3 căn, hoặc Nhà đang ở.",
    "Chạm tên một bước để mở, điền từ bước 1 xuống bước 5. Dòng chữ nhỏ dưới tên bước cho biết đã điền gì.",
    "Bước 2: đứng trong nhà, nhìn thẳng ra cửa chính, đo độ bằng la bàn rồi gõ vào ô. Độ sát ranh hai sơn thì đo lại vài chỗ.",
    "Thẻ Kết luận ở trên cùng tóm tắt căn nhà. Bước 5 kể đủ từng điều; chạm một dòng để xem lời sách và cách sửa. Trang không cộng điểm.",
    "Chạm chữ có gạch chấm để xem nghĩa. Lựa chọn chỉ lưu trên máy này.",
];

/// Dựng cả trang; `ket_qua` là đoạn của `POST /phan/phong-thuy` (hoặc `-thuoc`) khi biểu mẫu gửi
/// không có JavaScript.
pub fn trang(bc: &BoiCanh<'_>, dm: &DanhMuc<'_>, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::PhongThuy, |h| noi_dung(h, bc, dm, ket_qua))
}

fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, dm: &DanhMuc<'_>, ket_qua: Option<&str>) {
    h.the(
        "section",
        &[
            ("class", "scr pt"),
            ("aria-labelledby", "h-man"),
            ("data-man", "phong-thuy"),
        ],
        |h| {
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], "Phong thủy");
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Mua nhà, hướng nhà, sửa nhà: tra theo sách cổ, từng bước.",
                );
            });
            let action = bc.lien_ket("phan/phong-thuy");
            h.the(
                "form",
                &[
                    ("id", "pt-form"),
                    ("class", "pt-form"),
                    ("method", "post"),
                    ("action", &action),
                    ("data-phan", "1"),
                    ("data-dich", "#pt-kq"),
                    ("autocomplete", "off"),
                ],
                |h| bieu_mau(h, dm),
            );
            let action = bc.lien_ket("phan/phong-thuy-thuoc");
            h.the(
                "form",
                &[
                    ("id", "pt-thuoc"),
                    ("method", "post"),
                    ("action", &action),
                    ("data-phan", "1"),
                    ("data-dich", "#pt-tlb-kq"),
                ],
                |_| {},
            );
            let action = bc.lien_ket("phan/phong-thuy-bep");
            h.the(
                "form",
                &[
                    ("id", "pt-bep"),
                    ("method", "post"),
                    ("action", &action),
                    ("data-phan", "1"),
                    ("data-dich", "#pt-bep-kq"),
                ],
                |_| {},
            );
            h.the(
                "div",
                &[("id", "pt-kq"), ("class", "ket-qua pt-kq")],
                |h| {
                    if let Some(html) = ket_qua {
                        h.chen_html_khong_thoat(html);
                    }
                },
            );
            goi_y_quet(
                h,
                "Xét theo Bát Trạch của Dương Trạch Thập Thư. Trang chỉ kể điều sách nói, không cộng điểm, không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu.",
            );
        },
    );
}

fn nut(h: &mut Html, tt: &[ThuocTinh<'_>], chu: &str) {
    let mut v: Vec<ThuocTinh<'_>> = vec![("type", "button")];
    v.extend_from_slice(tt);
    h.the_chu("button", &v, chu);
}

/// Nhóm nút chọn một bằng ô radio (chạy được khi không có JavaScript).
fn chon_mot(
    h: &mut Html,
    lop: &str,
    nhan: &str,
    ten: &str,
    mac_dinh: &str,
    cac: &[(&str, &str, &str)],
) {
    h.the(
        "div",
        &[("class", lop), ("role", "radiogroup"), ("aria-label", nhan)],
        |h| {
            for (gia_tri, chu, them) in cac {
                h.the("label", &[], |h| {
                    let lop_o = format!("pt-r-{gia_tri}");
                    let mut tt: Vec<ThuocTinh<'_>> = vec![
                        ("type", "radio"),
                        ("name", ten),
                        ("value", gia_tri),
                        ("class", &lop_o),
                    ];
                    if *gia_tri == mac_dinh {
                        tt.push(("checked", "checked"));
                    }
                    h.the_rong("input", &tt);
                    h.the_chu("span", &[], chu);
                    if !them.is_empty() {
                        h.the_chu("small", &[], them);
                    }
                });
            }
        },
    );
}

fn o_so(h: &mut Html, nhan: &str, tt: &[ThuocTinh<'_>]) {
    h.the("label", &[("class", "pt-o")], |h| {
        h.the_chu("span", &[], nhan);
        let mut v: Vec<ThuocTinh<'_>> = vec![("type", "number")];
        v.extend_from_slice(tt);
        h.the_rong("input", &v);
    });
}

fn bieu_mau(h: &mut Html, dm: &DanhMuc<'_>) {
    h.the_rong(
        "input",
        &[("type", "hidden"), ("name", "can"), ("value", "1")],
    );
    h.the_rong(
        "input",
        &[("type", "hidden"), ("name", "so_can"), ("value", "1")],
    );
    h.the("div", &[("id", "pt-an"), ("hidden", "hidden")], |_| {});
    chon_mot(
        h,
        "sub pt-mode",
        "Lối vào",
        "che_do",
        "o",
        &[
            ("chon", "Đang chọn nhà", "so được 2 đến 3 căn"),
            ("o", "Nhà đang ở", "một căn"),
        ],
    );
    h.the("details", &[("class", "wg pt-dung")], |h| {
        h.the("summary", &[], |h| {
            khung::bieu_tuong(h, "i-ve");
            h.chu("Cách dùng");
        });
        h.the("ol", &[], |h| {
            for x in CACH_DUNG {
                h.the_chu("li", &[], x);
            }
        });
    });
    h.the("div", &[("class", "pt-cols")], |h| {
        h.the(
            "aside",
            &[("class", "lg pt-kl"), ("aria-label", "Kết luận")],
            |h| {
                h.the(
                    "span",
                    &[("class", "lg__lens"), ("aria-hidden", "true")],
                    |_| {},
                );
                h.the("div", &[("id", "pt-o-kl"), ("class", "pt-slot")], |h| {
                    kl_trong(h);
                });
            },
        );
        h.the("ol", &[("class", "pt-buoc-l")], |h| {
            for (i, (ten, dan)) in BUOC.iter().enumerate() {
                let so = i + 1;
                buoc(h, so, ten, dan, |h| match so {
                    1 => buoc1(h),
                    2 => buoc2(h, dm),
                    3 => buoc3(h, dm),
                    4 => buoc4(h, dm),
                    _ => {
                        h.the("div", &[("id", "pt-o-s5"), ("class", "pt-slot")], |h| {
                            goi_y(h, "Cần năm sinh của chủ nhà ở bước 1.");
                        });
                    }
                });
            }
        });
    });
    h.the("p", &[("class", "pt-gui")], |h| {
        h.the_chu(
            "button",
            &[("type", "submit"), ("class", "pt-nut-chinh")],
            "Xem kết quả",
        );
    });
}

/// Một bước: `<details>` có tên, số, dòng tóm tắt (máy chủ điền sau khi tính).
fn buoc(h: &mut Html, so: usize, ten: &str, dan: &str, than: impl FnOnce(&mut Html)) {
    let id = format!("pt-b{so}");
    let so_s = so.to_string();
    let mut tt: Vec<ThuocTinh<'_>> =
        vec![("id", &id), ("class", "wg pt-buoc"), ("data-buoc", &so_s)];
    if so == 1 {
        tt.push(("open", "open"));
    }
    h.the("li", &[], |h| {
        h.the("details", &tt, |h| {
            h.the("summary", &[], |h| {
                h.the_chu(
                    "span",
                    &[("class", "pt-so"), ("aria-hidden", "true")],
                    &so_s,
                );
                h.the("span", &[("class", "pt-ten")], |h| {
                    h.the_chu("b", &[], ten);
                    let sid = format!("pt-o-t{so}");
                    h.the("span", &[("id", &sid), ("class", "pt-tom pt-slot")], |_| {});
                });
                h.the(
                    "span",
                    &[("class", "pt-chev"), ("aria-hidden", "true")],
                    |_| {},
                );
            });
            h.the("div", &[("class", "pt-b-in")], |h| {
                goi_y_quet(h, dan);
                than(h);
                if so < BUOC.len() {
                    let tiep = format!("Tiếp: {}", BUOC[so].0);
                    let dich = (so + 1).to_string();
                    nut(
                        h,
                        &[
                            ("class", "pt-tiep"),
                            ("data-tiep", &dich),
                            ("hidden", "hidden"),
                        ],
                        &tiep,
                    );
                }
            });
        });
    });
}

fn nguoi(h: &mut Html, i: usize) {
    let lop = if i == 1 {
        "pt-nguoi"
    } else {
        "pt-nguoi pt-ng2"
    };
    let id = format!("pt-ng{i}");
    h.the("fieldset", &[("class", lop), ("id", &id)], |h| {
        let nhan = if i == 1 {
            "Chủ nhà, năm sinh âm lịch"
        } else {
            "Người thứ hai, năm sinh âm lịch"
        };
        h.the_chu("legend", &[("class", "vh")], nhan);
        let ten = format!("nam{i}");
        let aria = format!("Năm sinh âm lịch người {i}");
        o_so(
            h,
            nhan,
            &[
                ("name", &ten),
                ("inputmode", "numeric"),
                ("min", "1900"),
                ("max", "2100"),
                ("step", "1"),
                ("placeholder", "1990"),
                ("aria-label", &aria),
            ],
        );
        let gioi = format!("gioi{i}");
        let mac_dinh = if i == 1 { "nam" } else { "nu" };
        chon_mot(
            h,
            "sub pt-gioi",
            "Giới tính",
            &gioi,
            mac_dinh,
            &[("nam", "Nam", ""), ("nu", "Nữ", "")],
        );
    });
}

fn buoc1(h: &mut Html) {
    h.the("div", &[("class", "pt-nguoi-l")], |h| {
        nguoi(h, 1);
        nguoi(h, 2);
        nut(
            h,
            &[
                ("class", "pt-them"),
                ("data-pt", "them-nguoi"),
                ("hidden", "hidden"),
            ],
            "+ Thêm vợ hoặc chồng",
        );
        nut(
            h,
            &[
                ("class", "pt-them"),
                ("data-pt", "bo-nguoi"),
                ("hidden", "hidden"),
            ],
            "Bỏ người thứ hai",
        );
    });
    h.the("div", &[("id", "pt-o-s1"), ("class", "pt-slot")], |h| {
        goi_y(h, "Gõ năm sinh âm lịch của chủ nhà, đủ 4 số.");
    });
}

/// Vòng la bàn 24 sơn, Bắc ở trên. Kim vàng chỉ hướng, đầu kim mờ chỉ tọa (JavaScript xoay kim).
fn vong(h: &mut Html, son: &[Value]) {
    const R: f64 = 150.0;
    let pt = |a: f64, rr: f64| {
        let t = (a - 90.0).to_radians();
        (
            format!("{:.2}", R + rr * t.cos()),
            format!("{:.2}", R + rr * t.sin()),
        )
    };
    h.the(
        "svg",
        &[
            ("class", "pt-ring"),
            ("viewBox", "0 0 300 300"),
            ("role", "img"),
            ("aria-label", "Vòng 24 sơn"),
        ],
        |h| {
            let (r1, r2) = (104.0, 146.0);
            for x in son {
                let tam = f(x, "tam");
                let (a0, a1) = (tam - 7.5, tam + 7.5);
                let ((x0, y0), (x1, y1)) = (pt(a0, r2), pt(a1, r2));
                let ((x2, y2), (x3, y3)) = (pt(a1, r1), pt(a0, r1));
                let (lx, ly) = pt(tam, f64::midpoint(r1, r2));
                let tam_s = so1(tam);
                h.the(
                    "g",
                    &[
                        ("class", "pt-son"),
                        ("data-han", s(x, "han")),
                        ("data-que", s(x, "que")),
                        ("data-tam", &tam_s),
                    ],
                    |h| {
                        let d = format!(
                            "M{x0} {y0} A{r2} {r2} 0 0 1 {x1} {y1} L{x2} {y2} A{r1} {r1} 0 0 0 {x3} {y3} Z"
                        );
                        h.the("path", &[("d", &d)], |_| {});
                        h.the_chu(
                            "text",
                            &[
                                ("x", &lx),
                                ("y", &ly),
                                ("text-anchor", "middle"),
                                ("dominant-baseline", "central"),
                            ],
                            s(x, "han"),
                        );
                    },
                );
            }
            for i in (1..son.len()).step_by(3) {
                let (qx, qy) = pt(f(&son[i], "tam"), 84.0);
                h.the_chu(
                    "text",
                    &[
                        ("class", "pt-que"),
                        ("x", &qx),
                        ("y", &qy),
                        ("text-anchor", "middle"),
                        ("dominant-baseline", "central"),
                    ],
                    s(&son[i], "que"),
                );
            }
            kim(h);
        },
    );
}

/// Tâm vòng, kim (đầu vàng chỉ hướng, đuôi mờ chỉ tọa) và chữ B ở trên.
fn kim(h: &mut Html) {
    h.the(
        "circle",
        &[
            ("class", "pt-hub"),
            ("cx", "150"),
            ("cy", "150"),
            ("r", "66"),
        ],
        |_| {},
    );
    h.the(
        "g",
        &[("class", "pt-kim"), ("transform", "rotate(180 150 150)")],
        |h| {
            h.the(
                "line",
                &[
                    ("class", "toa"),
                    ("x1", "150"),
                    ("y1", "150"),
                    ("x2", "150"),
                    ("y2", "248"),
                ],
                |_| {},
            );
            h.the(
                "line",
                &[
                    ("class", "huong"),
                    ("x1", "150"),
                    ("y1", "150"),
                    ("x2", "150"),
                    ("y2", "52"),
                ],
                |_| {},
            );
            h.the(
                "circle",
                &[("class", "tip"), ("cx", "150"), ("cy", "52"), ("r", "5")],
                |_| {},
            );
            h.the(
                "circle",
                &[("class", "pin"), ("cx", "150"), ("cy", "150"), ("r", "6")],
                |_| {},
            );
        },
    );
    h.the_chu(
        "text",
        &[
            ("class", "pt-n"),
            ("x", "150"),
            ("y", "12"),
            ("text-anchor", "middle"),
        ],
        "B",
    );
}

fn buoc2(h: &mut Html, dm: &DanhMuc<'_>) {
    h.the(
        "div",
        &[
            ("class", "sub pt-can-bar"),
            ("role", "group"),
            ("aria-label", "Căn đang điền"),
            ("hidden", "hidden"),
        ],
        |_| {},
    );
    kieu_nha(h);
    h.the("div", &[("class", "pt-toa")], |h| {
        h.the("div", &[("class", "pt-ring-box")], |h| {
            vong(h, ds(dm.son, "son"));
        });
        h.the("div", &[("class", "pt-ben")], |h| {
            h.the("label", &[("class", "pt-o pt-do-h")], |h| {
                h.the_chu(
                    "span",
                    &[("class", "l-nha")],
                    "Độ la bàn của hướng cửa chính",
                );
                h.the_chu(
                    "span",
                    &[("class", "l-cc")],
                    "Độ la bàn của hướng cửa căn hộ",
                );
                h.the_chu(
                    "span",
                    &[("class", "l-dc")],
                    "Hướng cửa căn hộ (để đối chiếu)",
                );
                h.the_rong(
                    "input",
                    &[
                        ("type", "number"),
                        ("name", "c1_huong"),
                        ("inputmode", "decimal"),
                        ("min", "0"),
                        ("max", "359.9"),
                        ("step", "0.5"),
                        ("value", "180"),
                    ],
                );
            });
            h.the("label", &[("class", "pt-o pt-do-bc")], |h| {
                h.the_chu(
                    "span",
                    &[("class", "l-dc")],
                    "Hướng ban công hoặc cửa sổ lớn phòng khách (để đối chiếu)",
                );
                h.the_chu("span", &[("class", "l-bc")], "Độ la bàn của hướng ban công");
                h.the_rong(
                    "input",
                    &[
                        ("type", "number"),
                        ("name", "c1_ban_cong"),
                        ("inputmode", "decimal"),
                        ("min", "0"),
                        ("max", "359.9"),
                        ("step", "0.5"),
                        ("placeholder", "chưa đo"),
                    ],
                );
            });
            h.the_rong(
                "input",
                &[
                    ("type", "range"),
                    ("class", "pt-range"),
                    ("min", "0"),
                    ("max", "359.5"),
                    ("step", "0.5"),
                    ("value", "180"),
                    ("aria-label", "Xoay hướng"),
                    ("hidden", "hidden"),
                ],
            );
            h.the("div", &[("class", "pt-comp"), ("hidden", "hidden")], |h| {
                nut(
                    h,
                    &[("class", "pt-them"), ("data-pt", "la-ban")],
                    "Lấy số từ la bàn điện thoại",
                );
                h.the(
                    "small",
                    &[("class", "pt-comp-note"), ("role", "status")],
                    |_| {},
                );
            });
            h.the("div", &[("id", "pt-o-s2"), ("class", "pt-slot")], |_| {});
        });
    });
    h.the("div", &[("id", "pt-o-do"), ("class", "pt-slot")], |_| {});
}

/// Nhà đất hay chung cư; chung cư tính theo cửa căn hộ hay ban công.
fn kieu_nha(h: &mut Html) {
    h.the("div", &[("class", "pt-kieu")], |h| {
        chon_mot(
            h,
            "sub",
            "Loại nhà",
            "c1_kieu",
            "nha",
            &[("nha", "Nhà đất", ""), ("cc", "Chung cư", "")],
        );
        chon_mot(
            h,
            "sub pt-lay",
            "Tính theo",
            "c1_lay",
            "cua",
            &[
                ("cua", "Theo cửa căn hộ", ""),
                ("ban_cong", "Theo ban công", ""),
            ],
        );
        goi_y_quet(
            h,
            "Ban công là chỗ đón nắng gió, coi như cửa của căn hộ. Sách không nói về chung cư; đây là cách hiểu cho nhà ngày nay (suy luận). Đo khi đứng trong phòng khách nhìn ra ban công.",
        );
        goi_y_quet(
            h,
            "Sách xét theo cửa, nên mặc định tính theo cửa căn hộ. Đo khi đứng trong nhà nhìn ra cửa.",
        );
    });
}

/// Ô chọn phương (cửa, bếp, phòng ngủ); JavaScript thêm tên sao vào sau khi tính.
fn chon_phuong(h: &mut Html, ten: &str, nhan: &str, dau: &str, lop: &str) {
    h.the("label", &[("class", lop)], |h| {
        h.the_chu("span", &[], nhan);
        h.the(
            "select",
            &[("name", ten), ("aria-label", nhan), ("data-pt-phuong", "1")],
            |h| {
                h.the_chu("option", &[("value", "")], dau);
                for g in CUNG {
                    let chu = format!("{} ({})", phuong(g), cung_vi(g));
                    h.the_chu("option", &[("value", g), ("data-chu", &chu)], &chu);
                }
            },
        );
    });
}

/// Thanh chọn tấm (`.sub`) và các tấm; không có JavaScript thì mọi tấm cùng hiện, có tiêu đề riêng.
/// Một tấm: khóa, tên trên nút, hàm dựng nội dung.
type Tam<'a> = (&'a str, &'a str, &'a dyn Fn(&mut Html));

fn cac_tam(h: &mut Html, nhan: &str, tam: &[Tam<'_>]) {
    h.the("div", &[("class", "pt-tabs")], |h| {
        h.the(
            "div",
            &[
                ("class", "sub"),
                ("role", "group"),
                ("aria-label", nhan),
                ("hidden", "hidden"),
            ],
            |h| {
                for (i, (k, ten, _)) in tam.iter().enumerate() {
                    let nhan_bam = if i == 0 { "true" } else { "false" };
                    h.the(
                        "button",
                        &[
                            ("type", "button"),
                            ("data-k", k),
                            ("aria-pressed", nhan_bam),
                        ],
                        |h| {
                            h.chu(ten);
                            h.the("span", &[("class", "pt-dem"), ("data-dem", k)], |_| {});
                        },
                    );
                }
            },
        );
        for (k, ten, than) in tam {
            h.the("div", &[("class", "pt-tam"), ("data-tam", k)], |h| {
                h.the_chu("h3", &[("class", "pt-ph")], ten);
                than(h);
            });
        }
    });
}

fn buoc3(h: &mut Html, dm: &DanhMuc<'_>) {
    h.the_chu("p", &[("class", "pt-dang"), ("hidden", "hidden")], "");
    h.the("div", &[("class", "pt-cho")], |h| {
        chon_phuong(
            h,
            "c1_cua",
            "Cửa chính ở phương",
            "Ở mặt tiền (theo hướng nhà)",
            "pt-o pt-o-cua",
        );
        chon_phuong(h, "c1_bep", "Bếp ở phương", "Chưa biết", "pt-o");
        chon_phuong(h, "c1_phong", "Phòng ngủ ở phương", "Chưa biết", "pt-o");
    });
    h.the("details", &[("class", "pt-notes")], |h| {
        h.the_chu("summary", &[], "Cách tính phương, thước cửa");
        goi_y_quet(h, "Phương tính từ giữa nhà nhìn ra. Sách không nói đứng ở đâu để đo; đây là cách hiểu của QMystic. Chung cư lấy cửa căn hộ làm cửa chính (suy luận): sách không nói về chung cư.");
        goi_y_quet(h, "Kích thước cửa: đo ở nút Thước cửa. Sách tính theo thước thợ, không ghi ra cm.");
    });
    let dat = |h: &mut Html| {
        danh_sach(
            h,
            dm.the_dat,
            "c1_dat",
            "Quanh nhà",
            "Bấm những điều đúng với quanh nhà. Trước, sau, trái, phải tính khi đứng trong nhà nhìn ra cửa chính.",
        );
    };
    let noi = |h: &mut Html| {
        danh_sach(
            h,
            dm.noi_hinh,
            "c1_noi",
            "Trong nhà",
            "Bấm những điều đúng với bên trong căn nhà.",
        );
    };
    let nuoc = |h: &mut Html| {
        danh_sach(
            h,
            dm.the_nuoc,
            "c1_nuoc",
            "Sông, rạch, kênh quanh nhà",
            "Dành cho nhà ở đồng bằng, gần sông rạch. Bấm những điều đúng với dòng nước quanh nhà. Theo Thủy Long Kinh.",
        );
    };
    let boi = |h: &mut Html| boi_mach(h, dm.boi_mach);
    let thuoc = |h: &mut Html| thuoc_cua(h, dm.thuoc);
    let bep = |h: &mut Html| super::bep::tam(h, dm.the_nha);
    cac_tam(
        h,
        "Phần cần xem",
        &[
            ("dat", "Quanh nhà", &dat),
            ("noi", "Trong nhà", &noi),
            ("nuoc", "Sông, rạch", &nuoc),
            ("boi", "Bồi bổ, giữ mạch", &boi),
            ("thuoc", "Thước cửa", &thuoc),
            ("bep", "Cửa, phòng, bếp", &bep),
        ],
    );
}

/// Danh sách điều để bấm (thế đất, trong nhà, sông rạch): mỗi nhóm gập lại, nhóm đầu mở sẵn; điều
/// đã bấm nở ra, hiện câu sách và lời dịch.
fn danh_sach(h: &mut Html, d: &Value, ten: &str, nhan: &str, dan: &str) {
    let loai = &d["loai"];
    h.the("div", &[("role", "group"), ("aria-label", nhan)], |h| {
        goi_y(h, dan);
        for (gi, g) in ds(d, "nhom").iter().enumerate() {
            let khoa = s(g, "key");
            let muc: Vec<&Value> = ds(d, "muc")
                .iter()
                .filter(|m| s(m, "nhom") == khoa)
                .collect();
            let mut tt: Vec<ThuocTinh<'_>> = vec![("class", "pt-g")];
            if gi == 0 {
                tt.push(("open", "open"));
            }
            h.the("details", &tt, |h| {
                h.the("summary", &[], |h| {
                    h.the_chu("span", &[], s(g, "ten"));
                    let dem = format!("{} điều", muc.len());
                    h.the_chu("small", &[("class", "pt-count")], &dem);
                });
                if co_chu(g, "ghi") {
                    goi_y(h, s(g, "ghi"));
                }
                h.the("div", &[("class", "pt-chk-l")], |h| {
                    for m in muc {
                        let lop = format!("pt-chk {}", s(m, "loai"));
                        h.the("label", &[("class", &lop)], |h| {
                            h.the_rong(
                                "input",
                                &[("type", "checkbox"), ("name", ten), ("value", s(m, "id"))],
                            );
                            h.the_chu("span", &[("class", "pt-chk-t")], s(m, "viec"));
                            h.the("span", &[("class", "pt-chk-s")], |h| {
                                h.the_chu(
                                    "small",
                                    &[("class", "pt-chk-tag")],
                                    s(loai, s(m, "loai")),
                                );
                                han(h, s(m, "han"));
                            });
                            h.the_chu("small", &[("class", "pt-chk-d")], s(m, "dich"));
                        });
                    }
                });
            });
        }
    });
}

fn co_chu(v: &Value, k: &str) -> bool {
    !s(v, k).is_empty()
}

/// Nguồn của một câu bồi bổ.
pub(super) fn nguon_boi(m: &Value) -> String {
    let mut x = s(&m["nguon"], "vi").to_owned();
    if n(m, "quyen") != 0 {
        let _ = write!(x, ", quyển {}", n(m, "quyen"));
    }
    x.push_str(", ");
    x.push_str(s(m, "muc_sach"));
    if n(m, "ban") == 2 {
        x.push_str(" · đã so hai bản");
    }
    x
}

/// Một câu sách bồi bổ: gập còn tên, chạm mới hiện lời dịch, chữ Hán và nguồn.
fn cau_boi(h: &mut Html, m: &Value) {
    let lop = format!("pt-boi {}", s(m, "goc"));
    let dat = ds(m, "the_dat")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    let nuoc = ds(m, "the_nuoc")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    h.the(
        "li",
        &[("class", &lop), ("data-dat", &dat), ("data-nuoc", &nuoc)],
        |h| {
            h.the("details", &[("class", "pt-row")], |h| {
                h.the("summary", &[], |h| {
                    h.the_chu("b", &[], s(m, "ten"));
                    h.the_chu(
                        "span",
                        &[("class", "pt-tag pt-lq"), ("hidden", "hidden")],
                        "Liên quan nhà này",
                    );
                });
                doan_quet(h, "p", "", s(m, "dich"));
                if co_chu(m, "nay") {
                    h.the("p", &[("class", "pt-nay")], |h| {
                        h.the_chu("em", &[], "Nhà ngày nay: ");
                        h.chu(s(m, "nay"));
                    });
                }
                h.the("small", &[], |h| han(h, s(m, "han")));
                let mut nguon = nguon_boi(m);
                if s(m, "goc") == "am" {
                    nguon.push_str(" · sách nói về mộ phần, chỉ lấy nguyên lý");
                }
                h.the_chu("small", &[("class", "pt-mo")], &nguon);
            });
        },
    );
}

/// Tấm Bồi bổ và giữ mạch: tấm đọc, không bấm chọn. JavaScript đưa câu liên quan tới điều đã bấm ở
/// Quanh nhà và Sông, rạch lên đầu nhóm, có nhãn.
fn boi_mach(h: &mut Html, d: &Value) {
    let t = &d["truyen_thuyet"];
    h.the("div", &[("class", "pt-boi-tam"), ("role", "group"), ("aria-label", "Bồi bổ và giữ mạch")], |h| {
        goi_y_quet(h, "Sách cổ nói gì về việc sửa thế đất: làm được gì, chỗ nào không sửa được, điều gì làm đứt mạch.");
        for g in ds(d, "nhom") {
            let khoa = s(g, "key");
            let muc: Vec<&Value> = ds(d, "muc").iter().filter(|m| s(m, "nhom") == khoa).collect();
            h.the("details", &[("class", "pt-g pt-boi-g")], |h| {
                h.the("summary", &[], |h| {
                    h.the_chu("span", &[], s(g, "ten"));
                    let dem = format!("{} câu", muc.len());
                    h.the_chu("small", &[("class", "pt-count"), ("data-tong", &muc.len().to_string())], &dem);
                });
                if co_chu(g, "ghi") {
                    goi_y_quet(h, s(g, "ghi"));
                }
                h.the("ul", &[("class", "pt-fix pt-boi-l")], |h| {
                    for m in muc {
                        cau_boi(h, m);
                    }
                });
            });
        }
        h.the("details", &[("class", "pt-more pt-tuc")], |h| {
            h.the("summary", &[], |h| {
                h.chu("Trấn yểm, khai mở long mạch ");
                h.the_chu("span", &[("class", "pt-tag tuc")], s(t, "nhan"));
            });
            goi_y(h, "Những chuyện dưới đây hay được nhắc, nhưng sách QMystic đã đọc không dạy cách làm. Ghi lại để biết, không phải lời sách.");
            h.the("ul", &[("class", "pt-fix pt-tuc-l")], |h| {
                for x in ds(t, "muc") {
                    h.the("li", &[], |h| {
                        h.the("b", &[], |h| {
                            h.chu(s(x, "ten"));
                            h.chu(" ");
                            han(h, s(x, "han"));
                        });
                        doan_quet(h, "p", "", s(x, "ke"));
                        h.the("small", &[], |h| {
                            h.the_chu("em", &[], "Sách: ");
                            h.chu(s(x, "sach"));
                        });
                        h.the("small", &[], |h| {
                            h.the_chu("em", &[], "Lưu ý: ");
                            h.chu(s(x, "luu_y"));
                        });
                    });
                }
            });
        });
        ghi_chu(h, ds(d, "ghi_chu"));
    });
}

/// Thước cửa (Thước Lỗ Ban): ô đo gửi biểu mẫu `#pt-thuoc` (đặt ngoài biểu mẫu chính), bảng tám cung.
fn thuoc_cua(h: &mut Html, d: &Value) {
    let sach: Vec<&str> = ds(d, "sach").iter().filter_map(Value::as_str).collect();
    h.the("div", &[("class", "pt-tlb"), ("role", "group"), ("aria-label", "Thước cửa")], |h| {
        let dan = format!(
            "Đo lòng cửa, cửa sổ hay đồ dùng rồi xem số đo rơi vào cung nào trên Thước Lỗ Ban. Theo {}.",
            sach.join(", ")
        );
        goi_y_quet(h, &dan);
        h.the(
            "div",
            &[("class", "sub pt-don"), ("role", "radiogroup"), ("aria-label", "Đơn vị")],
            |h| {
                for (k, t, mac) in [("cm", "cm", true), ("tac", "Tấc thước thợ", false)] {
                    h.the("label", &[], |h| {
                        let lop = format!("pt-r-{k}");
                        let mut tt: Vec<ThuocTinh<'_>> = vec![
                            ("type", "radio"),
                            ("name", "don"),
                            ("value", k),
                            ("form", "pt-thuoc"),
                            ("class", &lop),
                        ];
                        if mac {
                            tt.push(("checked", "checked"));
                        }
                        h.the_rong("input", &tt);
                        h.the_chu("span", &[], t);
                    });
                }
            },
        );
        h.the("div", &[("class", "pt-cho")], |h| {
            h.the("label", &[("class", "pt-o")], |h| {
                h.the_chu("span", &[("class", "l-cm")], "Số đo (cm)");
                h.the_chu("span", &[("class", "l-tac")], "Số đo (tấc thước thợ)");
                h.the_rong(
                    "input",
                    &[
                        ("type", "number"),
                        ("name", "so"),
                        ("form", "pt-thuoc"),
                        ("inputmode", "decimal"),
                        ("min", "0.1"),
                        ("step", "0.1"),
                        ("aria-label", "Số đo"),
                    ],
                );
            });
            h.the("label", &[("class", "pt-o pt-o-tho")], |h| {
                h.the_chu("span", &[], "Một thước thợ dài (cm)");
                h.the_rong(
                    "input",
                    &[
                        ("type", "number"),
                        ("name", "tho"),
                        ("form", "pt-thuoc"),
                        ("inputmode", "decimal"),
                        ("min", "20"),
                        ("max", "40"),
                        ("step", "0.1"),
                        ("placeholder", "ví dụ 28,5"),
                        ("aria-label", "Một thước thợ dài (cm)"),
                    ],
                );
            });
        });
        h.the("p", &[("class", "pt-gui")], |h| {
            h.the_chu(
                "button",
                &[("type", "submit"), ("form", "pt-thuoc"), ("class", "pt-nut-chinh")],
                "Xem cung",
            );
        });
        h.the("div", &[("id", "pt-tlb-kq"), ("class", "pt-slot"), ("aria-live", "polite")], |h| {
            goi_y(h, "Nhập số đo để xem rơi vào cung nào.");
        });
        bang_thuoc(h, d);
    });
}

fn bang_thuoc(h: &mut Html, d: &Value) {
    let do_dai = &d["do_dai"];
    let mat_sau = ds(d, "mat_sau");
    h.the("details", &[("class", "pt-more")], |h| {
        h.the_chu("summary", &[], "Tám cung và lời sách");
        let dan = format!("{} ({})", s(do_dai, "dich"), s(do_dai, "nguon"));
        goi_y_quet(h, &dan);
        h.the("ul", &[("class", "pt-fix pt-boi-l")], |h| {
            for (i, c) in ds(d, "cung").iter().enumerate() {
                let tot = super::chung::b(c, "tot");
                let lop = if tot { "pt-boi tot" } else { "pt-boi xau" };
                h.the("li", &[("class", lop)], |h| {
                    h.the("details", &[("class", "pt-row")], |h| {
                        h.the("summary", &[], |h| {
                            h.the("b", &[], |h| {
                                h.chu(&format!("{}. {} ", n(c, "so"), s(c, "vi")));
                                han(h, s(c, "han"));
                            });
                            h.the_chu(
                                "span",
                                &[("class", "pt-tag")],
                                if tot { "tốt" } else { "xấu" },
                            );
                        });
                        h.the_chu("p", &[], s(c, "nghia"));
                        if let Some(ms) = mat_sau.get(i) {
                            h.the("small", &[("class", "pt-mo")], |h| {
                                h.chu(&format!("Mặt sau: {} ", s(ms, "vi")));
                                han(h, s(ms, "han"));
                            });
                        }
                        h.the("small", &[], |h| han(h, s(c, "lbk")));
                        h.the("small", &[], |h| han(h, s(c, "slqj")));
                    });
                });
            }
        });
    });
    h.the("details", &[("class", "pt-more")], |h| {
        h.the_chu("summary", &[], "Chỗ các sách lệch nhau");
        h.the("ul", &[("class", "pt-fix")], |h| {
            for x in ds(d, "doi_chieu") {
                h.the("li", &[], |h| {
                    h.the_chu("b", &[], &format!("{}: ", s(x, "chu_de")));
                    h.chu(s(x, "chon"));
                    goi_y(h, s(x, "ly_do"));
                });
            }
        });
    });
    let tn = &d["thuoc_nay"];
    h.the("details", &[("class", "pt-more pt-tuc")], |h| {
        h.the("summary", &[], |h| {
            h.chu("Thước 52,2 / 42,9 / 38,8 cm ");
            h.the_chu("span", &[("class", "pt-tag tuc")], s(tn, "nhan"));
        });
        h.the("ul", &[("class", "pt-fix")], |h| {
            for m in ds(tn, "muc") {
                h.the("li", &[], |h| {
                    let cung: Vec<&str> = ds(m, "cung").iter().filter_map(Value::as_str).collect();
                    h.the_chu("b", &[], &format!("{} cm: ", so1(f(m, "cm"))));
                    h.chu(&cung.join(", "));
                    goi_y(h, s(m, "so_sach"));
                });
            }
        });
    });
}

fn buoc4(h: &mut Html, dm: &DanhMuc<'_>) {
    h.the("div", &[("class", "pt-o pt-nam")], |h| {
        h.the_chu("label", &[("for", "pt-nam-xem")], "Năm cần xem");
        h.the("span", &[("class", "pt-nam-o")], |h| {
            nut(
                h,
                &[
                    ("class", "pt-buoc-nam"),
                    ("data-nam", "-1"),
                    ("aria-label", "Năm trước"),
                    ("hidden", "hidden"),
                ],
                "‹",
            );
            let nam = dm.nam_nay.to_string();
            h.the_rong(
                "input",
                &[
                    ("type", "number"),
                    ("id", "pt-nam-xem"),
                    ("name", "nam_xem"),
                    ("inputmode", "numeric"),
                    ("min", "1504"),
                    ("max", "2400"),
                    ("step", "1"),
                    ("value", &nam),
                ],
            );
            nut(
                h,
                &[
                    ("class", "pt-buoc-nam"),
                    ("data-nam", "1"),
                    ("aria-label", "Năm sau"),
                    ("hidden", "hidden"),
                ],
                "›",
            );
        });
    });
    let van = |h: &mut Html| {
        h.the("div", &[("id", "pt-o-van"), ("class", "pt-slot")], |_| {});
    };
    let nien = |h: &mut Html| {
        h.the("div", &[("id", "pt-o-nien"), ("class", "pt-slot")], |_| {});
    };
    let hk = |h: &mut Html| {
        h.the("section", &[("class", "pt-hk")], |h| {
            h.the("h3", &[("class", "pt-goi")], |h| {
                thuat(h, "Phi tinh", "Phi tinh");
                h.chu(" của căn nhà");
            });
            goi_y_quet(h, "Theo Thẩm Thị Huyền Không Học. Nhà xây ở vận nào thì sao của vận đó bay quanh nhà, xét cùng hướng ở bước 2.");
            o_so(
                h,
                "Năm xây xong",
                &[
                    ("name", "c1_xay"),
                    ("inputmode", "numeric"),
                    ("min", "1504"),
                    ("max", "2400"),
                    ("step", "1"),
                    ("placeholder", "2015"),
                    ("aria-label", "Năm xây xong"),
                ],
            );
            goi_y(h, "Nhà đã sửa lớn thì lấy năm sửa. Chung cư lấy năm tòa nhà xây xong.");
            h.the("div", &[("class", "pt-thang-o")], |h| {
                h.the("span", &[("class", "pt-lbl")], |h| thuat(h, "Sao tháng", "Sao tháng"));
                let mut cac: Vec<(String, String)> = vec![("0".into(), "Cả năm".into())];
                cac.extend((1..=12).map(|m| (m.to_string(), m.to_string())));
                let cac: Vec<(&str, &str, &str)> =
                    cac.iter().map(|(a, b)| (a.as_str(), b.as_str(), "")).collect();
                chon_mot(h, "sub pt-thang", "Tháng cần xem", "thang", "0", &cac);
            });
            h.the("div", &[("id", "pt-o-hk"), ("class", "pt-slot")], |h| {
                goi_y(h, "Điền năm xây xong để lập bàn.");
            });
            goi_y(h, "Phần này dành cho người muốn xem sâu; kết luận ở bước 5 xét theo Bát Trạch.");
        });
    };
    cac_tam(
        h,
        "Phần cần xem",
        &[
            ("van", "Vận 20 năm", &van),
            ("nien", "Sao năm", &nien),
            ("hk", "Huyền Không của nhà", &hk),
        ],
    );
}
