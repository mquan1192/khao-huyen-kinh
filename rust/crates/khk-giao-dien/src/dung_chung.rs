//! Hàm nhỏ dùng chung cho các màn Chọn ngày, Lịch, Văn khấn: đọc trường JSON, ngày trong tháng,
//! rút gọn giờ, bỏ mã nguồn trong câu, tách mã máy khỏi ghi chú của engine.

use serde_json::Value;

use crate::html::Html;
use crate::khung::BoiCanh;
use crate::ngay::NgayDuong;

/// Chuỗi của trường `k` (rỗng nếu không có hoặc không phải chuỗi).
pub(crate) fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

/// Tên khóa, mã máy lẫn trong câu của engine (câu dùng chung với CLI và skill) và chữ thay vào khi hiện trên trang.
const MA_MAY: [(&str, &str); 9] = [
    (" (next_day)", ""),
    (" (same_day)", ""),
    (" (cung_sach)", ""),
    (" từ Đông chí (ci)", " từ Đông chí"),
    (" (near_boundary)", ""),
    (" (ghi ở mục frame)", ""),
    (" (QING_SHIXIAN)", ""),
    ("của lịch VN_AMLICH_UTC7_V1", "của lịch Việt Nam"),
    (" (thuoc_tho_cm)", ""),
];

/// Bỏ tên khóa và mã máy trong một câu của engine.
pub fn bo_ma_may(cau: &str) -> String {
    MA_MAY
        .iter()
        .fold(cau.to_owned(), |c, (ma, thay)| c.replace(ma, thay))
        .replace("1968..2100", "1968 đến 2100")
}

/// Số nguyên của trường `k` (0 nếu không có).
pub(crate) fn so(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or_default()
}

/// Giá trị đúng/sai của trường `k` (sai nếu không có).
pub(crate) fn dung(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

/// Mảng của trường `k` (rỗng nếu không có).
pub(crate) fn mang<'v>(v: &'v Value, k: &str) -> &'v [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

/// `"01:00-02:59"` → `"1–3h"`; giờ Tý `"23–1h"`.
pub(crate) fn khung_gio(w: &str) -> String {
    let dau: u32 = w.get(..2).and_then(|x| x.parse().ok()).unwrap_or(0);
    format!("{dau}–{}h", (dau + 2) % 24)
}

