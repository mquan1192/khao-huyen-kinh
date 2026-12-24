//! Bản đồ khuôn mặt (`/khuon-mat`): vùng nào trên mặt ứng với tuổi nào, cung nào theo hai sách tướng
//! (`du-lieu/tri-thuc/tuong_phap/khuon_mat.yaml`). Chỉ tra vị trí, không chép lời đoán.
//!
//! Hình là SVG viết sẵn; mỗi điểm là liên kết tới dòng của nó trong danh sách, nên không có JavaScript
//! vẫn tra được. Đổi lớp (tuổi, cung) và đổi bên nam nữ làm bằng CSS theo ô chọn.

use serde_json::Value;

use crate::bieu_mau::s;
use crate::giai_nghia;
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, Man, chu_han};

/// Nét vẽ: tên lớp CSS và đường (khung 400 x 470, đối xứng qua x = 200).
const NET: [(&str, &str); 8] = [
    (
        "km-toc",
        "M160 14C150 -8 160 -34 200 -36C240 -34 250 -8 240 14M168 -6C186 -14 214 -14 232 -6M128 -14L272 -26",
    ),
    (
        "km-vien",
        "M200 11C300 11 352 80 352 190C352 290 330 360 290 405C262 436 235 447 200 447C165 447 138 436 110 405C70 360 48 290 48 190C48 80 100 11 200 11Z",
    ),
    (
        "km-net",
        "M352 172C362 146 386 144 390 172C393 200 388 226 380 250C376 272 360 288 347 270M48 172C38 146 14 144 10 172C7 200 12 226 20 250C24 272 40 288 53 270",
    ),
    (
        "km-net nhat",
        "M360 184C372 170 382 186 378 206C374 222 366 226 364 240M40 184C28 170 18 186 22 206C26 222 34 226 36 240",
    ),
    (
        "km-may",
        "M236 138C258 120 296 116 322 132C296 126 262 128 236 138ZM164 138C142 120 104 116 78 132C104 126 138 128 164 138Z",
    ),
    (
        "km-net",
        "M236 188C254 164 294 162 316 184C296 202 256 204 236 188ZM164 188C146 164 106 162 84 184C104 202 144 204 164 188Z",
    ),
    (
        "km-net",
        "M216 160C212 200 218 226 224 246C240 250 242 274 226 278C214 276 208 284 200 284C192 284 186 276 174 278C158 274 160 250 176 246C182 226 188 200 184 160",
    ),
    (
        "km-net",
        "M160 326C176 320 188 314 200 319C212 314 224 320 240 326C226 342 214 346 200 346C186 346 174 342 160 326ZM160 326C180 330 220 330 240 326",
    ),
];

/// Dữ liệu dựng trang, lấy thẳng từ `khuon_mat.yaml`.
#[derive(Debug, Clone, Copy)]
pub struct DauVao<'a> {
    /// Các vùng theo tuổi (khóa `vung`).
    pub vung: &'a [Value],
    /// Mười hai cung (khóa `cung`).
    pub cung: &'a [Value],
    /// Năm âm lịch hiện tại, để đổi năm sinh ra tuổi mụ.
    pub nam: i32,
}

fn so(v: &Value, khoa: &str) -> i64 {
    v[khoa].as_i64().unwrap_or_default()
}

/// Tọa độ hoặc bán kính thứ `i` của một danh sách số.
fn toa_do(v: &Value, i: usize) -> String {
    v[i].as_i64().unwrap_or_default().to_string()
}

/// "28", "5 đến 7".
fn tuoi(v: &Value) -> String {
    let (tu, den) = (so(v, "tu"), so(v, "den"));
    if tu == den {
        tu.to_string()
    } else {
        format!("{tu} đến {den}")
    }
}

/// Vùng có đôi: đổi bên khi xem cho nữ.
fn co_doi(v: &Value) -> bool {
    matches!(s(v, "ben"), "trai" | "phai")
}

fn hoa_dau(chu: &str) -> String {
    let mut c = chu.chars();
    c.next()
        .map_or_else(String::new, |d| d.to_uppercase().chain(c).collect())
}

