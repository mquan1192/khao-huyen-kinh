//! Chọn ngày (`/chon-ngay`): biểu mẫu chọn việc, người liên quan (vai, ngày sinh dương lịch), hướng lưng
//! nhà, khoảng tháng; kết quả (đoạn HTML của `POST /phan/chon-ngay`) gồm tóm tắt, chú giải năm mức,
//! ngày tốt nhất, tục lệ Việt, lịch từng tháng có điểm và màu theo mức, và bảng chi tiết của từng
//! ngày (thần tốt xấu, hợp xung tuổi, tục lệ, giờ dùng được, giờ hoàng đạo, tháng đại lợi của lễ cưới).
//!
//! Ngày sinh chỉ đi trong thân `POST`, không vào URL. Bảng chi tiết của mọi ngày nằm sẵn trong đoạn
//! (ẩn, hiện khi chạm ngày hoặc theo `#n-<ngày>` khi không có JavaScript) nên chạm ngày không phải gửi
//! lại dữ liệu cá nhân.

use std::collections::BTreeMap;

use std::fmt::Write as _;

use serde_json::Value;

use crate::dung_chung::{
    TIEU_DE_THU, dung, ghi_chu_nguon, khung_gio, lien_ket_van_khan, ma_hoa_query, mang, ngay_thang,
    o_trong_dau, s, so, so_ngay_thang, tach_iso, thu_so,
};
use crate::giai_nghia;
use crate::html::{Html, ThuocTinh};
use crate::khung::{self, BoiCanh, Man, bieu_tuong, chu_han, thuat_ngu};

/// Dữ liệu của biểu mẫu.
#[derive(Debug, Clone, Copy)]
pub struct BieuMau<'a> {
    /// `GET /api/trach-nhat/actions`: `{"actions": {chữ Hán: tên Việt}}`.
    pub viec: &'a Value,
    /// `GET /api/xem-ngay/roles`: vai của từng việc.
    pub vai: &'a Value,
    /// Năm hiện tại (ô "Năm" có ba năm từ đây).
    pub nam: i64,
}

/// Chín việc hay chọn: (mã sách, tên, biểu tượng nét của riêng màn này).
const VIEC_CHINH: [(&str, &str, &str); 9] = [
    ("嫁娶", "Cưới gả", "ia-cuoi"),
    ("納采問名", "Dạm hỏi", "ia-dam-hoi"),
    ("興造動土", "Động thổ", "ia-dong-tho"),
    ("修造動土", "Sửa nhà", "ia-sua-nha"),
    ("移徙", "Chuyển nhà", "ia-chuyen-nha"),
    ("開市", "Khai trương", "ia-khai-truong"),
    ("交易", "Giao dịch", "ia-giao-dich"),
    ("出行", "Xuất hành", "ia-xuat-hanh"),
    ("安葬", "An táng", "ia-an-tang"),
];

/// Việc có bài khấn: (việc, mã lễ, tên nút).
const VIEC_VAN_KHAN: [(&str, &str, &str); 4] = [
    ("興造動土", "dong_tho", "Bài khấn động thổ"),
    ("修造動土", "dong_tho", "Bài khấn động thổ"),
    ("移徙", "nhap_trach", "Bài khấn nhập trạch"),
    ("開市", "khai_truong", "Bài khấn khai trương"),
];

/// Việc đời thường xếp nhóm ở ô "Việc khác": tên Việt lấy từ máy chủ.
const VIEC_NHOM: [(&str, &[&str]); 6] = [
    ("Cúng lễ", &["祭祀", "祈福", "求嗣", "解除"]),
    (
        "Nhà cửa",
        &["豎柱上梁", "苫蓋", "安牀", "開渠穿井", "破屋壊垣", "掃舍宇"],
    ),
    (
        "Học, việc làm, tiền bạc",
        &["入學", "上官赴任", "立券", "納財"],
    ),
    (
        "Gia đình, sức khỏe",
        &["會親友", "宴會", "求醫療病", "剃頭"],
    ),
    ("Vườn, chăn nuôi", &["栽種", "牧養", "納畜"]),
    ("Mồ mả", &["破土", "啓攢"]),
];

/// Hướng lưng nhà (chi): (mã, chữ hiện).
const LUNG_NHA: [(&str, &str); 13] = [
    ("", "Chưa rõ, bỏ qua"),
    ("子", "Tý · lưng quay Bắc"),
    ("丑", "Sửu · Đông Bắc lệch Bắc"),
    ("寅", "Dần · Đông Bắc lệch Đông"),
    ("卯", "Mão · lưng quay Đông"),
    ("辰", "Thìn · Đông Nam lệch Đông"),
    ("巳", "Tỵ · Đông Nam lệch Nam"),
    ("午", "Ngọ · lưng quay Nam"),
    ("未", "Mùi · Tây Nam lệch Nam"),
    ("申", "Thân · Tây Nam lệch Tây"),
    ("酉", "Dậu · lưng quay Tây"),
    ("戌", "Tuất · Tây Bắc lệch Tây"),
    ("亥", "Hợi · Tây Bắc lệch Bắc"),
];

