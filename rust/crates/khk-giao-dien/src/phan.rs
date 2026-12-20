//! Đoạn HTML cho `POST /phan/<ten>`: biểu mẫu gửi bằng `fetch` nhận đoạn này và chèn vào trang;
//! không có JavaScript thì máy chủ trả cả trang có đoạn này ở chỗ kết quả.

use crate::html::Html;

/// Đoạn báo lỗi (thoát chữ).
pub fn loi(thong_bao: &str) -> String {
    let mut h = Html::new();
    h.the("div", &[("class", "loi"), ("role", "alert")], |h| {
        h.the_chu("p", &[], thong_bao);
    });
    h.xong()
}

/// Đoạn báo thiếu hoặc sai mã truy cập (`KHK_TOKEN`), kèm ô nhập mã.
///
/// Ô mã nằm trong một biểu mẫu `POST` tới `action` (chính `/phan/<ten>` vừa gửi), nên mã đi trong thân
/// yêu cầu, không vào URL. `o_an` là các ô của biểu mẫu vừa gửi (đã bỏ `ma`): khi không có JavaScript,
/// chúng đi lại dưới dạng ô ẩn để người dùng gõ mã xong là có kết quả, không phải nhập lại. Có
/// JavaScript thì `core.js` giữ mã ở trình duyệt rồi gửi lại biểu mẫu cũ; khi đó `o_an` để trống.
pub fn can_ma(thong_bao: &str, action: &str, o_an: &[(String, String)]) -> String {
    let mut h = Html::new();
    h.the("div", &[("class", "loi"), ("role", "alert")], |h| {
        h.the_chu("p", &[], thong_bao);
        h.the(
            "form",
            &[
                ("class", "ma-form"),
                ("data-ma", "1"),
                ("method", "post"),
                ("action", action),
            ],
            |h| {
                for (ten, gia_tri) in o_an {
                    h.the_rong(
                        "input",
                        &[("type", "hidden"), ("name", ten), ("value", gia_tri)],
                    );
                }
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
            },
        );
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::{can_ma, loi};

    #[test]
    fn loi_thoat_chu() {
        let s = loi("<b>x</b>");
        assert_eq!(
            s,
            "<div class=\"loi\" role=\"alert\"><p>&lt;b&gt;x&lt;/b&gt;</p></div>"
        );
    }

    #[test]
    fn can_ma_gui_bang_post_kem_o_an() {
        let o_an = vec![
            ("d".to_owned(), "\"><script>".to_owned()),
            ("t".to_owned(), "23:59".to_owned()),
        ];
        let s = can_ma("cần mã", "/khk/phan/la-so", &o_an);
        assert!(s.contains(
            "<form class=\"ma-form\" data-ma=\"1\" method=\"post\" action=\"/khk/phan/la-so\">"
        ));
        assert!(
            s.contains("<input type=\"hidden\" name=\"d\" value=\"&quot;&gt;&lt;script&gt;\">")
        );
        assert!(s.contains("<input type=\"hidden\" name=\"t\" value=\"23:59\">"));
        assert!(s.contains("name=\"ma\" type=\"password\""));
        assert!(!s.contains("<script>"));
    }
}
