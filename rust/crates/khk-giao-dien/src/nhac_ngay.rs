//! Nhắc ngày (`/nhac-ngay`): chọn mùng 1, rằm, Tết và lễ, giỗ, ngày tốt; xem trước rồi tải tệp lịch
//! `.ics` cho điện thoại. Xem trước gửi tới `POST /phan/nhac-ngay`; nút tải gửi thẳng cùng biểu mẫu tới
//! `POST /phan/nhac-ngay-tep`. Tên người được giỗ chỉ nằm trong thân yêu cầu.

use crate::bieu_mau::kq_cho;
use crate::dung_chung::lien_ket_van_khan;
use crate::giai_nghia;
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, DangNhap, Man, bieu_tuong};
use crate::o_ngay::{ONgay, o_ngay};

/// Một ngày trong bản xem trước.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dong {
    /// Tên.
    pub ten: String,
    /// Ngày dương `YYYY-MM-DD`.
    pub iso: String,
    /// "Thứ Tư, 23/12/2026".
    pub ngay: String,
    /// "15/11 âm lịch".
    pub am: String,
    /// Mã bài văn khấn.
    pub bai: Option<&'static str>,
}

/// Số ngày hiện ngay ở bản xem trước; phần còn lại gập trong "Xem tất cả".
const HIEN: usize = 8;