/// Biểu tượng nét của chín việc (chỉ màn này dùng, nên nằm trong trang).
const SPRITE_VIEC: &str = "<svg class=\"sprite\" aria-hidden=\"true\" focusable=\"false\">\
<symbol id=\"ia-cuoi\" viewBox=\"0 0 24 24\"><circle cx=\"9\" cy=\"14.5\" r=\"5\"/><circle cx=\"15\" cy=\"14.5\" r=\"5\"/><path d=\"m12 3.5 1.6 2.2L12 8 10.4 5.7 12 3.5Z\"/></symbol>\
<symbol id=\"ia-dam-hoi\" viewBox=\"0 0 24 24\"><rect x=\"3\" y=\"6\" width=\"18\" height=\"12\" rx=\"2.5\"/><path d=\"m3.5 8 8.5 6 8.5-6\"/></symbol>\
<symbol id=\"ia-dong-tho\" viewBox=\"0 0 24 24\"><path d=\"m15.5 3.5 5 5\"/><path d=\"m13 6.5 4.5 4.5-3 .8-6.7 6.7a2.1 2.1 0 0 1-3-3l6.7-6.7.5-2.3Z\"/></symbol>\
<symbol id=\"ia-sua-nha\" viewBox=\"0 0 24 24\"><path d=\"m13.5 3.5 7 7-2.5 2.5-7-7z\"/><path d=\"M10.8 9.2 3.6 16.4a1.8 1.8 0 0 0 2.6 2.6l7.2-7.2\"/></symbol>\
<symbol id=\"ia-chuyen-nha\" viewBox=\"0 0 24 24\"><path d=\"m4 7.5 8-4 8 4v9l-8 4-8-4v-9Z\"/><path d=\"m4 7.5 8 4 8-4M12 11.5v9\"/></symbol>\
<symbol id=\"ia-khai-truong\" viewBox=\"0 0 24 24\"><path d=\"M4 9.5 5.6 4h12.8L20 9.5\"/><path d=\"M4 9.5a2.7 2.7 0 0 0 5.3 0 2.7 2.7 0 0 0 5.4 0 2.7 2.7 0 0 0 5.3 0\"/><path d=\"M5.5 12.5V20h13v-7.5M10 20v-4.5h4V20\"/></symbol>\
<symbol id=\"ia-giao-dich\" viewBox=\"0 0 24 24\"><path d=\"M5 8h13.5l-3-3M19 16H5.5l3 3\"/></symbol>\
<symbol id=\"ia-xuat-hanh\" viewBox=\"0 0 24 24\"><path d=\"M12 21s6-5.6 6-11a6 6 0 0 0-12 0c0 5.4 6 11 6 11Z\"/><circle cx=\"12\" cy=\"10\" r=\"2.2\"/></symbol>\
<symbol id=\"ia-an-tang\" viewBox=\"0 0 24 24\"><path d=\"M12 19.5c-4 0-7-3-7-7 3 0 5.5 1.2 7 3.5 1.5-2.3 4-3.5 7-3.5 0 4-3 7-7 7Z\"/><path d=\"M12 16c-1.5-2.5-1.5-6.5 0-10.5 1.5 4 1.5 8 0 10.5Z\"/></symbol>\
<symbol id=\"ia-khac\" viewBox=\"0 0 24 24\"><circle cx=\"6\" cy=\"12\" r=\"1.2\"/><circle cx=\"12\" cy=\"12\" r=\"1.2\"/><circle cx=\"18\" cy=\"12\" r=\"1.2\"/></symbol>\
</svg>";

/// Việc mặc định khi mở trang.
const VIEC_MAC_DINH: &str = "嫁娶";

/// Trang `/chon-ngay`: biểu mẫu và chỗ chèn kết quả (`ket_qua` có khi biểu mẫu gửi không có JS).
pub fn trang(bc: &BoiCanh<'_>, d: &BieuMau<'_>, ket_qua: Option<&str>) -> String {
    khung::trang(bc, Man::ChonNgay, |h| noi_dung(h, bc, d, ket_qua))
}

/// Nội dung `<main>` của trang.
pub fn noi_dung(h: &mut Html, bc: &BoiCanh<'_>, d: &BieuMau<'_>, ket_qua: Option<&str>) {
    h.the(
        "section",
        &[
            ("class", "scr cn"),
            ("aria-labelledby", "h-man"),
            ("data-man", "chon-ngay"),
        ],
        |h| {
            h.chen_html_khong_thoat(SPRITE_VIEC);
            h.the("div", &[("class", "tieu")], |h| {
                h.the_chu("h1", &[("id", "h-man")], "Chọn ngày");
                h.the_chu(
                    "p",
                    &[("class", "mu")],
                    "Chọn việc và nhập ngày sinh người liên quan. Mỗi ngày trong năm có một điểm từ 0 đến 10.",
                );
            });
            giai_nghia::the(h, &giai_nghia::CHON_NGAY);
            bieu_mau(h, bc, d);
            h.the(
                "div",
                &[("id", "ket-qua"), ("class", "ket-qua")],
                |h| {
                    if let Some(html) = ket_qua {
                        h.chen_html_khong_thoat(html);
                    }
                },
            );
        },
    );
}

/// Tên việc của một mã sách.
fn ten_viec<'v>(d: &'v BieuMau<'_>, han: &str) -> Option<&'v str> {
    d.viec.get("actions")?.get(han)?.as_str()
}

