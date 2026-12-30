//! Thử mù lá số: mười hai câu, mỗi câu một lời của lá số thật trộn với bốn lời của lá số khác. Người làm
//! chọn lời giống mình nhất rồi xem mình trúng nhiều hơn đoán mò không.
//!
//! Máy chủ không giữ trạng thái: đề mang theo ngày giờ sinh và một con số (`hat`) trong biểu mẫu, lúc chấm
//! tính lại từ đầu. Đáp án không nằm trong HTML của đề.

use super::{f, so_vi, td, thu};
use crate::html::Html;
use crate::khung::BoiCanh;
use crate::la_so::{self, Nhap};
use serde_json::Value;

/// Số lời của mỗi câu.
const SO_LOI: f64 = 5.0;
/// Từ số câu đúng này trở lên thì đáng để ý.
const DANG_KE: usize = 6;

/// Một câu của đề.
#[derive(Debug, Clone, Copy)]
pub struct Cau<'a> {
    /// Tên câu ("Dáng người").
    pub ten: &'a str,
    /// Năm lời đã trộn.
    pub loi: [&'a str; 5],
}

/// Một câu đã chấm.
#[derive(Debug, Clone, Copy)]
pub struct KetQuaCau<'a> {
    /// Câu hỏi.
    pub cau: Cau<'a>,
    /// Lời người làm chọn.
    pub chon: usize,
    /// Lời của lá số thật.
    pub dung: usize,
    /// Cung và sao của lời thật ("Mệnh", "Thái Dương").
    pub tu: (&'a str, &'a str),
}

/// Phần trăm cơ hội đoán mò đúng `k` câu trong `n` câu.
fn nhi_thuc(n: usize, k: usize) -> f64 {
    let p = 1.0 / SO_LOI;
    let to_hop = (0..k).fold(1.0, |t, i| t * thu(n - i) / thu(i + 1));
    100.0 * to_hop * p.powf(thu(k)) * (1.0 - p).powf(thu(n - k))
}

/// Phần trăm cơ hội đoán mò đúng từ `k` câu trở lên.
fn tu_tro_len(n: usize, k: usize) -> f64 {
    (k..=n).map(|i| nhi_thuc(n, i)).sum()
}

/// Phần Thử mù của trang: lời dẫn, biểu mẫu ngày sinh, chỗ hiện đề.
pub(super) fn dung(h: &mut Html, bc: &BoiCanh<'_>, kq: Option<&str>) {
    let action = bc.lien_ket("phan/thu-mu");
    h.the("div", &[("class", "kh-tm")], |h| {
        h.the("div", &[("class", "kh-tm-t")], |h| {
            h.the("div", &[("class", "wg kh-h")], |h| {
                h.the_chu("h2", &[], "Lá số có nhận ra mình không?");
                h.the("ol", &[("class", "kh-cach")], |h| {
                    for c in [
                        "Nhập ngày giờ sinh. Trang lập lá số Tử Vi từ ngày giờ đó.",
                        "Mỗi câu có 5 lời: 1 lời của lá số mình, 4 lời của lá số người khác. Chọn lời giống mình nhất.",
                        "Làm đủ 12 câu rồi chấm. Đoán mò trúng trung bình 2,4 câu.",
                    ] {
                        h.the_chu("li", &[], c);
                    }
                });
                h.the_chu("p", &[("class", "mu kh-nho")], "Nên thử trước khi đọc lá số. Đã thuộc lá số của mình thì kết quả không còn ý nghĩa.");
            });
            h.the(
                "form",
                &[
                    ("class", "wg kh-form"),
                    ("method", "post"),
                    ("action", &action),
                    ("data-phan", ""),
                    ("data-dich", "#ket-qua"),
                    ("aria-label", "Ngày giờ sinh"),
                ],
                |h| {
                    la_so::cac_o_ngay_sinh(h, la_so::GioSinh::BatBuoc);
                    h.the_rong("input", &[("type", "hidden"), ("name", "hat"), ("value", "1")]);
                    h.the_chu("button", &[("type", "submit"), ("class", "nut")], "Ra đề");
                },
            );
        });
        h.the("div", &[("id", "ket-qua"), ("class", "kh-tm-p")], |h| {
            if let Some(html) = kq {
                h.chen_html_khong_thoat(html);
            }
        });
        h.the("div", &[("class", "wg kh-h kh-gop can-js"), ("id", "tm-gop"), ("hidden", "")], |h| {
            h.the_chu("h3", &[], "Gộp các lần đã làm trên máy này");
            h.the_chu("p", &[("data-gop", "chu")], "");
            h.the_chu("p", &[("class", "mu kh-nho")], "Một người làm 12 câu chưa đủ để kết luận. Rủ cả nhà làm, mỗi người một lần, rồi xem tổng.");
            h.the_chu("button", &[("type", "button"), ("class", "nut phu"), ("data-gop-xoa", "")], "Xóa các lần đã làm");
        });
    });
}