fn o_chon(h: &mut Html, ten: &str, nhan: &str, o: &[(&str, &str)]) {
    h.the(
        "div",
        &[
            ("class", "km-chon"),
            ("role", "radiogroup"),
            ("aria-label", nhan),
        ],
        |h| {
            for (i, (gia_tri, chu)) in o.iter().enumerate() {
                h.the("label", &[], |h| {
                    let mut tt: Vec<ThuocTinh<'_>> =
                        vec![("type", "radio"), ("name", ten), ("value", gia_tri)];
                    if i == 0 {
                        tt.push(("checked", ""));
                    }
                    h.the_rong("input", &tt);
                    h.chu(chu);
                });
            }
        },
    );
}

fn diem(h: &mut Html, v: &Value) {
    let (x, y) = (toa_do(&v["cho"], 0), toa_do(&v["cho"], 1));
    let dich = format!("#km-{}", so(v, "tu"));
    let nhan = format!("{} tuổi: {}", tuoi(v), s(v, "vi"));
    h.the("a", &[("href", &dich), ("aria-label", &nhan)], |h| {
        h.the_chu("circle", &[("cx", &x), ("cy", &y), ("r", "10.5")], "");
        h.the_chu(
            "text",
            &[("x", &x), ("y", &y), ("dy", ".35em")],
            &so(v, "tu").to_string(),
        );
    });
}

/// Tên cung trên hình; hình hẹp thì mỗi chữ một dòng.
fn nhan_cung(h: &mut Html, ten: &str, hinh: &Value) {
    let (x, y) = (&*toa_do(hinh, 0), &*toa_do(hinh, 1));
    let hep = hinh[2].as_i64() < Some(20);
    h.the("text", &[("x", x), ("y", y), ("dy", ".35em")], |h| {
        if !hep {
            h.chu(ten);
            return;
        }
        for (i, chu) in ten.split(' ').enumerate() {
            let dy = if i == 0 { "-.25em" } else { "1.2em" };
            h.the_chu("tspan", &[("x", x), ("dy", dy)], chu);
        }
    });
}

fn hinh(h: &mut Html, vao: &DauVao<'_>) {
    h.the(
        "svg",
        &[
            ("class", "km-hinh"),
            ("viewBox", "0 -44 400 512"),
            ("role", "group"),
            ("aria-label", "Khuôn mặt nhìn thẳng, các vùng ghi tuổi"),
        ],
        |h| {
            for (lop, d) in NET {
                h.the_chu("path", &[("class", lop), ("d", d)], "");
            }
            for x in ["125", "275"] {
                h.the_chu(
                    "circle",
                    &[("class", "km-net"), ("cx", x), ("cy", "183"), ("r", "9")],
                    "",
                );
            }
            h.the("g", &[("class", "km-lop-tuoi")], |h| {
                for v in vao.vung.iter().filter(|v| !co_doi(v)) {
                    diem(h, v);
                }
                h.the("g", &[("class", "km-doi")], |h| {
                    for v in vao.vung.iter().filter(|v| co_doi(v)) {
                        diem(h, v);
                    }
                });
            });
            h.the("g", &[("class", "km-lop-cung")], |h| {
                for c in vao.cung {
                    let hinh = c["hinh"].as_array().map_or(&[][..], Vec::as_slice);
                    if hinh.is_empty() {
                        continue;
                    }
                    let dich = format!("#cung-{}", s(c, "ma"));
                    h.the("a", &[("href", &dich), ("aria-label", s(c, "vi"))], |h| {
                        for e in hinh {
                            let (x, y) = (toa_do(e, 0), toa_do(e, 1));
                            h.the_chu(
                                "ellipse",
                                &[
                                    ("cx", &x),
                                    ("cy", &y),
                                    ("rx", &toa_do(e, 2)),
                                    ("ry", &toa_do(e, 3)),
                                ],
                                "",
                            );
                            nhan_cung(h, s(c, "ngan"), e);
                        }
                    });
                }
            });
        },
    );
}