fn bieu_mau(h: &mut Html, bc: &BoiCanh<'_>, d: &BieuMau<'_>) {
    let action = bc.lien_ket("phan/chon-ngay");
    let vai = d.vai.to_string();
    h.the(
        "form",
        &[
            ("class", "wg cn-form"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", "chon-ngay"),
            ("data-vai", &vai),
            ("autocomplete", "off"),
        ],
        |h| {
            // Dòng tóm tắt hiện sau khi có kết quả (JS gấp biểu mẫu lại).
            h.the("div", &[("class", "cn-tom"), ("hidden", "hidden")], |h| {
                h.the("p", &[("class", "cn-tom-chu"), ("id", "cn-tom-chu")], |_| {});
                h.the_chu(
                    "button",
                    &[("type", "button"), ("class", "nut-phu"), ("data-sua", "1")],
                    "Sửa",
                );
            });
            h.the("div", &[("class", "cn-than")], |h| {
                h.the("div", &[("class", "cn-cot")], |h| {
                    chon_viec(h, d);
                    khoang_thoi_gian(h, d);
                    h.the("label", &[("class", "cn-nha"), ("id", "cn-nha")], |h| {
                        h.the_chu("span", &[("class", "lb")], "Lưng nhà quay về hướng nào");
                        h.the("select", &[("name", "site")], |h| {
                            for (v, t) in LUNG_NHA {
                                h.the_chu("option", &[("value", v)], t);
                            }
                        });
                        h.the_chu(
                            "small",
                            &[("class", "mu")],
                            "Việc làm nhà cần hướng lưng nhà để xét ngày xung. Chưa rõ thì bỏ qua; khi đó không ngày nào đạt mức Hợp.",
                        );
                    });
                });
                h.the("div", &[("class", "cn-cot")], |h| {
                    nguoi_lien_quan(h, d);
                });
            });
            h.the("div", &[("class", "cn-gui")], |h| {
                h.the_chu(
                    "button",
                    &[("type", "submit"), ("class", "pill cn-nut")],
                    "Tìm ngày hợp",
                );
            });
        },
    );
    mau_nguoi(h);
}

fn chon_viec(h: &mut Html, d: &BieuMau<'_>) {
    h.the("fieldset", &[("class", "cn-viec")], |h| {
        h.the_chu("legend", &[("class", "lb")], "Việc");
        h.the(
            "div",
            &[
                ("class", "viec"),
                ("role", "radiogroup"),
                ("aria-label", "Việc"),
            ],
            |h| {
                for (han, vi, icon) in VIEC_CHINH {
                    h.the("label", &[("class", "viec-o"), ("title", han)], |h| {
                        let mut tt = vec![("type", "radio"), ("name", "act"), ("value", han)];
                        if han == VIEC_MAC_DINH {
                            tt.push(("checked", "checked"));
                        }
                        h.the_rong("input", &tt);
                        h.the("span", &[], |h| {
                            bieu_tuong(h, icon);
                            h.the_chu("b", &[], vi);
                        });
                    });
                }
            },
        );
        h.the("label", &[("class", "cn-khac")], |h| {
            h.the_chu("span", &[("class", "vh")], "Việc khác");
            h.the("select", &[("name", "khac")], |h| {
                h.the_chu("option", &[("value", "")], "Việc khác…");
                for (nhom, cac) in VIEC_NHOM {
                    h.the("optgroup", &[("label", nhom)], |h| {
                        for han in cac {
                            if let Some(vi) = ten_viec(d, han) {
                                h.the_chu("option", &[("value", han)], vi);
                            }
                        }
                    });
                }
                if let Some(tat_ca) = d.viec.get("actions").and_then(Value::as_object) {
                    let nhan = format!("Đủ {} việc theo sách", tat_ca.len());
                    h.the("optgroup", &[("label", &nhan)], |h| {
                        for (han, vi) in tat_ca {
                            let chu = format!("{} {han}", vi.as_str().unwrap_or_default());
                            h.the_chu("option", &[("value", han)], &chu);
                        }
                    });
                }
            });
        });
    });
}

/// Các vai của một việc.
fn vai_cua<'v>(d: &'v BieuMau<'_>, viec: &str) -> &'v [Value] {
    d.vai
        .get("roles")
        .and_then(|r| r.get(viec))
        .or_else(|| d.vai.get("default"))
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

fn nguoi_lien_quan(h: &mut Html, d: &BieuMau<'_>) {
    let toi_da = d.vai.get("max_people").and_then(Value::as_i64).unwrap_or(6);
    let toi_da = toi_da.to_string();
    h.the(
        "fieldset",
        &[("class", "cn-nguoi"), ("data-toi-da", &toi_da)],
        |h| {
            h.the_chu("legend", &[("class", "lb")], "Người liên quan, ngày sinh dương lịch");
            h.the("div", &[("class", "nguoi-ds"), ("id", "nguoi-ds")], |h| {
                let vai = vai_cua(d, VIEC_MAC_DINH);
                for v in vai.iter().filter(|v| dung(v, "first")) {
                    dong_nguoi(h, vai, s(v, "key"));
                }
            });
            h.the(
                "button",
                &[("type", "button"), ("class", "nut-phu"), ("data-them", "1")],
                |h| {
                    bieu_tuong(h, "i-them");
                    h.chu("Thêm người");
                },
            );
            h.the_chu(
                "small",
                &[("class", "mu cn-rieng")],
                "Ngày sinh chỉ gửi khi bấm tìm, không nằm trong địa chỉ trang. Trình duyệt nhớ lại ở máy này.",
            );
        },
    );
}

/// Một dòng người: vai, tên (tùy ý), ngày sinh, nút bỏ.
fn dong_nguoi(h: &mut Html, vai: &[Value], chon: &str) {
    h.the("div", &[("class", "nguoi")], |h| {
        h.the("select", &[("name", "prole"), ("aria-label", "Vai")], |h| {
            for v in vai {
                let mut tt = vec![("value", s(v, "key"))];
                if s(v, "key") == chon {
                    tt.push(("selected", "selected"));
                }
                h.the_chu("option", &tt, s(v, "vi"));
            }
        });
        h.the_rong(
            "input",
            &[
                ("name", "pname"),
                ("type", "text"),
                ("maxlength", "40"),
                ("placeholder", "Tên (tùy ý)"),
                ("aria-label", "Tên, không bắt buộc"),
            ],
        );
        h.the_rong(
            "input",
            &[
                ("name", "pbirth"),
                ("type", "date"),
                ("min", "1900-01-01"),
                ("max", "2100-12-31"),
                ("aria-label", "Ngày sinh dương lịch"),
            ],
        );
        h.the(
            "button",
            &[
                ("type", "button"),
                ("class", "xoa"),
                ("aria-label", "Bỏ người này"),
                ("data-bo", "1"),
            ],
            |h| bieu_tuong(h, "i-dong"),
        );
        let gt = vai
            .iter()
            .find(|v| s(v, "key") == chon)
            .map_or("", |v| s(v, "hint_vi"));
        h.the_chu("small", &[("class", "nguoi-ct mu")], gt);
    });
}

/// Dòng mẫu cho JavaScript thêm người (không có vai; JS điền).
fn mau_nguoi(h: &mut Html) {
    h.the("template", &[("id", "mau-nguoi")], |h| {
        dong_nguoi(h, &[], "");
    });
}

fn khoang_thoi_gian(h: &mut Html, d: &BieuMau<'_>) {
    h.the("fieldset", &[("class", "cn-khoang")], |h| {
        h.the_chu("legend", &[("class", "lb")], "Xem trong");
        h.the("div", &[("class", "cn-khoang-o")], |h| {
            h.the("label", &[], |h| {
                h.the_chu("span", &[("class", "vh")], "Năm");
                h.the("select", &[("name", "year")], |h| {
                    for (i, n) in (d.nam..d.nam + 3).enumerate() {
                        let v = n.to_string();
                        let mut tt = vec![("value", v.as_str())];
                        if i == 0 {
                            tt.push(("selected", "selected"));
                        }
                        h.the_chu("option", &tt, &format!("Năm {n}"));
                    }
                });
            });
            h.the("label", &[], |h| {
                h.the_chu("span", &[("class", "lb")], "Từ");
                h.the("select", &[("name", "tu")], |h| thang_chon(h, 1));
            });
            h.the("label", &[], |h| {
                h.the_chu("span", &[("class", "lb")], "đến");
                h.the("select", &[("name", "den")], |h| thang_chon(h, 12));
            });
        });
    });
}

fn thang_chon(h: &mut Html, mac_dinh: i64) {
    for m in 1..=12 {
        let v = m.to_string();
        let mut tt = vec![("value", v.as_str())];
        if m == mac_dinh {
            tt.push(("selected", "selected"));
        }
        h.the_chu("option", &tt, &format!("Tháng {m}"));
    }
}

// ---------------------------------------------------------------------------------------------
// Kết quả

/// Kết quả cần dựng.
#[derive(Debug, Clone, Copy)]
pub struct KetQua<'a> {
    /// Kết quả của `POST /api/xem-ngay` (`KHK_XEM_NGAY_V1`).
    pub r: &'a Value,
    /// Hôm nay, `YYYY-MM-DD` (để đánh dấu ô).
    pub hom_nay: &'a str,
}

/// Đoạn kết quả.
pub fn ket_qua(bc: &BoiCanh<'_>, k: &KetQua<'_>) -> String {
    let r = k.r;
    let mut h = Html::new();
    let viec = s(r, "action");
    let range = mang(r, "range");
    let dau = range.first().and_then(Value::as_str).unwrap_or_default();
    let cuoi = range.get(1).and_then(Value::as_str).unwrap_or_default();
    let nam = tach_iso(dau).0;
    let nam_s = nam.to_string();
    h.the(
        "div",
        &[
            ("class", "cn-kq"),
            ("data-viec", viec),
            ("data-nam", &nam_s),
            ("data-tom", &tom_tat(r, nam)),
        ],
        |h| {
            h.the("div", &[("class", "cn-dau")], |h| {
                tom_tat_the(h, r, nam);
                tuc_viet(h, r);
            });
            lich(h, bc, k, dau, cuoi);
            ghi_chu_nguon(h, mang(r, "warnings"));
        },
    );
    h.xong()
}

/// Dòng tóm tắt (cho biểu mẫu gấp lại): "Cưới gả · 2027 · Chú rể Ất Hợi · Cô dâu Đinh Sửu".
fn tom_tat(r: &Value, nam: i64) -> String {
    let mut t = format!("{} · {nam}", s(r, "action_vi"));
    for p in mang(r, "people") {
        let ten = s(p, "name");
        let vai = s(p, "role_vi");
        let ten = if ten == vai || vai.is_empty() {
            ten.to_owned()
        } else {
            format!("{vai} {ten}")
        };
        let _ = write!(t, " · {ten} {}", s(p, "year_ganzhi_vi"));
    }
    if let Some(site) = r.get("site").filter(|x| x.is_object()) {
        let _ = write!(t, " · Tọa {}", s(site, "sitting_branch"));
    }
    t
}

fn muc<'v>(r: &'v Value, key: &str) -> Option<&'v Value> {
    mang(r, "scale").iter().find(|m| s(m, "key") == key)
}

