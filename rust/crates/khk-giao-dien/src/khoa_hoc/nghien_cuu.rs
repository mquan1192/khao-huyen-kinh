//! Nghiên cứu nói gì: thẻ theo từng môn (có cơ sở, không ủng hộ, chưa ai kiểm) và bốn biểu đồ ví dụ.

use std::fmt::Write as _;

use serde_json::Value;

use super::{f, nguon, o_chon, so_vi, td, thu};
use crate::bieu_mau::{mang, n, noi_chuoi, s};
use crate::html::Html;
use crate::khung::BoiCanh;

/// Tình trạng: mã, dấu, chữ. Dấu và chữ đi cùng màu để không dựa vào màu.
const TT: [(&str, &str, &str); 4] = [
    ("co_co_so", "✓", "Có cơ sở"),
    ("mot_phan", "½", "Có cơ sở một phần"),
    ("khong_ung_ho", "✕", "Kết quả không ủng hộ"),
    ("chua_kiem", "?", "Chưa ai kiểm"),
];

/// Hai dãy cột đứng cạnh nhau: số nhà chiêm tinh thật và số mong đợi nếu đoán mò.
fn hinh_chiem_tinh(h: &mut Html, d: &Value) {
    const CAO: f64 = 120.0;
    let x = &d["nghien_cuu"]["hinh"]["chiem_tinh"];
    let (that, mo) = (mang(x, "that"), mang(x, "doan_mo"));
    let ten: Vec<String> = (0..that.len()).map(|i| i.to_string()).collect();
    h.the("figure", &[("class", "wg kh-h")], |h| {
        h.the_chu("h3", &[], "152 nhà chiêm tinh, 12 câu, mỗi câu 5 lá số");
        h.the_chu("p", &[], "Họ phải tìm lá số thật của người được mô tả. Không ai đúng quá 5 câu, dù hơn nửa tin mình đúng nhiều hơn thế.");
        h.the("p", &[("class", "kh-chu-giai")], |h| {
            h.the_chu("span", &[("class", "that")], "Nhà chiêm tinh");
            h.the_chu("span", &[("class", "mo")], "Đoán mò");
        });
        h.the(
            "svg",
            &[
                ("class", "kh-cot hai"),
                ("viewBox", "0 0 360 164"),
                ("role", "img"),
                ("aria-label", "Phần trăm người theo số câu đúng"),
                ("data-tri", &noi_so(that)),
                ("data-tri2", &noi_so(mo)),
                ("data-ten", &ten.join("|")),
                ("data-dv", "%"),
            ],
            |h| {
                for (i, (a, b)) in that.iter().zip(mo).enumerate() {
                    let trai = 45.0 * thu(i);
                    for (v, lop, dx) in [(f(a), "that", 3.0), (f(b), "mo", 23.5)] {
                        let cao = CAO * v / 30.0;
                        h.the(
                            "rect",
                            &[("class", lop), ("x", &td(trai + dx)), ("y", &td(138.0 - cao)), ("width", "18.5"), ("height", &td(cao)), ("rx", "3")],
                            |_| {},
                        );
                    }
                    h.the_chu("text", &[("x", &td(trai + 22.5)), ("y", "155")], &ten[i]);
                }
                h.the("path", &[("class", "truc"), ("d", "M0 138.5H360")], |_| {});
            },
        );
        h.the("figcaption", &[], |h| {
            h.the_chu("span", &[], "Số câu đúng (trục ngang), % số người (cột).");
            h.chu(" ");
            nguon(h, d, "clearer");
        });
    });
}

fn noi_so(v: &[Value]) -> String {
    v.iter().map(|x| so_vi(f(x))).collect::<Vec<_>>().join("|")
}