/// Số ngày của tháng `thang` năm `nam`.
pub(crate) fn so_ngay_thang(nam: i64, thang: i64) -> i64 {
    match thang {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// Số ô trống đầu tháng khi tuần bắt đầu từ Thứ Hai (Thứ Hai = 0).
pub(crate) fn o_trong_dau(nam: i64, thang: i64) -> i64 {
    // 1970-01-01 là Thứ Năm (3 khi Thứ Hai = 0).
    (NgayDuong {
        nam,
        thang,
        ngay: 1,
    }
    .so_ngay()
        + 3)
    .rem_euclid(7)
}

/// `"2027-03-05"` → `(2027, 3, 5)`.
pub(crate) fn tach_iso(iso: &str) -> (i64, i64, i64) {
    NgayDuong::doc(iso).map_or((0, 0, 0), |n| (n.nam, n.thang, n.ngay))
}

/// `"2027-03-05"` → `"5/3"`.
pub(crate) fn ngay_thang(iso: &str) -> String {
    let (_, t, n) = tach_iso(iso);
    format!("{n}/{t}")
}

/// Tên thứ theo số của API (1 = Thứ Hai … 7 = Chủ nhật).
pub(crate) fn thu_so(w: i64) -> &'static str {
    match w {
        1 => "Thứ Hai",
        2 => "Thứ Ba",
        3 => "Thứ Tư",
        4 => "Thứ Năm",
        5 => "Thứ Sáu",
        6 => "Thứ Bảy",
        _ => "Chủ nhật",
    }
}

/// Tiêu đề cột thứ của lịch tuần bắt đầu từ Thứ Hai.
pub(crate) const TIEU_DE_THU: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

/// Bỏ mã nguồn kiểu `(vne_tao)`, `(vnn_r7, plo_m1)` khỏi câu: người đọc đã có danh sách nguồn riêng.
pub(crate) fn bo_ma_nguon(t: &str) -> String {
    let mut ra = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(i) = rest.find('(') {
        let (truoc, sau) = rest.split_at(i);
        match sau.find(')') {
            Some(j) if la_ma_nguon(&sau[1..j]) => {
                ra.push_str(truoc.trim_end_matches(' '));
                rest = &sau[j + 1..];
            }
            _ => {
                ra.push_str(truoc);
                ra.push('(');
                rest = &sau[1..];
            }
        }
    }
    ra.push_str(rest);
    ra
}

/// `vne_tao` hoặc `vnn_r7, plo_m1`.
fn la_ma_nguon(trong: &str) -> bool {
    !trong.is_empty()
        && trong.split(',').all(|ma| {
            let ma = ma.trim();
            ma.split_once('_').is_some_and(|(a, b)| {
                !a.is_empty()
                    && !b.is_empty()
                    && a.bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                    && b.bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
            })
        })
}

/// Ghi chú của engine dạng `[Môn] MA_MAY: câu giải thích` → (câu hiển thị, mã máy). Câu được viết
/// hoa chữ đầu, giữ tên môn nếu có; không đúng dạng thì giữ nguyên, không mã.
pub(crate) fn tach_ghi_chu(x: &str) -> (String, String) {
    let x = bo_ma_may(x);
    let x = x.as_str();
    let (mon, rest) = match x.strip_prefix('[').and_then(|r| r.split_once("] ")) {
        Some((m, r)) => (Some(m), r),
        None => (None, x),
    };
    let Some((ma, than)) = rest.split_once(": ") else {
        return (x.to_owned(), String::new());
    };
    let hop_le = ma.len() >= 2
        && ma.starts_with(|c: char| c.is_ascii_uppercase())
        && ma
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !hop_le {
        return (x.to_owned(), String::new());
    }
    let mut cs = than.chars();
    let hoa: String = cs.next().into_iter().flat_map(char::to_uppercase).collect();
    let thang = format!("{hoa}{}", cs.as_str());
    let hien = mon.map_or_else(|| thang.clone(), |m| format!("{m}: {thang}"));
    (hien, ma.to_owned())
}

/// Khối "Ghi chú nguồn (n)" gấp lại; trống thì không ghi gì.
pub(crate) fn ghi_chu_nguon(h: &mut Html, ghi_chu: &[Value]) {
    if ghi_chu.is_empty() {
        return;
    }
    h.the("details", &[("class", "wg ghi-chu")], |h| {
        h.the_chu(
            "summary",
            &[],
            &format!("Ghi chú nguồn ({})", ghi_chu.len()),
        );
        h.the("ul", &[], |h| {
            for g in ghi_chu {
                let (chu, ma) = match g.as_str() {
                    Some(x) => tach_ghi_chu(x),
                    None => (g.to_string(), String::new()),
                };
                let tt: &[(&'static str, &str)] = if ma.is_empty() {
                    &[]
                } else {
                    &[("title", ma.as_str())]
                };
                h.the_chu("li", tt, &chu);
            }
        });
    });
}

/// Liên kết tới trang Văn khấn có mã lễ và ngày dương lịch.
pub(crate) fn lien_ket_van_khan(bc: &BoiCanh<'_>, bai: &str, ngay: &str) -> String {
    bc.lien_ket(&format!("van-khan?bai={bai}&ngay={ngay}"))
}

/// Mã hóa phần trăm một giá trị của query string.
pub(crate) fn ma_hoa_query(s: &str) -> String {
    use std::fmt::Write as _;
    let mut ra = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            ra.push(char::from(b));
        } else {
            let _ = write!(ra, "%{b:02X}");
        }
    }
    ra
}