fn tom_tat_the(h: &mut Html, r: &Value, nam: i64) {
    h.the("article", &[("class", "wg cn-tom-the")], |h| {
        h.the("header", &[("class", "cn-tieu")], |h| {
            h.the_chu(
                "h2",
                &[("class", "cn-h2")],
                &format!("{} · {nam}", s(r, "action_vi")),
            );
            h.the("ul", &[("class", "cn-nguoi-chip")], |h| {
                for p in mang(r, "people") {
                    h.the("li", &[], |h| {
                        let vai = s(p, "role_vi");
                        let ten_rieng = !vai.is_empty() && vai != s(p, "name");
                        if ten_rieng {
                            h.the_chu("small", &[], vai);
                        }
                        // Tên người xem gõ thì giữ nguyên ở bản tiếng Anh, tiếng Nhật.
                        let tt: &[ThuocTinh<'_>] = if ten_rieng {
                            &[("translate", "no")]
                        } else {
                            &[]
                        };
                        h.the_chu("b", tt, s(p, "name"));
                        h.chu(&format!(" · {}", s(p, "year_ganzhi_vi")));
                    });
                }
                if let Some(site) = r.get("site").filter(|x| x.is_object()) {
                    h.the("li", &[], |h| {
                        h.the_chu("small", &[], "Lưng nhà");
                        h.the_chu("b", &[], s(site, "sitting_branch"));
                    });
                }
            });
        });
        // Chú giải năm mức, kèm số ngày mỗi mức.
        let dem = r.get("counts");
        h.the("ul", &[("class", "chu-giai")], |h| {
            for m in mang(r, "scale") {
                let lop = format!("lv-{}", s(m, "key"));
                let goi_y = format!(
                    "{}–{} điểm. {}",
                    so(m, "min"),
                    so(m, "max"),
                    s(m, "rule_vi")
                );
                h.the("li", &[("class", &lop), ("title", &goi_y)], |h| {
                    h.the("i", &[("aria-hidden", "true")], |_| {});
                    h.the_chu("span", &[], s(m, "vi"));
                    h.the_chu("small", &[], &format!("{}–{}", so(m, "min"), so(m, "max")));
                    let n = dem.map_or(0, |c| so(c, s(m, "key")));
                    h.the_chu("em", &[("class", "so-ngay")], &format!("{n} ngày"));
                });
            }
        });
        ngay_tot_nhat(h, r);
    });
}