/// Đoạn của `phan/thu-mu`: đề mười hai câu. Biểu mẫu mang theo ngày giờ sinh và `hat`.
pub fn de(bc: &BoiCanh<'_>, cau: &[Cau<'_>], nhap: &Nhap, hat: &str) -> String {
    let action = bc.lien_ket("phan/thu-mu-cham");
    let mut h = Html::new();
    h.the(
        "form",
        &[
            ("class", "wg kh-de"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", ""),
            ("data-dich", "#tm-kq"),
            ("aria-label", "Mười hai câu"),
        ],
        |h| {
            nhap.o_an(h);
            h.the_rong(
                "input",
                &[("type", "hidden"), ("name", "hat"), ("value", hat)],
            );
            for (i, c) in cau.iter().enumerate() {
                let ten = format!("c{i}");
                h.the("fieldset", &[("class", "kh-cau")], |h| {
                    h.the("legend", &[], |h| {
                        h.the_chu("small", &[], &format!("Câu {}/{}", i + 1, cau.len()));
                        h.the_chu("b", &[], c.ten);
                    });
                    for (j, l) in c.loi.iter().enumerate() {
                        let gt = j.to_string();
                        h.the("label", &[], |h| {
                            h.the_rong(
                                "input",
                                &[
                                    ("type", "radio"),
                                    ("name", &ten),
                                    ("value", &gt),
                                    ("required", ""),
                                ],
                            );
                            h.the_chu("span", &[], l);
                        });
                    }
                });
            }
            h.the("div", &[("class", "kh-de-c")], |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut phu can-js"),
                        ("data-lui", ""),
                    ],
                    "Câu trước",
                );
                h.the_chu(
                    "button",
                    &[("type", "submit"), ("class", "nut")],
                    "Chấm bài",
                );
            });
        },
    );
    h.the("div", &[("id", "tm-kq")], |_| {});
    h.xong()
}

fn hinh(h: &mut Html, tong: usize, dung: usize) {
    const CAO: f64 = 110.0;
    let cot = 10.min(tong + 1).max(dung + 1);
    let buoc = 360.0 / thu(cot);
    let tri: Vec<f64> = (0..cot).map(|k| nhi_thuc(tong, k)).collect();
    let noi = |v: Vec<String>| v.join("|");
    h.the(
        "svg",
        &[
            ("class", "kh-cot mot"),
            ("viewBox", "0 0 360 164"),
            ("role", "img"),
            ("aria-label", "Cơ hội đoán mò đúng từng số câu"),
            ("data-tri", &noi(tri.iter().map(|x| so_vi(*x)).collect())),
            ("data-ten", &noi((0..cot).map(|k| k.to_string()).collect())),
            ("data-dv", "%"),
        ],
        |h| {
            for (k, x) in tri.iter().enumerate() {
                let cao = (CAO * x / 30.0).max(1.5);
                let x0 = buoc * thu(k);
                let giua = td(x0 + buoc / 2.0);
                let on = k == dung;
                h.the(
                    "rect",
                    &[
                        ("class", if on { "that" } else { "mo" }),
                        ("x", &td(x0 + 2.0)),
                        ("y", &td(138.0 - cao)),
                        ("width", &td(buoc - 4.0)),
                        ("height", &td(cao)),
                        ("rx", "3"),
                    ],
                    |_| {},
                );
                if on {
                    h.the_chu(
                        "text",
                        &[("class", "dinh"), ("x", &giua), ("y", &td(130.0 - cao))],
                        "Mình",
                    );
                }
                h.the_chu("text", &[("x", &giua), ("y", "155")], &k.to_string());
            }
            h.the("path", &[("class", "truc"), ("d", "M0 138.5H360")], |_| {});
        },
    );
}