/// Chữ giản thể có trong các câu sách trích ở phần hướng dẫn (chữ chỉ viết vậy ở lối giản thể).
const CHU_GIAN: &str = "为财门开运岁参详断细宫时说选择无犹观体迁纲脱静缠罗则";

/// Câu Hán chép từ bản chữ giản thể.
fn chu_gian(han: &str) -> bool {
    han.chars().any(|c| CHU_GIAN.contains(c))
}

/// Mã ngôn ngữ của câu Hán, để trình duyệt chọn đúng phông.
pub(crate) fn ma_han(han: &str) -> &'static str {
    if chu_gian(han) { "zh-Hans" } else { "zh-Hant" }
}

/// Dòng ghi rõ câu Hán chép nguyên từ bản chữ giản thể (trang không tự đổi chữ của sách).
pub(crate) fn ghi_chu_gian(h: &mut Html, han: &str) {
    if chu_gian(han) {
        h.the_chu("small", &[], "Chép theo bản chữ giản thể");
    }
}

#[cfg(test)]
mod tests {
    use super::{bo_ma_may, bo_ma_nguon, khung_gio, o_trong_dau, so_ngay_thang, tach_ghi_chu};

    #[test]
    fn bo_ma_chi_bo_ma_nguon() {
        assert_eq!(bo_ma_nguon("Hương (vne_tao) và nến"), "Hương và nến");
        assert_eq!(bo_ma_nguon("Gà (vnn_r7, plo_m1)."), "Gà.");
        assert_eq!(
            bo_ma_nguon("Nam mô A Di Đà Phật! (ba lần)"),
            "Nam mô A Di Đà Phật! (ba lần)"
        );
        assert_eq!(bo_ma_nguon("a ( b"), "a ( b");
    }

    #[test]
    fn ma_may_khong_hien_tren_trang() {
        assert_eq!(
            bo_ma_may("Năm 1950 nằm ngoài phạm vi 1968..2100 của lịch VN_AMLICH_UTC7_V1"),
            "Năm 1950 nằm ngoài phạm vi 1968 đến 2100 của lịch Việt Nam"
        );
        assert_eq!(bo_ma_may("tính hôm sau (next_day)."), "tính hôm sau.");
        assert_eq!(bo_ma_may("Câu thường (ba lần)"), "Câu thường (ba lần)");
    }

    #[test]
    fn ghi_chu_engine() {
        assert_eq!(
            tach_ghi_chu("CALENDAR_SHIM: lịch dùng bảng"),
            ("Lịch dùng bảng".to_owned(), "CALENDAR_SHIM".to_owned())
        );
        assert_eq!(
            tach_ghi_chu("[Trạch Nhật] ABC_D: câu"),
            ("Trạch Nhật: Câu".to_owned(), "ABC_D".to_owned())
        );
        assert_eq!(
            tach_ghi_chu("Không có mã: chữ"),
            ("Không có mã: chữ".to_owned(), String::new())
        );
    }

    #[test]
    fn thang_va_gio() {
        assert_eq!(so_ngay_thang(2028, 2), 29);
        assert_eq!(so_ngay_thang(2027, 2), 28);
        assert_eq!(so_ngay_thang(2100, 2), 28);
        // 01/01/2027 là Thứ Sáu: bốn ô trống.
        assert_eq!(o_trong_dau(2027, 1), 4);
        assert_eq!(khung_gio("23:00-00:59"), "23–1h");
        assert_eq!(khung_gio("01:00-02:59"), "1–3h");
    }

    #[test]
    fn cau_gian_the_ghi_ro() {
        use super::ma_han;
        assert_eq!(ma_han("月为提纲"), "zh-Hans");
        assert_eq!(ma_han("月為提綱"), "zh-Hant");
    }
}