fn dong_tuoi(h: &mut Html, v: &Value, cung: &[Value]) {
    let ma = format!("km-{}", so(v, "tu"));
    let (tu, den) = (so(v, "tu").to_string(), so(v, "den").to_string());
    h.the(
        "li",
        &[("id", &ma), ("data-tu", &tu), ("data-den", &den)],
        |h| {
            h.the_chu("strong", &[], &format!("{} tuổi", tuoi(v)));
            h.the("p", &[("class", "km-ten")], |h| {
                h.the_chu("b", &[], s(v, "vi"));
                chu_han(h, s(v, "han"), "han nho");
            });
            h.the("p", &[("class", "km-o")], |h| {
                h.chu(&hoa_dau(s(v, "o")));
                if co_doi(v) {
                    let trai = s(v, "ben") == "trai";
                    let ben = |t: bool| if t { ", bên trái" } else { ", bên phải" };
                    h.the_chu("span", &[("class", "km-nam")], ben(trai));
                    h.the_chu("span", &[("class", "km-nu")], ben(!trai));
                }
            });
            if let Some(c) = cung.iter().find(|c| c["ma"] == v["cung"]) {
                h.the("p", &[("class", "km-o mu")], |h| {
                    h.chu("Thuộc vùng ");
                    let dich = format!("#cung-{}", s(c, "ma"));
                    h.the_chu("a", &[("href", &dich)], s(c, "vi"));
                });
            }
        },
    );
}

fn dong_cung(h: &mut Html, c: &Value, vung: &[Value]) {
    let ma = format!("cung-{}", s(c, "ma"));
    h.the("li", &[("id", &ma)], |h| {
        h.the_chu("strong", &[], s(c, "vi"));
        h.the("p", &[("class", "km-ten")], |h| {
            chu_han(h, s(c, "han"), "han nho");
        });
        h.the_chu("p", &[("class", "km-o")], &hoa_dau(s(c, "o")));
        let co: Vec<&Value> = vung.iter().filter(|v| v["cung"] == c["ma"]).collect();
        if !co.is_empty() {
            h.the("p", &[("class", "km-o mu")], |h| {
                h.chu("Tuổi ở vùng này: ");
                for (i, v) in co.iter().enumerate() {
                    if i > 0 {
                        h.chu(", ");
                    }
                    let dich = format!("#km-{}", so(v, "tu"));
                    h.the_chu("a", &[("href", &dich)], &tuoi(v));
                }
            });
        }
    });
}

/// Ô năm sinh: `khuon-mat.js` đổi ra tuổi mụ của năm nay rồi chọn vùng. Không gửi đi.
fn o_nam_sinh(h: &mut Html, nam: i32) {
    let (tu, den) = ((nam - 98).to_string(), nam.to_string());
    h.the("div", &[("class", "km-sinh can-js")], |h| {
        h.the_chu("label", &[("for", "km-sinh")], "Năm sinh âm lịch");
        h.the_rong(
            "input",
            &[
                ("type", "text"),
                ("inputmode", "numeric"),
                ("id", "km-sinh"),
                ("maxlength", "4"),
                ("placeholder", "1990"),
                ("data-tu", &tu),
                ("data-nay", &den),
                ("autocomplete", "off"),
                ("aria-describedby", "km-the"),
            ],
        );
    });
}

fn thanh_tuoi(h: &mut Html) {
    h.the("div", &[("class", "km-tuoi can-js")], |h| {
        h.the("label", &[("for", "km-tuoi")], |h| {
            h.chu("Tuổi mụ ");
            h.the_chu("output", &[("for", "km-tuoi")], "28");
        });
        let nut = |h: &mut Html, buoc: &str, nhan: &str, chu: &str| {
            h.the_chu(
                "button",
                &[
                    ("type", "button"),
                    ("class", "nut-tron"),
                    ("data-buoc", buoc),
                    ("aria-label", nhan),
                ],
                chu,
            );
        };
        nut(h, "-1", "Bớt một tuổi", "−");
        h.the_rong(
            "input",
            &[
                ("type", "range"),
                ("id", "km-tuoi"),
                ("min", "1"),
                ("max", "99"),
                ("value", "28"),
                ("autocomplete", "off"),
            ],
        );
        nut(h, "1", "Thêm một tuổi", "+");
    });
}