fn ngay_tot_nhat(h: &mut Html, r: &Value) {
    let mut tot: Vec<&Value> = mang(r, "days")
        .iter()
        .filter(|d| so(d, "score") >= 7)
        .collect();
    tot.sort_by(|a, b| {
        so(b, "score")
            .cmp(&so(a, "score"))
            .then_with(|| s(a, "date").cmp(s(b, "date")))
    });
    h.the("div", &[("class", "cn-tot")], |h| {
        if tot.is_empty() {
            h.the_chu(
                "p",
                &[("class", "mu")],
                if dung(r, "needs_site") {
                    "Không có ngày nào đạt mức Hợp. Chọn hướng lưng nhà ở biểu mẫu để xét đủ."
                } else {
                    "Không có ngày nào đạt mức Hợp trong khoảng này."
                },
            );
            return;
        }
        h.the_chu("h3", &[("class", "lb")], "Ngày tốt nhất");
        h.the("ul", &[("class", "cn-chip")], |h| {
            for d in tot.iter().take(6) {
                let href = format!("#n-{}", s(d, "date"));
                let lop = format!("chip lv-{}", s(d, "level"));
                h.the("li", &[], |h| {
                    h.the(
                        "a",
                        &[("href", &href), ("class", &lop), ("data-d", s(d, "date"))],
                        |h| {
                            h.chu(&ngay_thang(s(d, "date")));
                            h.the_chu("small", &[], &so(d, "score").to_string());
                        },
                    );
                });
            }
        });
    });
}

/// Tên thuật ngữ của một cờ tục lệ.
fn thuat_ngu_tuc(ma: &str) -> Option<&'static str> {
    match ma {
        "KIM_LAU" => Some("Kim Lâu"),
        "HOANG_OC" => Some("Hoang Ốc"),
        "TAM_TAI" => Some("Tam Tai"),
        "TAM_NUONG" => Some("Tam Nương"),
        "NGUYET_KY" => Some("Nguyệt Kỵ"),
        _ => None,
    }
}

fn co_tuc(h: &mut Html, f: &Value, lop: &'static str) {
    h.the("span", &[("class", lop)], |h| {
        match thuat_ngu_tuc(s(f, "code")) {
            Some(t) if s(f, "vi").starts_with(t) => {
                thuat_ngu(h, t, t);
                h.chu(&s(f, "vi")[t.len()..]);
            }
            _ => {
                h.chu(s(f, "vi"));
            }
        }
        if !s(f, "note_vi").is_empty() {
            h.the_chu(
                "small",
                &[("title", s(f, "note_vi"))],
                "thuộc 8 tuổi không kỵ",
            );
        }
    });
}

fn tuc_viet(h: &mut Html, r: &Value) {
    let ds = mang(r, "tuc_viet");
    let thang_cuoi = mang(r, "thang_cuoi");
    let ghi_chu: Vec<&str> = mang(r, "people")
        .iter()
        .map(|p| s(p, "note_vi"))
        .filter(|t| !t.is_empty())
        .collect();
    if ds.is_empty() && thang_cuoi.is_empty() && ghi_chu.is_empty() {
        return;
    }
    let pham = ds.iter().filter(|t| !mang(t, "flags").is_empty()).count();
    let mut tt = vec![("class", "wg cn-tuc")];
    if pham > 0 {
        tt.push(("open", "open"));
    }
    h.the("details", &tt, |h| {
        h.the("summary", &[], |h| {
            h.the_chu("b", &[], "Tục lệ Việt");
            h.chu(" · ");
            if pham > 0 {
                h.the_chu(
                    "span",
                    &[("class", "co-pham")],
                    &format!("{pham} năm có phạm"),
                );
            } else {
                h.the_chu("span", &[("class", "khong-pham")], "không phạm");
            }
        });
        h.the("ul", &[("class", "tuc-ds")], |h| {
            for t in ds {
                h.the("li", &[], |h| {
                    h.the_chu("b", &[], s(t, "person"));
                    h.chu(&format!(
                        ", năm {}, {} tuổi mụ: ",
                        s(t, "lunar_year_vi"),
                        so(t, "tuoi_mu")
                    ));
                    let co = mang(t, "flags");
                    if co.is_empty() {
                        h.the_chu("span", &[("class", "khong-pham")], "không phạm");
                    }
                    for f in co {
                        co_tuc(h, f, "chip warn");
                    }
                });
            }
        });
        for t in thang_cuoi {
            h.the("p", &[("class", "cn-thang-loi")], |h| {
                thuat_ngu(h, "Tháng đại lợi", "Tháng đại lợi");
                h.chu(&format!(" theo tuổi {}: ", s(t, "person")));
                let ds: Vec<String> = mang(t, "dai_loi_months")
                    .iter()
                    .filter_map(Value::as_i64)
                    .map(|m| m.to_string())
                    .collect();
                h.the_chu("b", &[], &format!("tháng {} âm lịch", ds.join(" và ")));
            });
        }
        for g in ghi_chu {
            h.the_chu("p", &[("class", "mu")], g);
        }
    });
}

/// Cặp (năm, tháng) từ ngày đầu tới ngày cuối của khoảng.
fn cac_thang(dau: &str, cuoi: &str) -> Vec<(i64, i64)> {
    let (n0, t0, _) = tach_iso(dau);
    let (n1, t1, _) = tach_iso(cuoi);
    let mut ra = Vec::new();
    let (mut n, mut t) = (n0, t0);
    while (n, t) <= (n1, t1) && ra.len() < 14 {
        ra.push((n, t));
        t += 1;
        if t > 12 {
            t = 1;
            n += 1;
        }
    }
    ra
}

