//! Bộ dựng HTML nhỏ: mọi chữ và mọi giá trị thuộc tính được thoát (`& < > " '`) khi ghi; chèn HTML
//! thô phải gọi [`Html::chen_html_khong_thoat`] (tên dài có chủ ý, để dễ soát).
//!
//! Tên thẻ và tên thuộc tính là `&'static str` do mã viết sẵn, không bao giờ lấy từ dữ liệu. Không có
//! cách ghi `style="..."` hay `on...=` (CSP của trang chặn cả hai): [`Html::the`] từ chối các tên đó
//! ở bản debug, và test của crate quét mọi trang đã dựng.

use std::fmt::Write as _;

/// Một thuộc tính: (tên, giá trị). Giá trị được thoát khi ghi.
pub type ThuocTinh<'a> = (&'static str, &'a str);

/// Thẻ rỗng của HTML (không có thẻ đóng).
const THE_RONG: [&str; 8] = ["area", "br", "col", "hr", "img", "input", "link", "meta"];

/// Thoát chữ để đặt trong nội dung hoặc trong giá trị thuộc tính có nháy kép.
pub fn thoat(s: &str) -> String {
    let mut ra = String::with_capacity(s.len());
    thoat_vao(&mut ra, s);
    ra
}

fn thoat_vao(ra: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '&' => ra.push_str("&amp;"),
            '<' => ra.push_str("&lt;"),
            '>' => ra.push_str("&gt;"),
            '"' => ra.push_str("&quot;"),
            '\'' => ra.push_str("&#39;"),
            _ => ra.push(c),
        }
    }
}

/// Tên thẻ hoặc thuộc tính viết sẵn: chữ ASCII (SVG có `viewBox`), số, `-`, `:`.
fn ten_hop_le(ten: &str) -> bool {
    !ten.is_empty()
        && ten
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b':')
}

/// Bộ đệm HTML đang dựng.
#[derive(Debug, Default, Clone)]
pub struct Html {
    buf: String,
}

impl Html {
    /// Bộ đệm rỗng.
    pub fn new() -> Self {
        Self::default()
    }

    /// Lấy chuỗi HTML đã dựng.
    pub fn xong(self) -> String {
        self.buf
    }

    /// Độ dài hiện tại (byte).
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    /// Chưa ghi gì.
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Ghi chữ (đã thoát).
    pub fn chu(&mut self, s: &str) -> &mut Self {
        thoat_vao(&mut self.buf, s);
        self
    }

    /// Ghi một số nguyên.
    pub fn so(&mut self, n: i64) -> &mut Self {
        let _ = write!(self.buf, "{n}");
        self
    }

    /// Chèn HTML không thoát. Chỉ dùng cho HTML do chính crate này dựng (ví dụ kết quả của một
    /// [`Html`] khác) hoặc hằng viết sẵn trong mã; không bao giờ cho chữ người dùng nhập.
    pub fn chen_html_khong_thoat(&mut self, html: &str) -> &mut Self {
        self.buf.push_str(html);
        self
    }

    fn mo(&mut self, the: &'static str, thuoc_tinh: &[ThuocTinh<'_>]) {
        debug_assert!(ten_hop_le(the), "tên thẻ lạ: {the}");
        debug_assert!(
            the != "script" && the != "style",
            "không dựng <{the}> nội tuyến"
        );
        self.buf.push('<');
        self.buf.push_str(the);
        for (ten, gia_tri) in thuoc_tinh {
            debug_assert!(ten_hop_le(ten), "tên thuộc tính lạ: {ten}");
            debug_assert!(
                *ten != "style" && !ten.starts_with("on"),
                "CSP chặn thuộc tính {ten}"
            );
            self.buf.push(' ');
            self.buf.push_str(ten);
            self.buf.push_str("=\"");
            thoat_vao(&mut self.buf, gia_tri);
            self.buf.push('"');
        }
        self.buf.push('>');
    }

    /// Ghi một thẻ có nội dung: `<the ...>` + `noi_dung` + `</the>`.
    pub fn the(
        &mut self,
        the: &'static str,
        thuoc_tinh: &[ThuocTinh<'_>],
        noi_dung: impl FnOnce(&mut Self),
    ) -> &mut Self {
        debug_assert!(
            !THE_RONG.contains(&the),
            "<{the}> là thẻ rỗng, dùng the_rong"
        );
        self.mo(the, thuoc_tinh);
        noi_dung(self);
        self.buf.push_str("</");
        self.buf.push_str(the);
        self.buf.push('>');
        self
    }

    /// Ghi một thẻ chỉ chứa chữ (đã thoát).
    pub fn the_chu(
        &mut self,
        the: &'static str,
        thuoc_tinh: &[ThuocTinh<'_>],
        chu: &str,
    ) -> &mut Self {
        self.the(the, thuoc_tinh, |h| {
            h.chu(chu);
        })
    }

    /// Ghi một thẻ rỗng (`<meta>`, `<link>`, `<input>`...).
    pub fn the_rong(&mut self, the: &'static str, thuoc_tinh: &[ThuocTinh<'_>]) -> &mut Self {
        debug_assert!(THE_RONG.contains(&the), "<{the}> không phải thẻ rỗng");
        self.mo(the, thuoc_tinh);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{Html, thoat};

    #[test]
    fn thoat_du_nam_ky_tu() {
        assert_eq!(
            thoat(r#"<a href="x">&'"#),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
        assert_eq!(thoat("Bính Ngọ 丙午"), "Bính Ngọ 丙午");
    }

    #[test]
    fn chu_va_thuoc_tinh_deu_thoat() {
        let mut h = Html::new();
        h.the("p", &[("title", "\"><script>alert(1)</script>")], |h| {
            h.chu("<img src=x onerror=alert(1)>");
        });
        let s = h.xong();
        assert_eq!(
            s,
            "<p title=\"&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;\">&lt;img src=x onerror=alert(1)&gt;</p>"
        );
        assert!(!s.contains("<script"));
    }

    #[test]
    fn the_rong_va_long_nhau() {
        let mut h = Html::new();
        h.the("div", &[("class", "a")], |h| {
            h.the_rong("input", &[("name", "x"), ("value", "1&2")]);
            h.the_chu("b", &[], "đậm");
            h.so(-12);
        });
        assert_eq!(
            h.xong(),
            "<div class=\"a\"><input name=\"x\" value=\"1&amp;2\"><b>đậm</b>-12</div>"
        );
    }

    #[test]
    fn chen_tho_chi_khi_goi_ten() {
        let mut h = Html::new();
        h.chen_html_khong_thoat("<i>x</i>");
        assert_eq!(h.xong(), "<i>x</i>");
    }
}
