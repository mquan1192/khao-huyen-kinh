//! Kết quả Tam Thức của "Công cụ khác": bàn Kỳ Môn chín cung (Nam ở trên, Bắc ở dưới; thiên bàn,
//! địa bàn, sao, cửa, thần, cách; nhãn Trực phù, Trực sử), thẻ "Cách đọc bàn Kỳ Môn" và "Đọc theo thứ
//! tự nào" của bản cũ kèm lời sách và nút chỉ từng ô; Thái Ất và Thất Chính hiện câu tóm tắt và dữ
//! liệu JSON như bản cũ.

use serde_json::Value;

use crate::bieu_mau::{canh_bao, json_tho, mang, n, s, tom_tat};
use crate::html::Html;
use crate::huong_dan::{
    Buoc, KY_MON_KQ, KY_MON_THU_TU, LOI_KY_MON, buoc_chi, han, loi_sach, the_huong_dan,
};
use crate::khung::thuat_ngu;
use crate::tu_dien::loi_thuong;

/// Thứ tự chín cung trên bàn: Nam ở trên, Bắc ở dưới (số cung theo Lạc Thư).
const THU_TU_CUNG: [i64; 9] = [4, 9, 2, 3, 5, 7, 8, 1, 6];

/// Thuật ngữ có trong từ điển thì gạch chấm, không thì in chữ thường.
fn tn(h: &mut Html, ten: &str, chu: &str) {
    if loi_thuong(ten).is_some() {
        thuat_ngu(h, ten, chu);
    } else {
        h.chu(chu);
    }
}

/// Ghi `text`, gạch chấm lần xuất hiện đầu của mỗi thuật ngữ trong `ten` (không phân biệt hoa thường).
fn gan_thuat_ngu(h: &mut Html, text: &str, ten: &[&str]) {
    let thuong = text.to_lowercase();
    if thuong.len() != text.len() {
        h.chu(text);
        return;
    }
    let mut cuoi = 0;
    let mut khop: Vec<(usize, &str)> = ten
        .iter()
        .filter_map(|t| thuong.find(t).map(|i| (i, *t)))
        .collect();
    khop.sort_by_key(|(i, t)| (*i, std::cmp::Reverse(t.len())));
    for (i, t) in khop {
        if i < cuoi || !text.is_char_boundary(i) || !text.is_char_boundary(i + t.len()) {
            continue;
        }
        h.chu(&text[cuoi..i]);
        tn(h, t, &text[i..i + t.len()]);
        cuoi = i + t.len();
    }
    h.chu(&text[cuoi..]);
}

/// Các chữ can (mỗi chữ chạm được) của một dòng "Thiên:" hoặc "Địa:".
fn dong_can(h: &mut Html, nhan: &str, cac: &[Value]) {
    h.the("span", &[], |h| {
        h.chu(nhan);
        for (i, c) in cac.iter().filter_map(Value::as_str).enumerate() {
            if i > 0 {
                h.chu(" ");
            }
            han(h, c);
        }
    });
}