/// Đoạn của `phan/thu-mu-cham`: số câu trúng, biểu đồ so với đoán mò, từng câu.
pub fn ket_qua(cau: &[KetQuaCau<'_>]) -> String {
    let tong = cau.len();
    let dung = cau.iter().filter(|c| c.chon == c.dung).count();
    let (t, d) = (tong.to_string(), dung.to_string());
    let mut h = Html::new();
    h.the("div", &[("class", "wg kh-h kh-diem"), ("data-dung", &d), ("data-tong", &t)], |h| {
        h.the("h3", &[], |h| {
            h.the_chu("b", &[], &format!("Trúng {dung}/{tong} câu"));
        });
        h.the_chu(
            "p",
            &[],
            &format!("Đoán mò cũng đúng từ {dung} câu trở lên trong {}% số lần làm.", so_vi(tu_tro_len(tong, dung))),
        );
        hinh(h, tong, dung);
        h.the_chu("p", &[("class", "mu kh-nho")], "Cột: % số lần đoán mò đúng ngần ấy câu. Cột đậm là kết quả lần này.");
        h.the_chu(
            "p",
            &[],
            if dung >= DANG_KE {
                "Cao hơn mức đoán mò thường gặp. Đáng để ý, nhưng một người thì vẫn có thể là may. Nhờ thêm người làm để biết chắc hơn."
            } else if dung <= 3 {
                "Nằm trong mức đoán mò. Lần này lá số không nhận ra mình rõ hơn lá số của người khác."
            } else {
                "Nhỉnh hơn trung bình nhưng đoán mò vẫn hay đạt. Chưa kết luận được gì."
            },
        );
    });
    h.the("details", &[("class", "wg kh-h kh-dap")], |h| {
        h.the_chu("summary", &[], "Xem đáp án từng câu");
        h.the("ul", &[], |h| {
            for c in cau {
                let trung = c.chon == c.dung;
                h.the("li", &[("data-trung", if trung { "1" } else { "0" })], |h| {
                    h.the("p", &[], |h| {
                        h.the_chu("i", &[("aria-hidden", "true")], if trung { "✓" } else { "✕" });
                        h.the_chu("b", &[], c.cau.ten);
                        h.the("small", &[], |h| {
                            h.the_chu("span", &[], c.tu.0);
                            h.chu(" · ");
                            h.the_chu("span", &[], c.tu.1);
                        });
                    });
                    h.the_chu("p", &[], c.cau.loi[c.dung]);
                    if !trung {
                        h.the("p", &[("class", "mu")], |h| {
                            h.the_chu("span", &[], "Mình chọn:");
                            h.chu(" ");
                            h.the_chu("span", &[], c.cau.loi[c.chon]);
                        });
                    }
                });
            }
        });
        h.the_chu("p", &[("class", "mu kh-nho")], "Lời lấy từ Tử Vi Đẩu Số Toàn Thư quyển 2, theo chính tinh của từng cung, viết gọn lại. Cung có hai chính tinh thì lấy sao đứng trước trong sách; cung trống thì mượn sao cung đối diện. Bài thử chưa xét sao đi kèm và bỏ cung Tật Ách.");
    });
    h.xong()
}

/// Kiểm dữ liệu biểu đồ của ClearerThinking khớp với công thức dùng ở đây.
#[doc(hidden)]
pub fn doan_mo_khop(du_lieu: &Value) -> bool {
    du_lieu["nghien_cuu"]["hinh"]["chiem_tinh"]["doan_mo"]
        .as_array()
        .is_some_and(|a| {
            a.iter()
                .enumerate()
                .all(|(k, x)| (f(x) - nhi_thuc(12, k)).abs() < 0.06)
        })
}

#[cfg(test)]
mod tests {
    use super::{Cau, KetQuaCau, ket_qua, nhi_thuc, tu_tro_len};

    #[test]
    fn xac_suat_doan_mo() {
        assert!((nhi_thuc(12, 2) - 28.3).abs() < 0.1);
        assert!((tu_tro_len(12, 6) - 1.94).abs() < 0.01);
        assert!((tu_tro_len(12, 0) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn dem_cau_trung() {
        let cau = Cau {
            ten: "Dáng người",
            loi: ["a", "b", "c", "d", "e"],
        };
        let kq: Vec<_> = (0..12)
            .map(|i| KetQuaCau {
                cau,
                chon: i % 5,
                dung: 0,
                tu: ("Mệnh", "Thái Dương"),
            })
            .collect();
        let html = ket_qua(&kq);
        assert!(html.contains("Trúng 3/12 câu"));
        assert!(html.contains("data-dung=\"3\""));
    }
}