fn o_chon(h: &mut Html, ten: &str, chu: &str, phu: &str, bat: &[ThuocTinh<'_>]) {
    h.the("label", &[("class", "nn-o")], |h| {
        let mut tt: Vec<ThuocTinh<'_>> = vec![("type", "checkbox"), ("name", ten), ("value", "1")];
        tt.extend_from_slice(bat);
        h.the_rong("input", &tt);
        h.the("span", &[], |h| {
            h.the_chu("b", &[], chu);
            if !phu.is_empty() {
                h.the_chu("small", &[("class", "mu")], phu);
            }
        });
    });
}

fn nut_xoa(h: &mut Html) {
    h.the(
        "button",
        &[
            ("type", "button"),
            ("class", "nut-tron nn-xoa"),
            ("aria-label", "Bỏ dòng này"),
            ("data-bo", "1"),
        ],
        |h| bieu_tuong(h, "i-dong"),
    );
}

fn dong_gio(h: &mut Html) {
    h.the("div", &[("class", "nn-dong nn-gio")], |h| {
        h.the_rong(
            "input",
            &[
                ("type", "text"),
                ("name", "gten"),
                ("placeholder", "Giỗ ai, ví dụ ông nội"),
                ("aria-label", "Giỗ ai"),
                ("maxlength", "60"),
            ],
        );
        o_ngay(
            h,
            &ONgay {
                ten: ("gd", "gm", None),
                nhan: "Ngày giỗ âm lịch",
                lich: ("", "1"),
                bat_buoc: false,
            },
        );
        nut_xoa(h);
    });
}

fn dong_ngay(h: &mut Html) {
    h.the("div", &[("class", "nn-dong nn-ngay")], |h| {
        h.the_rong(
            "input",
            &[
                ("type", "text"),
                ("name", "nten"),
                ("placeholder", "Việc, ví dụ khai trương"),
                ("aria-label", "Việc"),
                ("maxlength", "60"),
            ],
        );
        h.the_rong(
            "input",
            &[
                ("type", "date"),
                ("name", "nngay"),
                ("min", "1900-01-01"),
                ("max", "2100-12-31"),
                ("aria-label", "Ngày dương lịch"),
            ],
        );
        nut_xoa(h);
    });
}

fn nhom_dong(h: &mut Html, ma: &str, tieu_de: &str, them: &str, dong: fn(&mut Html)) {
    h.the(
        "fieldset",
        &[("class", "nn-nhom"), ("data-nhom", ma)],
        |h| {
            h.the_chu("legend", &[], tieu_de);
            h.the("div", &[("class", "nn-ds")], dong);
            h.the_chu(
                "button",
                &[
                    ("type", "button"),
                    ("class", "nut phu can-js"),
                    ("data-them", ma),
                ],
                them,
            );
        },
    );
}

fn o_luachon(h: &mut Html, ten: &str, nhan: &str, muc: &[(&str, &str)]) {
    h.the("label", &[("class", "nn-lc")], |h| {
        h.the_chu("span", &[], nhan);
        h.the("select", &[("name", ten)], |h| {
            for (gt, chu) in muc {
                h.the_chu("option", &[("value", gt)], chu);
            }
        });
    });
}

fn bieu_mau(h: &mut Html, bc: &BoiCanh<'_>) {
    let action = bc.lien_ket("phan/nhac-ngay");
    let tep = bc.lien_ket("phan/nhac-ngay-tep");
    let bat: &[ThuocTinh<'_>] = &[("checked", "checked")];
    h.the(
        "form",
        &[
            ("class", "wg hn-form nn-form"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", "nhac-ngay"),
            ("data-dich", "#ket-qua"),
            ("autocomplete", "off"),
        ],
        |h| {
            h.the("fieldset", &[("class", "nn-nhom")], |h| {
                h.the_chu("legend", &[], "Nhắc những ngày nào");
                o_chon(h, "mung1", "Mùng 1 hằng tháng", "", bat);
                o_chon(h, "ram", "Rằm hằng tháng", "", bat);
                o_chon(
                    h,
                    "le",
                    "Tết và lễ",
                    "Ông Táo, giao thừa, Thanh Minh, Đoan Ngọ, rằm tháng Bảy và năm lễ khác",
                    bat,
                );
            });
            nhom_dong(h, "gio", "Giỗ, theo ngày âm lịch", "Thêm giỗ", dong_gio);
            nhom_dong(h, "ngay", "Ngày tốt đã chọn", "Thêm ngày", dong_ngay);
            h.the("div", &[("class", "nn-lcs")], |h| {
                o_luachon(
                    h,
                    "nhac",
                    "Giờ nhắc",
                    &[
                        ("toi", "18:00 hôm trước"),
                        ("sang", "6:00 sáng hôm đó"),
                        ("ca-hai", "Cả hai lần"),
                    ],
                );
                o_luachon(
                    h,
                    "nam",
                    "Trong bao lâu",
                    &[
                        ("1", "1 năm"),
                        ("2", "2 năm"),
                        ("3", "3 năm"),
                        ("5", "5 năm"),
                    ],
                );
            });
            o_chon(
                h,
                "som",
                "Nhắc thêm trước 3 ngày",
                "Cho giỗ, lễ và ngày tốt, để kịp sắm lễ",
                bat,
            );
            o_chon(
                h,
                "bai",
                "Chép cả bài văn khấn vào lịch",
                "Đọc được khi không có mạng, tệp nặng hơn",
                &[],
            );
            h.the("div", &[("class", "nn-nut")], |h| {
                h.the_chu(
                    "button",
                    &[
                        ("type", "submit"),
                        ("class", "nut"),
                        ("formaction", &tep),
                        ("data-tep", "1"),
                    ],
                    "Tải lịch nhắc",
                );
                h.the_chu(
                    "button",
                    &[("type", "submit"), ("class", "nut phu")],
                    "Xem trước",
                );
            });
            noi_luu(h, bc);
        },
    );
    for (id, dong) in [
        ("mau-gio", dong_gio as fn(&mut Html)),
        ("mau-ngay", dong_ngay),
    ] {
        h.the("template", &[("id", id)], dong);
    }
}

/// Lời ghi danh sách được nhớ ở đâu, kèm phần đồng bộ khi máy chủ bật đăng nhập.
fn noi_luu(h: &mut Html, bc: &BoiCanh<'_>) {
    let tat = bc.dang_nhap() == DangNhap::Tat;
    h.the_chu(
        "small",
        &[("class", "mu")],
        if tat {
            "Tên và ngày giỗ chỉ nhớ trên máy này, máy chủ không lưu."
        } else {
            "Tên và ngày giỗ chỉ nhớ trên máy này. Máy chủ chỉ lưu khi bật đồng bộ sau khi đăng nhập."
        },
    );
    if !tat {
        dong_bo(h);
    }
}

/// Đồng bộ danh sách qua tài khoản; `hop-nhac.js` hiện nút nào tùy sổ và danh sách trên máy này.
fn dong_bo(h: &mut Html) {
    h.the("div", &[("class", "nn-tk qid-in"), ("hidden", "")], |h| {
        h.the_chu("b", &[], "Đồng bộ qua tài khoản");
        h.the(
            "p",
            &[("class", "mu nn-tk-msg"), ("role", "status")],
            |_| {},
        );
        h.the("div", &[("class", "nn-nut")], |h| {
            for (viec, chu) in [
                ("bat", "Bật đồng bộ"),
                ("lay", "Lấy danh sách trong tài khoản"),
                ("day", "Dùng danh sách trên máy này"),
                ("tat", "Ngừng và xóa khỏi tài khoản"),
            ] {
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut phu"),
                        ("data-tk", viec),
                        ("hidden", ""),
                    ],
                    chu,
                );
            }
        });
    });
}

/// Cách đưa tệp vào lịch của từng loại máy.
fn cach_them(h: &mut Html) {
    h.the("details", &[("class", "wg nn-cach"), ("open", "open")], |h| {
        h.the_chu("summary", &[], "Đưa tệp vào lịch điện thoại");
        h.the("dl", &[], |h| {
            for (may, cach) in [
                (
                    "iPhone",
                    "Mở trang này bằng Safari rồi bấm Tải lịch nhắc. Mở tệp vừa tải và chọn thêm tất cả vào Lịch.",
                ),
                (
                    "Android, Google Lịch",
                    "Google chỉ cho nhập tệp trên máy tính: mở calendar.google.com, vào Cài đặt, chọn Nhập và xuất. \
                     Lịch trên điện thoại cùng tài khoản sẽ có theo.",
                ),
                (
                    "Giờ nhắc trên Google Lịch",
                    "Google Lịch có thể bỏ giờ nhắc trong tệp. Khi đó đặt thông báo mặc định cho lịch vừa nhập.",
                ),
                (
                    "Nhập lại lần sau",
                    "Nên tạo một lịch riêng tên QMystic để nhập vào. Muốn làm lại thì xóa lịch đó, khỏi bị trùng.",
                ),
            ] {
                h.the_chu("dt", &[], may);
                h.the_chu("dd", &[], cach);
            }
        });
    });
}

/// Trang đầy đủ; `ket_qua` là đoạn của một lần gửi không có JavaScript.
pub fn trang(bc: &BoiCanh<'_>, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::NhacNgay, |h| {
        h.the(
            "section",
            &[
                ("class", "scr hn nn"),
                ("aria-labelledby", "h-man"),
                ("data-man", "nhac-ngay"),
            ],
            |h| {
                h.the("div", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-man")], "Nhắc ngày");
                    h.the_chu(
                        "p",
                        &[("class", "mu")],
                        "Đưa rằm, mùng 1, lễ, giỗ vào lịch điện thoại, kèm văn khấn.",
                    );
                });
                giai_nghia::the(h, &giai_nghia::NHAC_NGAY);
                h.the("div", &[("class", "hn-wrap")], |h| {
                    h.the("div", &[("class", "hn-cot")], |h| bieu_mau(h, bc));
                    h.the("div", &[("class", "hn-cot")], |h| {
                        h.the("div", &[("id", "ket-qua"), ("class", "hn-kq")], |h| {
                            match ket_qua {
                                // Đoạn do `ket_qua` hoặc `phan::loi` dựng, đã thoát.
                                Some(k) => {
                                    h.chen_html_khong_thoat(k);
                                }
                                None => kq_cho(h, Man::NhacNgay.bieu_tuong(), &[]),
                            }
                        });
                        cach_them(h);
                    });
                });
            },
        );
    })
}