/// Tự chấm một đoạn mô tả chung chung, rồi so với điểm trung bình của Forer.
fn hinh_barnum(h: &mut Html, d: &Value) {
    let x = &d["nghien_cuu"]["hinh"]["barnum"];
    h.the("div", &[("class", "wg kh-h kh-barnum")], |h| {
        h.the_chu("h3", &[], "Đoạn này đúng với mình tới đâu?");
        h.the("blockquote", &[], |h| {
            for c in mang(x, "doan") {
                h.the_chu("p", &[], c.as_str().unwrap_or_default());
            }
        });
        o_chon(h, "barnum", "Chấm từ 1 (sai) tới 5 (rất đúng)", usize::MAX, &[("1", "1"), ("2", "2"), ("3", "3"), ("4", "4"), ("5", "5")]);
        h.the("div", &[("class", "kh-ben"), ("aria-hidden", "true")], |h| {
            h.the("i", &[("class", "chu")], |h| {
                h.the_chu("span", &[], "Sinh viên 4,26");
            });
            h.the("i", &[("class", "ban")], |h| {
                h.the_chu("span", &[], "Mình");
            });
        });
        h.the("details", &[], |h| {
            h.the_chu("summary", &[], "Kết quả của Forer");
            h.the("p", &[], |h| {
                h.the_chu("span", &[], "Ai đọc cũng nhận được đúng đoạn này. Năm 1949, Forer phát cho 39 sinh viên cùng một bản mô tả và nói là viết riêng cho từng người. Họ chấm trung bình 4,26 trên 5.");
                h.chu(" ");
                nguon(h, d, "forer");
            });
            h.the_chu("p", &[], "Vì vậy thấy lời giải \"đúng quá\" chưa đủ để biết lá số đúng. Phần Thử mù loại bỏ điều này.");
        });
    });
}

/// Mức tăng ghi nhận được của ba điều trong nhà: thanh là khoảng, chấm là giữa khoảng.
fn hinh_suc_khoe(h: &mut Html, d: &Value) {
    h.the("figure", &[("class", "wg kh-h")], |h| {
        h.the_chu("h3", &[], "Trong nhà, điều gì đi cùng bệnh nhiều hơn");
        h.the("ul", &[("class", "kh-khoang")], |h| {
            for x in mang(&d["nghien_cuu"]["hinh"], "suc_khoe") {
                let m: Vec<f64> = mang(x, "muc").iter().map(f).collect();
                let [thap, cao, giua] = m[..] else { continue };
                let khoang = if (cao - thap).abs() < 0.05 {
                    format!("+{}%", so_vi(thap))
                } else {
                    format!("+{}–{}%", so_vi(thap), so_vi(cao))
                };
                h.the("li", &[], |h| {
                    h.the("p", &[], |h| {
                        h.the_chu("span", &[], s(x, "ten"));
                        h.chu(" ");
                        h.the_chu("b", &[], &khoang);
                    });
                    h.the("svg", &[("viewBox", "0 0 300 14"), ("aria-hidden", "true")], |h| {
                        h.the("path", &[("class", "luoi"), ("d", "M0 7H300")], |_| {});
                        let x_ = |v: f64| td(v * 6.0);
                        h.the("path", &[("class", "k"), ("d", &format!("M{} 7H{}", x_(thap), x_(cao)))], |_| {});
                        h.the("circle", &[("cx", &x_(giua)), ("cy", "7"), ("r", "5.5")], |_| {});
                    });
                    h.the("p", &[("class", "mu kh-nho")], |h| {
                        h.the_chu("span", &[], if s(x, "loai") == "or" { "Tỉ số chênh (OR), khoảng tin cậy 95%." } else { "Mức tăng nguy cơ." });
                        h.chu(" ");
                        nguon(h, d, s(x, "nguon"));
                    });
                });
            }
        });
        h.the_chu("figcaption", &[], "Ba nghiên cứu dùng thước đo khác nhau nên không so thanh này với thanh kia. Đây là điều đi cùng nhau, chưa chắc cái này gây ra cái kia.");
    });
}

