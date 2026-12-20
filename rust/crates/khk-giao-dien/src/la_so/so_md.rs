//! Markdown tối giản cho Sổ vận mệnh (như `renderMd` của `web/static/app-render.js`): tiêu đề, danh
//! sách, bảng, chữ đậm, mã, trích dẫn. Mọi chữ được thoát; không chèn HTML thô. `gap`: mỗi mục lớn
//! (tiêu đề cấp 2) thành một khối gập được, đóng sẵn.

use crate::html::Html;

/// Chữ trong dòng: `**đậm**`, `` `mã` ``.
fn trong_dong(h: &mut Html, s: &str) {
    let mut con = s;
    while !con.is_empty() {
        let dam = con.find("**").and_then(|i| {
            con[i + 2..]
                .find("**")
                .filter(|&j| j > 0 && !con[i + 2..i + 2 + j].contains('*'))
                .map(|j| (i, i + 2 + j + 2))
        });
        let ma = con.find('`').and_then(|i| {
            con[i + 1..]
                .find('`')
                .filter(|&j| j > 0)
                .map(|j| (i, i + 1 + j + 1))
        });
        let tiep = match (dam, ma) {
            (Some(a), Some(b)) => Some(if a.0 <= b.0 { (a, true) } else { (b, false) }),
            (Some(a), None) => Some((a, true)),
            (None, Some(b)) => Some((b, false)),
            (None, None) => None,
        };
        let Some(((dau, cuoi), la_dam)) = tiep else {
            h.chu(con);
            break;
        };
        h.chu(&con[..dau]);
        if la_dam {
            h.the_chu("strong", &[], &con[dau + 2..cuoi - 2]);
        } else {
            h.the_chu("code", &[], &con[dau + 1..cuoi - 1]);
        }
        con = &con[cuoi..];
    }
}

#[derive(PartialEq, Eq)]
enum Khoi {
    Khong,
    DanhSach,
    Bang,
}

/// Mục lớn có gập lại hay không.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gap {
    /// Mỗi tiêu đề cấp 2 thành một khối `details`, đóng sẵn.
    Co,
    /// In thẳng.
    #[cfg_attr(not(test), expect(dead_code, reason = "chỉ test dùng"))]
    Khong,
}