fn cung(h: &mut Html, r: &Value, p: &Value, so: i64) {
    let phu = n(&r["zhifu"], "to_palace") == so;
    let su = n(&r["zhishi"], "to_palace") == so;
    let lop = format!(
        "qm-cung{}{}",
        if phu { " zhifu" } else { "" },
        if su { " zhishi" } else { "" }
    );
    let id = format!("qm-c{so}");
    let ten_cung = s(p, "palace_vi").to_owned();
    h.the(
        "div",
        &[
            ("class", &lop),
            ("id", &id),
            ("data-cung", &ten_cung),
            ("data-door", s(p, "door_vi")),
        ],
        |h| {
            h.the_chu(
                "span",
                &[("class", "qm-so"), ("aria-hidden", "true")],
                &so.to_string(),
            );
            h.the("div", &[("class", "qm-dau")], |h| {
                h.the_chu("b", &[], &ten_cung);
                if !s(p, "spirit_vi").is_empty() {
                    h.the("span", &[], |h| {
                        let ten = if s(p, "spirit_vi") == "Thái Âm" {
                            "Thái Âm (thần)"
                        } else {
                            s(p, "spirit_vi")
                        };
                        tn(h, ten, s(p, "spirit_vi"));
                    });
                }
            });
            if phu || su {
                h.the("div", &[("class", "qm-nhan")], |h| {
                    if phu {
                        h.the("span", &[], |h| tn(h, "Trực Phù", "Trực phù"));
                    }
                    if su {
                        h.the("span", &[], |h| tn(h, "Trực Sử", "Trực sử"));
                    }
                });
            }
            h.the("div", &[("class", "qm-td")], |h| {
                dong_can(h, "Thiên: ", mang(p, "heaven_stems"));
                dong_can(h, "Địa: ", mang(p, "earth_stems"));
            });
            h.the("div", &[("class", "qm-sao")], |h| {
                for (i, t) in mang(p, "stars_vi")
                    .iter()
                    .filter_map(Value::as_str)
                    .enumerate()
                {
                    if i > 0 {
                        h.chu(", ");
                    }
                    tn(h, t, t);
                }
            });
            if !s(p, "door_vi").is_empty() {
                h.the("div", &[("class", "qm-cua")], |h| {
                    tn(h, s(p, "door_vi"), s(p, "door_vi"));
                    h.chu(" môn");
                });
            }
            let cach: Vec<&str> = mang(p, "patterns")
                .iter()
                .map(|x| {
                    x.as_str()
                        .or_else(|| x.get("vi").and_then(Value::as_str))
                        .or_else(|| x.get("name").and_then(Value::as_str))
                        .or_else(|| x.get("key").and_then(Value::as_str))
                        .unwrap_or_default()
                })
                .filter(|x| !x.is_empty())
                .collect();
            if !cach.is_empty() {
                h.the_chu("small", &[("class", "qm-cach")], &cach.join(", "));
            }
        },
    );
}

fn cung_trong(h: &mut Html, r: &Value, so: i64) {
    let dia = mang(r, "earth_plate").iter().find(|p| n(p, "palace") == so);
    h.the(
        "div",
        &[("class", "qm-cung qm-trong"), ("id", &format!("qm-c{so}"))],
        |h| {
            h.the_chu(
                "span",
                &[("class", "qm-so"), ("aria-hidden", "true")],
                &so.to_string(),
            );
            h.the("div", &[("class", "qm-dau")], |h| {
                h.the_chu("b", &[], dia.map_or("", |p| s(p, "palace_vi")));
            });
            if let Some(p) = dia {
                h.the("div", &[("class", "qm-td")], |h| {
                    h.the("span", &[], |h| {
                        h.chu("Địa: ");
                        han(h, s(p, "stem"));
                    });
                });
            }
            if so == 5 {
                h.the_chu(
                    "small",
                    &[("class", "mu")],
                    "Trung cung ký Khôn 2 (theo quy ước QMystic)",
                );
            }
        },
    );
}