/// Số cây cần cho một phòng 20 m²: 200 chấm.
fn hinh_cay(h: &mut Html, d: &Value) {
    let x = &d["nghien_cuu"]["hinh"]["cay"];
    let it = usize::try_from(
        x["moi_m2"][0].as_u64().unwrap_or_default() * x["phong_m2"].as_u64().unwrap_or_default(),
    )
    .unwrap_or_default();
    h.the("figure", &[("class", "wg kh-h")], |h| {
        h.the_chu("h3", &[], "Cây trong nhà có lọc được không khí?");
        h.the("svg", &[("class", "kh-cay"), ("viewBox", "0 0 300 90"), ("aria-hidden", "true")], |h| {
            let mut net = String::new();
            for i in 0..it {
                let (x, y) = (6 + (i % 25) * 12, 6 + (i / 25) * 11);
                let _ = write!(net, "M{x} {y}v6m0-3l-4-4m4 4l4-4");
            }
            h.the("path", &[("d", &net)], |_| {});
        });
        h.the_chu("p", &[], &format!("Phòng 20 m² cần ít nhất {it} cây mới lọc được ngang với mở cửa thông gió. Trồng cây cho đẹp thì được, muốn không khí sạch thì mở cửa."));
        h.the("figcaption", &[], |h| {
            h.the_chu("span", &[], "Tính từ mức 10 đến 1.000 cây trên mỗi mét vuông.");
            h.chu(" ");
            nguon(h, d, "cay");
        });
    });
}

fn the_mon(h: &mut Html, bc: &BoiCanh<'_>, d: &Value, m: &Value) {
    let tt = s(m, "tt");
    let (_, dau, chu) = TT
        .iter()
        .find(|(k, _, _)| *k == tt)
        .copied()
        .unwrap_or(TT[3]);
    h.the("article", &[("class", "wg kh-mon"), ("data-kq", tt)], |h| {
        h.the("p", &[("class", "kh-tt")], |h| {
            h.the_chu("i", &[("aria-hidden", "true")], dau);
            h.the_chu("span", &[], chu);
        });
        h.the("h3", &[], |h| {
            let dich = bc.lien_ket(s(m, "trang"));
            h.the_chu("a", &[("href", &dich)], s(m, "ten"));
        });
        h.the_chu("p", &[], s(m, "loi"));
        if !mang(m, "nguon").is_empty() {
            h.the("p", &[("class", "kh-nho kh-ngs")], |h| {
                for x in noi_chuoi(m, "nguon", " ").split(' ') {
                    nguon(h, d, x);
                }
            });
        }
    });
}

pub(super) fn dung(h: &mut Html, bc: &BoiCanh<'_>, d: &Value) {
    let mon = mang(&d["nghien_cuu"], "mon");
    h.the("div", &[("class", "kh-dem")], |h| {
        for (ma, dau, chu) in TT {
            let so = mon.iter().filter(|m| s(m, "tt") == ma).count();
            h.the("p", &[("data-kq", ma)], |h| {
                h.the_chu("i", &[("aria-hidden", "true")], dau);
                h.the_chu("b", &[], &so.to_string());
                h.the_chu("span", &[], chu);
            });
        }
    });
    h.the("div", &[("class", "kh-hinh")], |h| {
        hinh_chiem_tinh(h, d);
        hinh_barnum(h, d);
        hinh_suc_khoe(h, d);
        hinh_cay(h, d);
    });
    h.the("div", &[("class", "kh-mons")], |h| {
        for m in mon {
            the_mon(h, bc, d, m);
        }
    });
    let tom_tat = mang(&d["nghien_cuu"], "nguon")
        .iter()
        .filter(|x| s(x, "doc") == "tom_tat")
        .count();
    let tong = mang(&d["nghien_cuu"], "nguon").len();
    debug_assert!(n(&d["nghien_cuu"], "version") > 0);
    h.the_chu(
        "p",
        &[("class", "mu kh-nho")],
        &format!("Đọc tới 23/12/2026. {tom_tat} trong {tong} nguồn mới đọc bản tóm tắt."),
    );
}