/// Ghi Markdown `md` vào `h` (khung `div.md`).
#[expect(
    clippy::too_many_lines,
    reason = "một vòng đọc từng dòng như renderMd của bản cũ"
)]
pub(crate) fn md(h: &mut Html, md: &str, gap: Gap) {
    let lop = if gap == Gap::Co {
        "wg md md-fold"
    } else {
        "wg md"
    };
    // Dựng từng mục vào bộ đệm riêng để đóng thẻ đúng chỗ.
    let mut ngoai = Html::new();
    let mut muc: Option<(String, Html)> = None;
    let mut khoi = Khoi::Khong;
    let mut dang = Html::new();
    let mut bang_hang = 0usize;

    let dong_khoi = |dang: &mut Html, khoi: &mut Khoi, dich: &mut Html| {
        match khoi {
            Khoi::DanhSach => {
                dich.the("ul", &[], |h| {
                    h.chen_html_khong_thoat(&std::mem::take(dang).xong());
                });
            }
            Khoi::Bang => {
                dich.the("div", &[("class", "scroll")], |h| {
                    h.the("table", &[], |h| {
                        h.chen_html_khong_thoat(&std::mem::take(dang).xong());
                    });
                });
            }
            Khoi::Khong => {}
        }
        *khoi = Khoi::Khong;
    };

    let dong_muc = |muc: &mut Option<(String, Html)>, ngoai: &mut Html| {
        if let Some((tieu_de, than)) = muc.take() {
            ngoai.the("details", &[], |h| {
                h.the("summary", &[], |h| {
                    // Tiêu đề đã dựng (đã thoát) ở dưới.
                    h.chen_html_khong_thoat(&tieu_de);
                });
                h.the("div", &[("class", "md-sec")], |h| {
                    h.chen_html_khong_thoat(&than.xong());
                });
            });
        }
    };

    for dong in md.lines() {
        let dich: &mut Html = match &mut muc {
            Some((_, than)) => than,
            None => &mut ngoai,
        };
        let t = dong.trim_start();
        if gap == Gap::Co
            && let Some(ten) = dong
                .strip_prefix("## ")
                .or_else(|| dong.strip_prefix("##\t"))
        {
            dong_khoi(&mut dang, &mut khoi, dich);
            dong_muc(&mut muc, &mut ngoai);
            let mut td = Html::new();
            trong_dong(&mut td, ten.trim());
            muc = Some((td.xong(), Html::new()));
            continue;
        }
        let cap = dong.bytes().take_while(|b| *b == b'#').count();
        if (1..=4).contains(&cap) && dong[cap..].starts_with([' ', '\t']) {
            dong_khoi(&mut dang, &mut khoi, dich);
            let chu = dong[cap..].trim();
            let the = match cap {
                1 => "h2",
                2 => "h3",
                3 => "h4",
                _ => "h5",
            };
            dich.the(the, &[], |h| trong_dong(h, chu));
            continue;
        }
        if let Some(muc_ds) = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .or_else(|| t.strip_prefix("-\t"))
        {
            if khoi != Khoi::DanhSach {
                dong_khoi(&mut dang, &mut khoi, dich);
                khoi = Khoi::DanhSach;
            }
            dang.the("li", &[], |h| trong_dong(h, muc_ds.trim_start()));
            continue;
        }
        if t.starts_with('|') {
            let tr = dong.trim();
            let la_ngan = tr.len() > 1
                && tr.ends_with('|')
                && tr
                    .bytes()
                    .all(|b| matches!(b, b'|' | b':' | b'-' | b' ' | b'\t'));
            if la_ngan {
                continue;
            }
            if khoi != Khoi::Bang {
                dong_khoi(&mut dang, &mut khoi, dich);
                khoi = Khoi::Bang;
                bang_hang = 0;
            }
            let bo = tr.strip_prefix('|').unwrap_or(tr);
            let bo = bo.strip_suffix('|').unwrap_or(bo);
            let o = if bang_hang == 0 { "th" } else { "td" };
            dang.the("tr", &[], |h| {
                for c in bo.split('|') {
                    h.the(o, &[], |h| trong_dong(h, c.trim()));
                }
            });
            bang_hang += 1;
            continue;
        }
        dong_khoi(&mut dang, &mut khoi, dich);
        if let Some(trich) = dong.strip_prefix('>') {
            let trich = trich.strip_prefix(' ').unwrap_or(trich);
            dich.the("blockquote", &[], |h| trong_dong(h, trich));
        } else if !dong.trim().is_empty() {
            dich.the("p", &[], |h| trong_dong(h, dong));
        }
    }
    {
        let dich: &mut Html = match &mut muc {
            Some((_, than)) => than,
            None => &mut ngoai,
        };
        dong_khoi(&mut dang, &mut khoi, dich);
    }
    dong_muc(&mut muc, &mut ngoai);
    h.the("div", &[("class", lop)], |h| {
        h.chen_html_khong_thoat(&ngoai.xong());
    });
}

#[cfg(test)]
mod tests {
    use super::{Gap, md};
    use crate::html::Html;

    fn dung(s: &str, gap: Gap) -> String {
        let mut h = Html::new();
        md(&mut h, s, gap);
        h.xong()
    }

    #[test]
    fn cac_khoi() {
        let s = dung(
            "# Sổ\nmở đầu **đậm** và `mã`\n## Mục 1\n- a\n- b\n\n| x | y |\n|---|:-:|\n| 1 | 2 |\n> trích\n### Con\n## Mục 2\nchữ",
            Gap::Co,
        );
        assert_eq!(
            s,
            "<div class=\"wg md md-fold\"><h2>Sổ</h2><p>mở đầu <strong>đậm</strong> và <code>mã</code></p>\
             <details><summary>Mục 1</summary><div class=\"md-sec\"><ul><li>a</li><li>b</li></ul>\
             <div class=\"scroll\"><table><tr><th>x</th><th>y</th></tr><tr><td>1</td><td>2</td></tr></table></div>\
             <blockquote>trích</blockquote><h4>Con</h4></div></details>\
             <details><summary>Mục 2</summary><div class=\"md-sec\"><p>chữ</p></div></details></div>"
        );
        let k = dung("## A\nb", Gap::Khong);
        assert_eq!(k, "<div class=\"wg md\"><h3>A</h3><p>b</p></div>");
    }

    #[test]
    fn thoat_chu() {
        let s = dung("<script>x</script> **<b>** `<i>`", Gap::Khong);
        assert!(!s.contains("<script") && !s.contains("<b>") && !s.contains("<i>"));
        assert!(s.contains("<strong>&lt;b&gt;</strong>"));
    }
}