fn lich(h: &mut Html, bc: &BoiCanh<'_>, k: &KetQua<'_>, dau: &str, cuoi: &str) {
    let r = k.r;
    let theo_ngay: BTreeMap<&str, &Value> =
        mang(r, "days").iter().map(|d| (s(d, "date"), d)).collect();
    let thang = cac_thang(dau, cuoi);
    let dau_t = thang.first().copied().unwrap_or((0, 1));
    let (hn_n, hn_t, _) = tach_iso(k.hom_nay);
    let thang_dau = if thang.contains(&(hn_n, hn_t)) {
        (hn_n, hn_t)
    } else {
        dau_t
    };
    h.the(
        "div",
        &[("class", "cn-bo-cuc"), ("data-view", "nam")],
        |h| {
            h.the("div", &[("class", "lg cn-lich")], |h| {
                h.the(
                    "span",
                    &[("class", "lg__lens"), ("aria-hidden", "true")],
                    |_| {},
                );
                h.the("div", &[("class", "cn-dk can-js")], |h| {
                    h.the(
                        "div",
                        &[
                            ("class", "sub"),
                            ("role", "group"),
                            ("aria-label", "Kiểu xem"),
                        ],
                        |h| {
                            h.the_chu(
                                "button",
                                &[
                                    ("type", "button"),
                                    ("data-xem", "nam"),
                                    ("aria-pressed", "true"),
                                ],
                                "Cả năm",
                            );
                            h.the_chu(
                                "button",
                                &[
                                    ("type", "button"),
                                    ("data-xem", "thang"),
                                    ("aria-pressed", "false"),
                                ],
                                "Từng tháng",
                            );
                        },
                    );
                    h.the("div", &[("class", "cn-dk-thang")], |h| {
                        h.the(
                            "button",
                            &[
                                ("type", "button"),
                                ("class", "nut-tron nho"),
                                ("data-buoc", "-1"),
                                ("aria-label", "Tháng trước"),
                            ],
                            |h| bieu_tuong(h, "i-trai"),
                        );
                        h.the_chu(
                            "b",
                            &[("class", "cn-ten-thang"), ("aria-live", "polite")],
                            "",
                        );
                        h.the(
                            "button",
                            &[
                                ("type", "button"),
                                ("class", "nut-tron nho"),
                                ("data-buoc", "1"),
                                ("aria-label", "Tháng sau"),
                            ],
                            |h| bieu_tuong(h, "i-phai"),
                        );
                    });
                });
                h.the("div", &[("class", "cn-nam")], |h| {
                    for (n, t) in &thang {
                        luoi_thang(h, *n, *t, &theo_ngay, k.hom_nay, (*n, *t) == thang_dau);
                    }
                });
            });
            h.the("div", &[("class", "cn-cts"), ("id", "cn-cts")], |h| {
                h.the_chu(
                    "p",
                    &[("class", "cn-goi-y mu")],
                    "Chạm một ngày để xem thần tốt xấu, hợp xung tuổi và giờ tốt.",
                );
                for d in mang(r, "days") {
                    chi_tiet(h, bc, r, d);
                }
            });
        },
    );
}

#[expect(clippy::fn_params_excessive_bools, reason = "cờ trình bày của tháng")]
fn luoi_thang(
    h: &mut Html,
    nam: i64,
    thang: i64,
    theo_ngay: &BTreeMap<&str, &Value>,
    hom_nay: &str,
    hien: bool,
) {
    let ma = format!("{nam}-{thang:02}");
    let lop = if hien {
        "cn-thang wg is-cur"
    } else {
        "cn-thang wg"
    };
    h.the(
        "section",
        &[
            ("class", lop),
            ("data-thang", &ma),
            ("aria-label", &format!("Tháng {thang}/{nam}")),
        ],
        |h| {
            h.the("h3", &[("class", "cn-mt")], |h| {
                h.the_chu(
                    "button",
                    &[("type", "button"), ("class", "cn-mt-nut"), ("data-mo", &ma)],
                    &format!("Tháng {thang}"),
                );
                h.the_chu("span", &[("class", "cn-mt-nam")], &format!("/{nam}"));
            });
            h.the("div", &[("class", "cn-luoi")], |h| {
                for t in TIEU_DE_THU {
                    h.the_chu("span", &[("class", "thu")], t);
                }
                for _ in 0..o_trong_dau(nam, thang) {
                    h.the(
                        "span",
                        &[("class", "ngay trong"), ("aria-hidden", "true")],
                        |_| {},
                    );
                }
                for n in 1..=so_ngay_thang(nam, thang) {
                    let iso = format!("{nam}-{thang:02}-{n:02}");
                    match theo_ngay.get(iso.as_str()) {
                        Some(d) => o_ngay(h, d, &iso, n, thang, iso == hom_nay),
                        None => {
                            h.the_chu("span", &[("class", "ngay ngoai")], &n.to_string());
                        }
                    }
                }
            });
        },
    );
}

#[expect(clippy::fn_params_excessive_bools, reason = "cờ đánh dấu hôm nay")]
fn o_ngay(h: &mut Html, d: &Value, iso: &str, n: i64, thang: i64, hom_nay: bool) {
    let tuc = mang(d, "tuc_ngay");
    let mut lop = format!("ngay lv-{}", s(d, "level"));
    if hom_nay {
        lop.push_str(" is-today");
    }
    if !tuc.is_empty() {
        lop.push_str(" co-tuc");
    }
    let mut nhan = format!("{n}/{thang}: {} {} điểm", s(d, "level_vi"), so(d, "score"));
    for t in tuc {
        nhan.push_str(", ");
        nhan.push_str(s(t, "vi"));
    }
    let href = format!("#n-{iso}");
    h.the(
        "a",
        &[
            ("href", &href),
            ("class", &lop),
            ("data-d", iso),
            ("aria-label", &nhan),
            ("title", &nhan),
        ],
        |h| {
            h.the_chu("span", &[("class", "d")], &n.to_string());
            if let Some(l) = d.get("lunar").filter(|l| l.is_object()) {
                let am = if so(l, "day") == 1 {
                    format!("{}/{}", so(l, "day"), so(l, "month"))
                } else {
                    so(l, "day").to_string()
                };
                h.the_chu("span", &[("class", "am")], &am);
            }
            h.the_chu("i", &[("class", "sc")], &so(d, "score").to_string());
        },
    );
}

/// Tên nút hiển thị của chip tên thần (Việt, chữ Hán bấm xem nghĩa).
fn chip_ten(h: &mut Html, ds: &[Value]) {
    for n in ds {
        h.the("span", &[("class", "chip")], |h| {
            h.chu(s(n, "vi"));
            h.chu(" ");
            chu_han(h, s(n, "han"), "han nho");
        });
    }
}

