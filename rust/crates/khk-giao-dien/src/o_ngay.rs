//! Ô ngày dùng chung: một khung chứa ba ô Ngày / Tháng / Năm (hoặc hai ô cho ngày giỗ). `web/giao-dien/ngay.js`
//! thêm nút mở lịch, tự sang ô kế và lời báo tiếng Việt; không có JavaScript thì các ô vẫn gõ và gửi được.

use crate::html::{Html, ThuocTinh};

/// Một khung ngày.
pub(crate) struct ONgay<'a> {
    /// Tên các ô khi gửi: ngày, tháng, năm (`None`: không hỏi năm).
    pub(crate) ten: (&'a str, &'a str, Option<&'a str>),
    /// Tên cả nhóm cho trình đọc màn hình.
    pub(crate) nhan: &'a str,
    /// Nút chọn lịch cùng biểu mẫu: (tên, giá trị nghĩa là âm lịch); `("", "1")` là luôn âm lịch.
    pub(crate) lich: (&'a str, &'a str),
    pub(crate) bat_buoc: bool,
}

/// Dựng khung ngày.
pub(crate) fn o_ngay(h: &mut Html, o: &ONgay<'_>) {
    let mut tt: Vec<ThuocTinh<'_>> = vec![
        ("class", "dp"),
        ("data-dp", ""),
        ("role", "group"),
        ("aria-label", o.nhan),
        ("data-am", o.lich.1),
    ];
    if !o.lich.0.is_empty() {
        tt.push(("data-lich", o.lich.0));
    }
    h.the("span", &tt, |h| {
        h.the("span", &[("class", "dp-h")], |h| {
            let cac = [
                (Some(o.ten.0), "Ngày", "2"),
                (Some(o.ten.1), "Tháng", "2"),
                (o.ten.2, "Năm", "4"),
            ];
            for (i, (ten, nhan, dai)) in cac.into_iter().enumerate() {
                let Some(ten) = ten else { continue };
                if i > 0 {
                    h.the_chu("i", &[("aria-hidden", "true")], "/");
                }
                let mut tt: Vec<ThuocTinh<'_>> = vec![
                    ("class", "dp-o"),
                    ("name", ten),
                    ("type", "text"),
                    ("inputmode", "numeric"),
                    ("autocomplete", "off"),
                    ("maxlength", dai),
                    ("pattern", "[0-9]*"),
                    ("placeholder", nhan),
                    ("aria-label", nhan),
                ];
                if o.bat_buoc {
                    tt.push(("required", "required"));
                }
                h.the_rong("input", &tt);
            }
        });
    });
}
