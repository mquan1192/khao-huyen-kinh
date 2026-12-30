//! Sổ của tôi (`/so-cua-toi`): lá số đã lưu theo tài khoản. HTML giống nhau với mọi người xem, không có dữ
//! liệu của ai; `so.js` lấy sổ từ `GET /api/so-cua-toi`. Trang này không nằm trong [`crate::Man`] nên
//! không có trong menu và `sitemap.xml`; máy chủ giữ `noindex`.

use crate::html::Html;
use crate::khung::{self, BoiCanh, TrangPhu, bieu_tuong};

/// Đường dẫn của trang, không có `/` đầu.
pub const DUONG_DAN: &str = "so-cua-toi";

const PHU: TrangPhu = TrangPhu {
    duong_dan: DUONG_DAN,
    ma: "so-cua-toi",
    css: "css/so.css",
    js: Some("so.js"),
};

fn nut(h: &mut Html, lop: &str, viec: &'static str, chu: &str) {
    h.the_chu(
        "button",
        &[("type", "button"), ("class", lop), (viec, "")],
        chu,
    );
}

/// Ô tên gợi nhớ và nút gửi.
fn o_ten(h: &mut Html, chu_nut: &str) {
    h.the("label", &[], |h| {
        h.the_chu("span", &[], "Tên gợi nhớ");
        h.the_rong(
            "input",
            &[
                ("type", "text"),
                ("name", "ten"),
                ("maxlength", "40"),
                ("required", ""),
                ("autocomplete", "off"),
                ("placeholder", "ví dụ Mẹ"),
            ],
        );
    });
    h.the_chu("button", &[("type", "submit"), ("class", "nut")], chu_nut);
}

/// Mẫu một dòng của danh sách; `so.js` chép và điền tên, ngày sinh.
fn mau_dong(h: &mut Html) {
    h.the("template", &[("id", "so-mau")], |h| {
        h.the("li", &[("class", "wg so-dong")], |h| {
            h.the("div", &[("class", "so-ai"), ("translate", "no")], |h| {
                h.the_chu("b", &[], "");
                h.the_chu("small", &[("class", "mu")], "");
            });
            h.the("div", &[("class", "so-nut")], |h| {
                h.the_chu("a", &[("class", "nut"), ("href", "#")], "Xem");
                nut(h, "nut phu", "data-doi", "Đổi tên");
                nut(h, "nut phu", "data-xoa", "Xóa");
            });
            h.the("form", &[("class", "so-ten"), ("hidden", "")], |h| {
                o_ten(h, "Lưu tên");
            });
        });
    });
}

/// Hỏi có đưa lá số đang nhớ trên máy này vào sổ không; không bao giờ tự đưa lên.
fn hoi_dua_len(h: &mut Html) {
    h.the(
        "section",
        &[("id", "so-may"), ("class", "wg"), ("hidden", "")],
        |h| {
            h.the_chu("h2", &[], "Máy này đang nhớ một lá số");
            h.the_chu("p", &[("class", "so-cu"), ("translate", "no")], "");
            h.the("form", &[("class", "so-ten")], |h| {
                o_ten(h, "Lưu vào sổ");
                nut(h, "nut phu", "data-thoi", "Không lưu");
            });
        },
    );
}

fn xoa_het(h: &mut Html) {
    h.the("div", &[("class", "so-nut")], |h| {
        h.the_chu(
            "a",
            &[
                ("class", "nut phu"),
                ("href", "/api/so-cua-toi?tai=1"),
                ("download", ""),
            ],
            "Tải về",
        );
        nut(h, "nut phu", "data-het", "Xóa hết");
    });
    h.the(
        "div",
        &[("id", "so-chac"), ("class", "so-chac"), ("hidden", "")],
        |h| {
            h.the_chu(
                "p",
                &[],
                "Xóa mọi lá số trong sổ? Xóa rồi không lấy lại được.",
            );
            h.the("div", &[("class", "so-nut")], |h| {
                nut(h, "nut", "data-chac", "Xóa hết, tôi chắc chắn");
                nut(h, "nut phu", "data-thoi", "Thôi");
            });
        },
    );
}