fn quan_he(ds: &[Value]) -> String {
    ds.iter()
        .map(|c| format!("{}: {}", s(c, "person"), s(c, "relation_vi")))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn dt(h: &mut Html, chu: &str) {
    h.the_chu("dt", &[], chu);
}

fn dt_term(h: &mut Html, term: &str, chu: &str) {
    h.the("dt", &[], |h| thuat_ngu(h, term, chu));
}

/// Bảng chi tiết của một ngày (ẩn cho tới khi chọn).
fn chi_tiet(h: &mut Html, bc: &BoiCanh<'_>, r: &Value, x: &Value) {
    let ngay = s(x, "date");
    let id = format!("n-{ngay}");
    let lop = format!("cn-ct wg lv-{}", s(x, "level"));
    let (nam, thang, so_ngay) = tach_iso(ngay);
    let nhan = format!("Ngày {so_ngay}/{thang}/{nam}");
    let muc_x = muc(r, s(x, "level"));
    h.the(
        "section",
        &[
            ("id", &id),
            ("class", &lop),
            ("hidden", "hidden"),
            ("aria-label", &nhan),
        ],
        |h| {
            h.the("header", &[("class", "cn-ct-dau")], |h| {
                h.the("div", &[], |h| {
                    h.the_chu(
                        "h3",
                        &[],
                        &format!(
                            "{}, {so_ngay:02}/{thang:02}/{nam}",
                            thu_so(so(x, "weekday"))
                        ),
                    );
                    h.the("p", &[("class", "mu")], |h| {
                        if let Some(l) = x.get("lunar").filter(|l| l.is_object()) {
                            h.chu(&format!(
                                "{}/{}{} ",
                                so(l, "day"),
                                so(l, "month"),
                                if dung(l, "is_leap") { " nhuận" } else { "" }
                            ));
                            thuat_ngu(h, "Âm lịch", "âm lịch");
                            h.chu(" · ngày ");
                        } else {
                            h.chu("Ngày ");
                        }
                        h.chu(s(x, "day_ganzhi_vi"));
                        h.chu(" ");
                        chu_han(h, s(x, "day_ganzhi"), "han nho");
                    });
                });
                h.the("div", &[("class", "diem")], |h| {
                    h.the_chu("b", &[], &so(x, "score").to_string());
                    h.the_chu("small", &[], muc_x.map_or(s(x, "level_vi"), |m| s(m, "vi")));
                });
            });
            h.the("dl", &[("class", "cn-dl")], |h| {
                chi_tiet_dl(h, r, x);
            });
            h.the("footer", &[("class", "cn-ct-chan")], |h| {
                if let Some((_, bai, nut)) =
                    VIEC_VAN_KHAN.iter().find(|(v, _, _)| *v == s(r, "action"))
                {
                    let href = lien_ket_van_khan(bc, bai, ngay);
                    h.the_chu("a", &[("class", "nut-phu"), ("href", &href)], nut);
                }
                let href = bc.lien_ket(&format!(
                    "nhac-ngay?ngay={ngay}&viec={}",
                    ma_hoa_query(s(r, "action_vi"))
                ));
                h.the_chu(
                    "a",
                    &[("class", "nut-phu can-js"), ("href", &href)],
                    "Nhắc ngày này",
                );
                h.the_chu(
                    "button",
                    &[
                        ("type", "button"),
                        ("class", "nut-phu can-js"),
                        ("data-dong", "1"),
                    ],
                    "Đóng",
                );
            });
        },
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "dựng một danh sách chi tiết liền một khối"
)]
fn chi_tiet_dl(h: &mut Html, r: &Value, x: &Value) {
    let yi = mang(x, "yi");
    if !yi.is_empty() {
        dt_term(h, "Nghi", "Hợp việc này vì có");
        h.the("dd", &[], |h| chip_ten(h, yi));
    }
    let ji = mang(x, "ji");
    if !ji.is_empty() {
        dt_term(h, "Kỵ", "Kỵ việc này vì có");
        h.the("dd", &[], |h| chip_ten(h, ji));
    }
    let hop = mang(x, "supports");
    if !hop.is_empty() {
        dt(h, "Hợp tuổi");
        h.the_chu("dd", &[], &quan_he(hop));
    }
    let xung = mang(x, "conflicts");
    if !xung.is_empty() {
        dt(h, "Xung tuổi");
        h.the_chu("dd", &[("class", "canh-bao")], &quan_he(xung));
    }
    let tranh = mang(x, "conflicts_other");
    if !tranh.is_empty() {
        dt(h, "Nên tránh mặt");
        h.the_chu("dd", &[], &quan_he(tranh));
    }
    dt(h, "Giờ dùng được");
    h.the("dd", &[], |h| {
        for g in mang(x, "hours").iter().take(6) {
            h.the(
                "span",
                &[("class", "chip"), ("title", s(g, "relation_vi"))],
                |h| {
                    h.chu(s(g, "branch_vi"));
                    h.the_chu("small", &[], &khung_gio(s(g, "window")));
                },
            );
        }
    });
    // Giờ hoàng đạo theo chi ngày; giờ bị loại (phá, hình với ngày) và giờ trùng giờ hợp của sách được đánh dấu.
    let chi: String = s(x, "day_ganzhi")
        .chars()
        .nth(1)
        .map_or_default(String::from);
    let gio_hd = r
        .get("hoang_dao")
        .and_then(|m| m.get(&chi))
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    if !gio_hd.is_empty() {
        let loai: Vec<&str> = mang(x, "hd_off").iter().filter_map(Value::as_str).collect();
        let hop_sach: Vec<&str> = mang(x, "hours")
            .iter()
            .filter(|g| !s(g, "relation").is_empty() && s(g, "relation") != "NEUTRAL")
            .map(|g| s(g, "branch"))
            .collect();
        dt_term(h, "Giờ hoàng đạo", "Giờ hoàng đạo");
        h.the("dd", &[], |h| {
            for g in gio_hd {
                let b = s(g, "branch");
                let off = loai.contains(&b);
                let both = hop_sach.contains(&b) && !off;
                let lop = format!(
                    "chip hd{}{}",
                    if off { " off" } else { "" },
                    if both { " both" } else { "" }
                );
                let goi_y = if off {
                    format!("{}: giờ này phá hoặc hình với ngày", s(g, "than_vi"))
                } else {
                    s(g, "than_vi").to_owned()
                };
                h.the("span", &[("class", &lop), ("title", &goi_y)], |h| {
                    h.chu(s(g, "branch_vi"));
                    h.the_chu("small", &[], &khung_gio(s(g, "window")));
                });
            }
        });
    }
    let tuc_ngay = mang(x, "tuc_ngay");
    if !tuc_ngay.is_empty() {
        dt_term(h, "Ngày kỵ dân gian", "Ngày kỵ dân gian");
        h.the("dd", &[], |h| {
            for t in tuc_ngay {
                co_tuc(h, t, "chip warn");
            }
        });
    }
    let can_xem = mang(x, "reasons_vi");
    if !can_xem.is_empty() {
        dt(h, "Cần xem lại vì");
        let chu: Vec<&str> = can_xem.iter().filter_map(Value::as_str).collect();
        h.the_chu("dd", &[], &chu.join("; "));
    }
    if let Some(l) = x.get("lunar").filter(|l| l.is_object()) {
        let thang_am = so(l, "month");
        let dong: Vec<String> = mang(r, "thang_cuoi")
            .iter()
            .filter_map(|t| {
                let m = mang(t, "months").get(usize::try_from(thang_am - 1).ok()?)?;
                Some(format!(
                    "Tính theo tuổi {}: tháng {}",
                    s(t, "person"),
                    s(m, "vi").to_lowercase()
                ))
            })
            .collect();
        if !dong.is_empty() {
            dt_term(h, "Tháng đại lợi", "Tháng cưới theo tục");
            h.the_chu("dd", &[], &dong.join(" · "));
        }
        let nam_am = so(l, "year");
        let tuc: Vec<&Value> = mang(r, "tuc_viet")
            .iter()
            .filter(|t| so(t, "lunar_year") == nam_am && !mang(t, "flags").is_empty())
            .collect();
        if !tuc.is_empty() {
            dt(h, "Tục lệ Việt");
            h.the("dd", &[], |h| {
                for t in tuc {
                    let ds: Vec<&str> = mang(t, "flags").iter().map(|f| s(f, "vi")).collect();
                    h.the_chu(
                        "span",
                        &[("class", "chip warn")],
                        &format!("{}: {}", s(t, "person"), ds.join(", ")),
                    );
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BieuMau, KetQua, cac_thang, ket_qua, tom_tat, trang};
    use crate::khung::BoiCanh;
    use serde_json::json;

    const BANG: [(&str, &str); 0] = [];

    fn mau() -> (serde_json::Value, serde_json::Value) {
        (
            json!({"actions": {"嫁娶": "Cưới gả", "祭祀": "Cúng tế <b>"}}),
            json!({"roles": {"嫁娶": [
                {"key": "co_dau", "vi": "Cô dâu", "first": true, "main": true, "hint_vi": "g"},
                {"key": "chu_re", "vi": "Chú rể", "first": true, "main": true, "hint_vi": ""},
                {"key": "khac", "vi": "Người thân", "first": false, "main": false, "hint_vi": ""}
            ]}, "default": [{"key": "chinh", "vi": "Người làm việc", "first": true}], "max_people": 6}),
        )
    }

    #[test]
    fn bieu_mau_day_du() {
        let (viec, vai) = mau();
        let bc = BoiCanh::new("/khk/", &BANG);
        let html = trang(
            &bc,
            &BieuMau {
                viec: &viec,
                vai: &vai,
                nam: 2026,
            },
            None,
        );
        assert!(html.contains("action=\"/khk/phan/chon-ngay\""));
        assert!(html.contains("method=\"post\""));
        assert_eq!(html.matches("name=\"act\"").count(), 9);
        assert!(
            html.contains("Cúng tế &lt;b&gt;"),
            "tên việc phải được thoát"
        );
        assert!(!html.contains("Cúng tế <b>"));
        assert_eq!(
            html.matches("name=\"pbirth\"").count(),
            3,
            "hai người đầu và dòng mẫu"
        );
        assert!(html.contains("Năm 2028"));
        assert!(html.contains("data-vai=\""));
        assert!(!html.contains(" style="));
    }

    fn ngay(d: &str, diem: i64, lv: &str) -> serde_json::Value {
        json!({"date": d, "weekday": 5, "lunar": {"day": 5, "month": 2, "year": 2027, "is_leap": false},
            "day_ganzhi": "庚寅", "day_ganzhi_vi": "Canh Dần", "score": diem, "level": lv, "level_vi": "Hợp",
            "yi": [{"han": "不將", "vi": "Bất Tướng"}], "ji": [], "hours": [], "supports": [], "conflicts": [],
            "conflicts_other": [], "hd_off": [], "tuc_ngay": [{"code": "NGUYET_KY", "vi": "Nguyệt Kỵ"}],
            "reasons_vi": []})
    }

    #[test]
    fn ket_qua_thoat_ten_nguoi() {
        let r = json!({"action": "嫁娶", "action_vi": "Cưới gả", "range": ["2027-03-01", "2027-03-31"],
            "people": [{"name": "<img src=x onerror=alert(1)>", "role_vi": "Chú rể", "year_ganzhi_vi": "Ất Hợi"}],
            "scale": [{"key": "hop", "vi": "Hợp", "min": 7, "max": 8, "rule_vi": "ok"}], "counts": {"hop": 1},
            "days": [ngay("2027-03-12", 7, "hop")], "tuc_viet": [], "thang_cuoi": [], "warnings": ["TUC_VIET_SEPARATE: kim lâu"],
            "hoang_dao": {}, "site": null, "needs_site": false});
        let bc = BoiCanh::new("", &BANG);
        let html = ket_qua(
            &bc,
            &KetQua {
                r: &r,
                hom_nay: "2027-03-12",
            },
        );
        assert!(
            !html.contains("<img"),
            "tên người dùng nhập phải được thoát"
        );
        assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
        assert!(html.contains("id=\"n-2027-03-12\""));
        assert!(html.contains("href=\"#n-2027-03-12\""));
        assert!(html.contains("is-today"));
        assert!(html.contains("Ghi chú nguồn (1)"));
        assert!(html.contains("title=\"TUC_VIET_SEPARATE\""));
        assert!(!html.contains(" style="));
        assert!(tom_tat(&r, 2027).starts_with("Cưới gả · 2027 · Chú rể "));
    }

    #[test]
    fn khoang_thang() {
        assert_eq!(
            cac_thang("2027-11-01", "2028-02-29"),
            vec![(2027, 11), (2027, 12), (2028, 1), (2028, 2)]
        );
        assert_eq!(cac_thang("2027-03-01", "2027-03-31"), vec![(2027, 3)]);
    }
}