/// Bàn Kỳ Môn.
#[expect(clippy::too_many_lines, reason = "một bảng dựng tuần tự")]
#[expect(clippy::many_single_char_names, reason = "tên ngắn theo khóa JSON")]
fn ky_mon(h: &mut Html, r: &Value) {
    let t = &r["time"];
    h.the("p", &[("class", "wg kq-tt")], |h| {
        gan_thuat_ngu(
            h,
            s(r, "summary_vi"),
            &[
                "siêu thần",
                "tiếp khí",
                "chính thụ",
                "đặt nhuận",
                "sách bổ",
                "âm độn",
                "dương độn",
                "thượng nguyên",
                "trung nguyên",
                "hạ nguyên",
            ],
        );
        h.chu(". ");
        tn(h, "Trực Phù", "Trực phù");
        h.chu(&format!(" {}, ", s(&r["zhifu"], "vi")));
        tn(h, "Trực Sử", "trực sử");
        h.chu(&format!(" {} môn. Giờ ", s(&r["zhishi"], "vi")));
        han(h, s(t, "hour_ganzhi"));
        h.chu(", ngày ");
        han(h, s(t, "day_ganzhi"));
        h.chu(".");
    });
    h.the("div", &[("class", "wg qm-khung")], |h| {
        h.the(
            "div",
            &[
                ("class", "qm-luoi"),
                ("id", "qm-luoi"),
                ("role", "group"),
                ("aria-label", "Chín cung"),
            ],
            |h| {
                for so in THU_TU_CUNG {
                    match mang(r, "palaces").iter().find(|p| n(p, "palace") == so) {
                        Some(p) if !mang(p, "heaven_stems").is_empty() => cung(h, r, p, so),
                        _ => cung_trong(h, r, so),
                    }
                }
            },
        );
        h.the_chu(
            "p",
            &[("class", "mu qm-chu")],
            "Nam ở trên, Bắc ở dưới. Viền vàng: ô Trực phù; viền xanh: ô Trực sử.",
        );
    });
    // Hướng dẫn.
    the_huong_dan(h, KY_MON_KQ, true);
    h.the("details", &[("class", "wg hd")], |h| {
        h.the("summary", &[], |h| {
            h.the_chu("span", &[("class", "hd-q"), ("aria-hidden", "true")], "?");
            h.chu(KY_MON_THU_TU.0);
        });
        h.the("ol", &[], |h| {
            for b in KY_MON_THU_TU.1 {
                h.the_chu("li", &[], b);
            }
        });
        let tim = |ten: &str| {
            mang(r, "palaces")
                .iter()
                .find(|p| s(p, "door_vi") == ten)
                .map(|p| (n(p, "palace"), s(p, "palace_vi").to_owned()))
        };
        let (sinh, khai) = (tim("Sinh"), tim("Khai"));
        let id = |x: &Option<(i64, String)>| x.as_ref().map_or_default(|(so, _)| format!("qm-c{so}"));
        let ten = |x: &Option<(i64, String)>| x.as_ref().map_or_default(|(_, t)| t.clone());
        let phu_id = format!("qm-c{}", n(&r["zhifu"], "to_palace"));
        let su_id = format!("qm-c{}", n(&r["zhishi"], "to_palace"));
        let ten_cung = |so: i64| {
            mang(r, "palaces")
                .iter()
                .find(|p| n(p, "palace") == so)
                .map_or_default(|p| s(p, "palace_vi").to_owned())
        };
        let q = &LOI_KY_MON;
        let b = [
            Buoc::moi(
                &format!("{phu_id} {su_id}"),
                format!(
                    "Xem ô Trực phù ({}) và ô Trực sử ({}) trước. Trực phù luôn đi tới can giờ, nên ô Trực phù là mình.",
                    ten_cung(n(&r["zhifu"], "to_palace")),
                    ten_cung(n(&r["zhishi"], "to_palace"))
                ),
                Some(q[1]),
            ),
            Buoc::moi(
                &format!("{phu_id} {su_id}"),
                "Đọc tên cách trong hai ô ấy (dòng chữ nhỏ cuối ô). Hai ô không có tên cách thì sách vẫn dặn xem cách, sinh khắc, hình, mộ ở hai ô này trước.".to_owned(),
                Some(q[0]),
            ),
            Buoc::moi(
                &format!("{} {}", id(&sinh), id(&khai)),
                format!(
                    "Rồi tìm ô của việc đang hỏi. Hỏi tiền bạc xem ô có Sinh môn ({}), hỏi chức việc xem ô có Khai môn ({}).",
                    ten(&sinh),
                    ten(&khai)
                ),
                Some(q[2]),
            ),
            Buoc::moi(
                &id(&sinh),
                "Trong ô của việc, xem cửa trước. Lấy ô Sinh môn làm ví dụ.".to_owned(),
                Some(q[4]),
            ),
            Buoc::moi(
                &id(&sinh),
                "Rồi xem dòng Thiên có kỳ Ất, Bính hay Đinh không. Có cửa lại có kỳ là tốt nhất; có kỳ mà không có cửa thì sách dặn chọn giờ khác.".to_owned(),
                None,
            ),
            Buoc::moi(
                &id(&sinh),
                "Sau đó xem sao. Sao dữ như Thiên Bồng, Thiên Nhuế thì dù có kỳ có cửa sách vẫn dặn đừng dùng.".to_owned(),
                Some(q[5]),
            ),
            Buoc::moi(
                "qm-luoi",
                "Sau cùng rà các ô còn lại. Ô mình dùng đã tốt thì các ô khác cũng không được có vết xấu.".to_owned(),
                Some(q[6]),
            ),
        ];
        buoc_chi(h, "tb-ky-mon", "Chỉ từng ô theo thứ tự", "Đọc bàn Kỳ Môn theo thứ tự", &b);
        loi_sach(h, &LOI_KY_MON);
    });
}

