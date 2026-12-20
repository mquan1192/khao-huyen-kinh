//! Đoạn HTML cho `POST /phan/<ten>`: biểu mẫu gửi bằng `fetch` nhận đoạn này và chèn vào trang;
//! không có JavaScript thì máy chủ trả cả trang có đoạn này ở chỗ kết quả.

use crate::html::Html;

/// Loại lỗi của một đoạn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaiLoi {
    /// Lỗi thường: chỉ hiện thông báo.
    Thuong,
    /// Thiếu hoặc sai mã truy cập (`KHK_TOKEN`): thêm ô nhập mã.
    CanMa,
}

/// Đoạn báo lỗi (thoát chữ).
pub fn loi(thong_bao: &str, loai: LoaiLoi) -> String {
    let can_ma = loai == LoaiLoi::CanMa;
    let mut h = Html::new();
    h.the("div", &[("class", "loi"), ("role", "alert")], |h| {
        h.the_chu("p", &[], thong_bao);
        if can_ma {
            h.the("form", &[("class", "ma-form"), ("data-ma", "1")], |h| {
                h.the("label", &[], |h| {
                    h.chu("Mã truy cập ");
                    h.the_rong(
                        "input",
                        &[
                            ("name", "ma"),
                            ("type", "password"),
                            ("inputmode", "numeric"),
                            ("autocomplete", "current-password"),
                            ("required", "required"),
                        ],
                    );
                });
                h.the_chu("button", &[("type", "submit")], "Mở");
            });
        }
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::{LoaiLoi, loi};

    #[test]
    fn loi_thoat_chu() {
        let s = loi("<b>x</b>", LoaiLoi::Thuong);
        assert_eq!(
            s,
            "<div class=\"loi\" role=\"alert\"><p>&lt;b&gt;x&lt;/b&gt;</p></div>"
        );
        assert!(loi("x", LoaiLoi::CanMa).contains("name=\"ma\""));
    }
}