/// Dựng cả trang.
pub fn trang(bc: &BoiCanh<'_>, vao: &DauVao<'_>) -> String {
    khung::trang(bc, Man::KhuonMat, |h| {
        h.the(
            "section",
            &[
                ("class", "scr km"),
                ("aria-labelledby", "h-man"),
                ("data-man", "khuon-mat"),
            ],
            |h| {
                h.the("div", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-man")], "Bản đồ khuôn mặt");
                    h.the_chu(
                        "p",
                        &[("class", "mu")],
                        "Sách tướng xưa xem mỗi tuổi ở một vùng trên mặt, như 28 tuổi xem chỗ giữa hai lông mày. \
                         Nhập năm sinh để biết năm nay là vùng nào. Trang chỉ cho biết vị trí, không đoán hay dở.",
                    );
                });
                giai_nghia::the(h, &giai_nghia::KHUON_MAT);
                h.the("div", &[("class", "km-khung")], |h| {
                    h.the("div", &[("class", "wg km-dieu")], |h| {
                        o_chon(
                            h,
                            "lop",
                            "Xem theo",
                            &[("tuoi", "Tuổi"), ("cung", "12 cung")],
                        );
                        o_chon(h, "gioi", "Xem cho", &[("nam", "Nam"), ("nu", "Nữ")]);
                        o_nam_sinh(h, vao.nam);
                        thanh_tuoi(h);
                    });
                    h.the("div", &[("class", "wg km-mat")], |h| hinh(h, vao));
                    h.the(
                        "div",
                        &[
                            ("class", "wg km-the can-js"),
                            ("role", "status"),
                            ("id", "km-the"),
                        ],
                        |h| {
                            h.the_chu(
                                "p",
                                &[("class", "mu")],
                                "Chạm một điểm trên mặt, hoặc kéo thanh tuổi.",
                            );
                        },
                    );
                    h.the("div", &[("class", "km-duoi")], |h| {
                        h.the("details", &[("class", "wg km-ds"), ("open", "")], |h| {
                            h.the_chu("summary", &[], "Danh sách các vùng");
                            h.the("ul", &[("class", "km-lop-tuoi")], |h| {
                                for v in vao.vung {
                                    dong_tuoi(h, v, vao.cung);
                                }
                            });
                            h.the("ul", &[("class", "km-lop-cung")], |h| {
                                for c in vao.cung {
                                    dong_cung(h, c, vao.vung);
                                }
                            });
                        });
                        h.the_chu(
                            "p",
                            &[("class", "mu km-nguon")],
                            "Theo Thủy Kính Tập, soát tuổi với Thần Tướng Toàn Biên. Trang chỉ ghi vị trí, không đoán hay dở. \
                             Tuổi là tuổi mụ; qua trăm tuổi sách tính lại từ đầu. Sách ghi nam tính từ tai trái, nữ từ tai phải; \
                             trang đổi bên mọi vùng có đôi cho nữ, còn viền mặt giữ nguyên vì sách không nói. \
                             Trái và phải là của người trong hình.",
                        );
                    });
                });
            },
        );
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{DauVao, trang};
    use crate::khung::BoiCanh;

    #[test]
    fn diem_dong_va_cung_noi_nhau() {
        let vung = [
            json!({"tu": 28, "den": 28, "han": "印堂", "vi": "Ấn Đường", "ben": "giua", "cho": [200, 150], "o": "giữa mày", "cung": "menh"}),
            json!({"tu": 5, "den": 7, "han": "天廓", "vi": "Thiên Quách", "ben": "trai", "cho": [369, 262], "o": "dái tai"}),
        ];
        let cung = [
            json!({"ma": "menh", "han": "命宮", "vi": "Cung Mệnh", "o": "giữa mày", "hinh": [[200, 150, 24, 13]]}),
            json!({"ma": "tuong_mao", "han": "相貌宮", "vi": "Cung Tướng Mạo", "o": "cả khuôn mặt", "hinh": []}),
        ];
        let html = trang(
            &BoiCanh::new("/khk", &[("x", "y")]),
            &DauVao {
                vung: &vung,
                cung: &cung,
                nam: 2026,
            },
        );
        for co in [
            "href=\"#km-28\" aria-label=\"28 tuổi: Ấn Đường\"",
            "id=\"km-28\"",
            "5 đến 7 tuổi",
            "data-nay=\"2026\"",
            "<a href=\"#cung-menh\">Cung Mệnh</a>",
            "id=\"cung-tuong_mao\"",
            "<span class=\"km-nam\">, bên trái</span><span class=\"km-nu\">, bên phải</span>",
        ] {
            assert!(html.contains(co), "thiếu {co}");
        }
        assert!(!html.contains("href=\"#cung-tuong_mao\" aria-label"));
        assert!(!html.contains(" style="));
    }
}
