//! Kết quả Tiểu Lục Nhâm (thẻ "Bấm nhanh" của Hỏi một việc): sáu cung, dấu tháng, ngày, giờ đang đếm tới,
//! câu sách của cung cuối.

use serde_json::Value;

use crate::bieu_mau::s;
use crate::html::Html;
use crate::khung::chu_han;
use crate::mong_diem::GIO;

/// Một lần bấm đã tính.
#[derive(Debug, Clone, Copy)]
pub struct KetQua<'a> {
    /// Việc đang hỏi, có thể rỗng.
    pub viec: &'a str,
    /// Tháng và ngày âm lịch.
    pub am: (i64, i64),
    /// Tháng nhuận.
    pub nhuan: bool,
    /// Hỏi từ 23 giờ nên đã tính sang ngày sau.
    pub sang_ngay: bool,
    /// Giờ, 0 là Tý.
    pub gio: usize,
    /// Vị trí cung của tháng, ngày, giờ (0..6).
    pub buoc: [usize; 3],
    /// Sáu cung theo thứ tự đếm (`du-lieu/tri-thuc/tap_chiem/tieu_luc_nham.yaml`, khóa `cung`).
    pub cung: &'a [Value],
    /// Cách bấm của sách (khóa `cach_tinh`).
    pub cach: &'a Value,
}

fn nhan(muc: &str) -> (&'static str, &'static str) {
    match muc {
        "tot" => ("Tốt", "hop"),
        "cham" => ("Chậm", "binh"),
        _ => ("Xấu", "ky"),
    }
}

/// Dựng đoạn kết quả.
pub fn ket_qua(r: &KetQua<'_>) -> String {
    let mut h = Html::new();
    let Some(c) = r.cung.get(r.buoc[2]) else {
        return h.xong();
    };
    let (muc, lop) = nhan(s(c, "muc"));
    let gio = GIO[r.gio.min(11)].1;
    h.the("div", &[("class", "kq"), ("data-kq", "bam-nhanh")], |h| {
        h.the("section", &[("class", "wg bn-dau"), ("data-muc", lop)], |h| {
            if !r.viec.is_empty() {
                h.the_chu("p", &[("class", "mu"), ("translate", "no")], r.viec);
            }
            h.the("h2", &[], |h| {
                h.chu(s(c, "vi"));
                h.chu(" ");
                chu_han(h, s(c, "han"), "han nho");
            });
            h.the_chu("span", &[("class", "bn-nhan")], muc);
            h.the_chu("p", &[], s(c, "dich"));
            h.the("details", &[("class", "hd-loi")], |h| {
                h.the_chu("summary", &[], "Lời sách");
                h.the("blockquote", &[("class", "hd-trich")], |h| {
                    h.the_chu("span", &[("lang", "zh-Hant")], s(c, "tho"));
                    h.the_chu("small", &[], "Ngọc Hạp Ký, Lý Thuần Phong lục nhâm thời khóa");
                    if !s(c, "nghi").is_empty() {
                        h.the_chu(
                            "small",
                            &[],
                            &format!("Bản chép có chỗ ngờ: {}.", s(c, "nghi")),
                        );
                    }
                });
            });
        });
        h.the("section", &[("class", "wg")], |h| {
            h.the("ol", &[("class", "bn-ban"), ("aria-label", "Sáu cung")], |h| {
                for (i, x) in r.cung.iter().enumerate() {
                    let lop = if i == r.buoc[2] { "bn-o on" } else { "bn-o" };
                    h.the("li", &[("class", lop)], |h| {
                        h.the_chu("b", &[], s(x, "vi"));
                        chu_han(h, s(x, "han"), "han nho");
                        h.the("span", &[("class", "bn-dem")], |h| {
                            for (buoc, ten) in r.buoc.iter().zip(["tháng", "ngày", "giờ"]) {
                                if *buoc == i {
                                    h.the_chu("i", &[], ten);
                                }
                            }
                        });
                    });
                }
            });
            h.the_chu(
                "p",
                &[("class", "mu bn-cach")],
                &format!(
                    "Đếm từ Đại An: tháng {} dừng ở {}, từ đó đếm mùng một tới ngày {} dừng ở {}, rồi đếm giờ Tý tới giờ {gio} dừng ở {}. Mỗi lần đếm, cung bắt đầu tính là một.",
                    r.am.0,
                    s(&r.cung[r.buoc[0]], "vi"),
                    r.am.1,
                    s(&r.cung[r.buoc[1]], "vi"),
                    s(c, "vi"),
                ),
            );
            if r.nhuan {
                h.the_chu(
                    "p",
                    &[("class", "mu bn-cach")],
                    &format!(
                        "Đang là tháng {} nhuận. {} Ở đây dùng số của tháng đó.",
                        r.am.0,
                        s(r.cach, "chua_noi")
                    ),
                );
            }
            if r.sang_ngay {
                h.the_chu(
                    "p",
                    &[("class", "mu bn-cach")],
                    "Hỏi từ 23 giờ nên tính theo ngày hôm sau.",
                );
            }
        });
        h.the_chu(
            "p",
            &[("class", "mu kq-tt-nho")],
            "Chỉ có một sách, bản chép có chữ sai. Xem cho biết, việc bệnh thì đi khám, việc giấy tờ thì hỏi người có chuyên môn.",
        );
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn danh_dau_ba_buoc() {
        let cung: Vec<Value> = [
            "Đại An",
            "Lưu Liên",
            "Tốc Hỷ",
            "Xích Khẩu",
            "Tiểu Cát",
            "Không Vong",
        ]
        .iter()
        .map(|v| json!({"vi": v, "han": "大安", "muc": "tot", "dich": "Lời", "tho": "詩"}))
        .collect();
        let r = KetQua {
            viec: "Tìm <b>chìa khóa",
            am: (3, 5),
            nhuan: true,
            sang_ngay: true,
            gio: 4,
            buoc: [2, 0, 4],
            cung: &cung,
            cach: &json!({"chua_noi": "Sách không nói."}),
        };
        let k = ket_qua(&r);
        assert!(k.contains("Tìm &lt;b&gt;chìa khóa"));
        assert!(k.contains("tháng 3 dừng ở Tốc Hỷ") && k.contains("giờ Thìn dừng ở Tiểu Cát"));
        assert_eq!(k.matches("bn-o on").count(), 1);
        assert!(k.contains("nhuận. Sách không nói.") && k.contains("Hỏi từ 23 giờ"));
        assert!(!k.contains(" style="));
    }
}