/// Kết quả của `POST /api/tam-thuc`.
pub fn tam_thuc(r: &Value) -> String {
    let mut h = Html::new();
    let he = s(r, "system");
    h.the(
        "div",
        &[
            ("class", "kq kq-tam-thuc"),
            ("data-kq", "tam-thuc"),
            ("data-he", he),
        ],
        |h| {
            if he == "qimen" {
                ky_mon(h, r);
                canh_bao(h, r);
                json_tho(h, r, false);
            } else {
                let tt = s(r, "summary_vi");
                tom_tat(h, tt);
                canh_bao(h, r);
                json_tho(h, r, tt.is_empty());
            }
        },
    );
    h.xong()
}

#[cfg(test)]
mod tests {
    use super::{gan_thuat_ngu, tam_thuc};
    use crate::html::Html;
    use serde_json::json;

    #[test]
    fn gach_cham_lan_dau_va_thoat() {
        let mut h = Html::new();
        gan_thuat_ngu(
            &mut h,
            "Âm độn 8 cục (siêu thần) <b>",
            &["siêu thần", "âm độn"],
        );
        let s = h.xong();
        assert!(s.contains("data-t=\"siêu thần\""), "{s}");
        assert!(s.contains("data-t=\"âm độn\""));
        assert!(s.contains("&lt;b&gt;"));
    }

    #[test]
    fn ban_ky_mon_du_chin_cung() {
        let p = |so: i64| {
            json!({"palace": so, "palace_vi": format!("Cung {so}"), "door_vi": "Sinh", "spirit_vi": "Đằng Xà",
                "heaven_stems": ["戊"], "earth_stems": ["丙"], "stars_vi": ["Thiên Nhậm"],
                "patterns": [{"vi": "Thanh Long <phản>"}]})
        };
        let r = json!({"system": "qimen", "summary_vi": "Âm độn 8 cục", "zhifu": {"vi": "Thiên Trụ", "to_palace": 2},
            "zhishi": {"vi": "Kinh", "to_palace": 3}, "time": {"hour_ganzhi": "辛巳", "day_ganzhi": "庚子"},
            "palaces": [p(1), p(2), p(3), p(4), p(6), p(7), p(8), p(9)],
            "earth_plate": [{"palace": 5, "palace_vi": "Trung 5", "stem": "己"}], "warnings": []});
        let s = tam_thuc(&r);
        assert_eq!(s.matches("class=\"qm-cung").count(), 9);
        assert!(s.contains("Trung cung ký Khôn 2"));
        assert!(s.contains("Thanh Long &lt;phản&gt;"));
        assert!(s.contains("id=\"tb-ky-mon\""));
        assert!(!s.contains("<phản>"));
    }

    #[test]
    fn he_khac_hien_tom_tat_va_json() {
        let s = tam_thuc(&json!({"system": "taiyi", "summary_vi": "Năm 2026"}));
        assert!(s.contains("Năm 2026") && s.contains("Dữ liệu JSON"));
        assert!(!s.contains("open=\"open\""));
        let s = tam_thuc(&json!({"system": "qizheng"}));
        assert!(s.contains("open=\"open\""));
    }
}