/// Trang Sổ của tôi.
pub fn trang(bc: &BoiCanh<'_>) -> String {
    khung::trang_phu(bc, "Sổ của tôi", &PHU, |h| {
        h.the(
            "section",
            &[("class", "scr so-trang"), ("aria-labelledby", "h-so")],
            |h| {
                h.the("header", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-so")], "Sổ của tôi");
                    h.the_chu(
                        "p",
                        &[("class", "mu")],
                        "Lá số đã lưu, mở lại được trên mọi máy sau khi đăng nhập.",
                    );
                });
                h.the("section", &[("class", "wg so-khach")], |h| {
                    bieu_tuong(h, "i-nguoi");
                    h.the_chu("p", &[], "Đăng nhập để lưu lá số và mở lại sổ của mình. Mọi mục khác vẫn xem được mà không cần đăng nhập.");
                    let href = format!("/auth/login?next={}", bc.lien_ket(DUONG_DAN));
                    h.the_chu(
                        "a",
                        &[("class", "nut"), ("href", &href), ("rel", "nofollow")],
                        "Đăng nhập",
                    );
                });
                h.the("div", &[("class", "so-toi")], |h| {
                    hoi_dua_len(h);
                    h.the("div", &[("id", "so-trong"), ("class", "wg so-trong"), ("hidden", "")], |h| {
                        h.the_chu("p", &[], "Sổ chưa có lá số nào. Xem một lá số rồi bấm “Lưu vào sổ”.");
                        let href = bc.lien_ket("la-so");
                        h.the_chu("a", &[("class", "nut"), ("href", &href)], "Xem lá số");
                    });
                    h.the("ul", &[("id", "so-ds"), ("aria-label", "Lá số đã lưu")], |_| {});
                    h.the("p", &[("id", "so-msg"), ("class", "mu"), ("role", "status")], |_| {});
                    h.the("section", &[("id", "so-quan"), ("class", "wg so-quan"), ("hidden", "")], xoa_het);
                });
                h.the("section", &[("class", "wg so-rieng")], |h| {
                    h.the_chu("h2", &[], "Sổ giữ những gì");
                    h.the("ul", &[], |h| {
                        for dong in [
                            "Mỗi lá số gồm tên gợi nhớ, giới tính, ngày giờ sinh và múi giờ. Sổ giữ nhiều nhất 30 lá số.",
                            "Lá số của người dưới 16 tuổi chỉ xem, không lưu vào sổ.",
                            "Người vận hành QMystic đọc được dữ liệu này. Trang không gửi dữ liệu này cho bên khác.",
                            "Máy chủ chép dự phòng mỗi ngày và giữ bảy bản gần nhất, nên dữ liệu đã xóa còn trong bản dự phòng thêm khoảng bảy ngày.",
                        ] {
                            h.the_chu("li", &[], dong);
                        }
                    });
                });
                mau_dong(h);
            },
        );
    })
}

#[cfg(test)]
mod tests {
    use crate::khung::{BoiCanh, DangNhap};

    #[test]
    fn trang_co_du_phan() {
        let bang = [("css/so.css", "so.0.css"), ("so.js", "so.1.js")];
        let html = super::trang(&BoiCanh::new("", &bang).voi_dang_nhap(DangNhap::MoiNguoi));
        for c in [
            "<title>Sổ của tôi · QMystic</title>",
            "/a/so.0.css",
            "/a/so.1.js",
            "data-man=\"so-cua-toi\"",
            "href=\"/auth/login?next=/so-cua-toi\"",
            "id=\"so-mau\"",
        ] {
            assert!(html.contains(c), "thiếu {c}");
        }
    }
}