fn danh_sach(h: &mut Html, bc: &BoiCanh<'_>, ds: &[Dong]) {
    h.the("ol", &[("class", "nn-xem")], |h| {
        for d in ds {
            h.the("li", &[], |h| {
                h.the("div", &[], |h| {
                    h.the_chu("b", &[], &d.ten);
                    h.the("small", &[("class", "mu")], |h| {
                        h.the_chu("time", &[("datetime", &d.iso)], &d.ngay);
                        h.chu(", ");
                        h.chu(&d.am);
                    });
                });
                if let Some(bai) = d.bai {
                    let href = lien_ket_van_khan(bc, bai, &d.iso);
                    let nhan = format!("Văn khấn {}", d.ten);
                    h.the_chu("a", &[("href", &href), ("aria-label", &nhan)], "Văn khấn");
                }
            });
        }
    });
}

/// Đoạn xem trước của `POST /phan/nhac-ngay`.
pub fn ket_qua(bc: &BoiCanh<'_>, ds: &[Dong]) -> String {
    let mut h = Html::new();
    h.the("section", &[("class", "wg")], |h| {
        h.the_chu("h2", &[], &format!("{} ngày sẽ nhắc", ds.len()));
        let (dau, con) = ds.split_at(ds.len().min(HIEN));
        danh_sach(h, bc, dau);
        if !con.is_empty() {
            h.the("details", &[("class", "nn-con")], |h| {
                h.the_chu("summary", &[], &format!("Xem {} ngày còn lại", con.len()));
                danh_sach(h, bc, con);
            });
        }
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::{Dong, ket_qua, trang};
    use crate::khung::{BoiCanh, DangNhap};

    #[test]
    fn xem_truoc_va_thoat() {
        let bang: [(&str, &str); 0] = [];
        let bc = BoiCanh::new("/khk", &bang);
        let d = Dong {
            ten: "Giỗ <b>".into(),
            iso: "2027-01-15".into(),
            ngay: "Thứ Sáu, 15/01/2027".into(),
            am: "8/12 âm lịch".into(),
            bai: Some("gio_thuong"),
        };
        let html = ket_qua(&bc, &vec![d; 10]);
        assert!(html.contains("10 ngày sẽ nhắc") && html.contains("Xem 2 ngày còn lại"));
        assert!(html.contains("Giỗ &lt;b&gt;") && !html.contains("Giỗ <b>"));
        assert!(html.contains("/khk/van-khan?bai=gio_thuong&amp;ngay=2027-01-15"));
        assert!(!trang(&bc, None).contains("data-tk"));
        let co = BoiCanh::new("/khk", &bang).voi_dang_nhap(DangNhap::NguoiDaCo);
        assert!(trang(&co, None).contains("data-tk=\"bat\""));
        assert!(trang(&bc, None).contains("formaction=\"/khk/phan/nhac-ngay-tep\""));
    }
}
