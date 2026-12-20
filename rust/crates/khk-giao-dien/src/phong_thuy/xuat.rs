//! Tờ tổng hợp để lưu: tệp .md và bản in (như `ptBlocks`, `ptMd`, `ptPrint` của bản cũ). Máy chủ dựng
//! sẵn cả hai trong đoạn kết quả (thẻ `<template>`); JavaScript chỉ tải tệp hoặc gọi lệnh in.

use std::fmt::Write as _;

use serde_json::Value;

use super::chung::{NIEN_LAYOUT, b, ds, f, n, s, vi_sao};
use super::doan::{KetQua, loi_muc};
use super::trang::nguon_boi;
use crate::html::Html;

/// Một khối của tờ tổng hợp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Khoi {
    H1(String),
    H2(String),
    H3(String),
    P(String),
    Li(String),
    /// Hàng đầu là tiêu đề cột.
    Bang(Vec<Vec<String>>),
}

const CUOI: &str = "QMystic · Khảo Huyền Kinh. Tra cứu theo sách cổ, để tham khảo; không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu.";

fn dc_vi(la: &str) -> &'static str {
    if la == "ban_cong" {
        "Ban công"
    } else {
        "Cửa căn hộ"
    }
}

fn cho_vi(k: &str) -> &'static str {
    match k {
        "cua" => "Cửa chính",
        "toa" => "Lưng nhà",
        "bep" => "Bếp",
        _ => "Phòng ngủ",
    }
}

fn nay(m: &Value) -> String {
    let x = s(m, "nay");
    if x.is_empty() {
        String::new()
    } else {
        format!(" Nhà ngày nay: {x}")
    }
}

fn vi_sao_noi(c: &Value) -> String {
    ds(c, "vi_sao")
        .iter()
        .filter_map(Value::as_str)
        .map(vi_sao)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Các khối của tờ tổng hợp.
pub(super) fn khoi(kq: &KetQua<'_>) -> Vec<Khoi> {
    let res = kq.xem_ok().unwrap_or_default();
    let mut v = Vec::new();
    v.push(Khoi::H1(if res.len() > 1 {
        format!("Phong thủy: so {} căn nhà", res.len())
    } else {
        "Phong thủy: xem căn nhà".to_owned()
    }));
    let ng = kq.ngay;
    v.push(Khoi::P(format!(
        "Lập ngày {:02}/{:02}/{}. Xét theo Bát Trạch của Dương Trạch Thập Thư. Trang chỉ kể điều sách nói, không cộng điểm.",
        ng.ngay, ng.thang, ng.nam
    )));
    v.push(Khoi::H2("Người ở".to_owned()));
    for (i, r) in kq.nguoi.iter().enumerate() {
        let Some(r) = r else { continue };
        let p = &kq.vao.nguoi[i];
        let m = &r["menh"];
        v.push(Khoi::Li(format!(
            "{}: sinh năm {} ({}), {}, cung {} ({}), {}.",
            if i == 0 {
                "Chủ nhà"
            } else {
                "Người thứ hai"
            },
            p.nam.unwrap_or_default(),
            s(m, "ganzhi_vi"),
            if p.nu { "nữ" } else { "nam" },
            s(m, "vi"),
            s(m, "gua"),
            s(m, "group_vi")
        )));
    }
    if res.len() > 1 {
        bang_so(&mut v, res);
    }
    for (i, r) in res.iter().enumerate() {
        can(&mut v, r, i, res.len());
    }
    if let Some(Ok(r)) = &kq.van {
        let (ng, vn) = (&r["nguyen"], &r["van"]);
        v.push(Khoi::H2("Thời vận".to_owned()));
        v.push(Khoi::P(format!(
            "Năm {} thuộc {} ({}–{}), vận {} sao {} ({}–{}). Sao năm vào giữa: {}.",
            kq.vao.nam_xem.unwrap_or_default(),
            s(ng, "vi"),
            n(ng, "tu"),
            n(ng, "den"),
            n(vn, "so"),
            s(vn, "sao"),
            n(vn, "tu"),
            n(vn, "den"),
            s(&r["nien"], "sao")
        )));
        let lc = &r["linh_chinh"];
        if lc.is_object() {
            v.push(Khoi::P(format!("{} ({})", s(lc, "giai"), s(lc, "ghi"))));
        }
    }
    if let Some(Ok(r)) = &kq.phi {
        phi_tinh(&mut v, r);
    }
    if let Some(r) = res.first() {
        v.push(Khoi::H2("Ghi chú".to_owned()));
        for g in ds(r, "ghi_chu") {
            v.push(Khoi::Li(g.as_str().unwrap_or_default().to_owned()));
        }
    }
    v
}

/// Bảng so các căn (khi chọn từ hai căn).
fn bang_so(v: &mut Vec<Khoi>, res: &[Value]) {
    let sao = |r: &Value, cho: &str| {
        ds(r, "muc")
            .iter()
            .find(|x| s(x, "nhom") == "sao" && s(x, "cho") == cho && s(x, "vai") == "chu")
            .map_or_else(
                || "chưa chọn".to_owned(),
                |m| {
                    let loai = match s(m, "loai") {
                        "hop" => "sách nói hợp",
                        "ky" => "sách nói kỵ",
                        _ => "ghi lại",
                    };
                    format!("{}, {} ({loai})", s(m, "phuong"), s(&m["sao"], "vi"))
                },
            )
    };
    v.push(Khoi::H2("So các căn".to_owned()));
    let mut bang = vec![
        std::iter::once(String::new())
            .chain((1..=res.len()).map(|i| format!("Căn {i}")))
            .collect::<Vec<_>>(),
        std::iter::once("Hướng nhà".to_owned())
            .chain(res.iter().map(|r| s(&r["toa_huong"], "goi").to_owned()))
            .collect(),
    ];
    for k in ["cua", "toa", "bep", "phong"] {
        bang.push(
            std::iter::once(cho_vi(k).to_owned())
                .chain(res.iter().map(|r| sao(r, k)))
                .collect(),
        );
    }
    for (t, k) in [("Điều sách nói hợp", "hop"), ("Điều sách nói kỵ", "ky")] {
        bang.push(
            std::iter::once(t.to_owned())
                .chain(res.iter().map(|r| n(&r["dem"], k).to_string()))
                .collect(),
        );
    }
    bang.push(
        std::iter::once("Cách sửa có sách".to_owned())
            .chain(res.iter().map(|r| ds(r, "cai_tao").len().to_string()))
            .collect(),
    );
    v.push(Khoi::Bang(bang));
}

fn can(v: &mut Vec<Khoi>, r: &Value, i: usize, tong: usize) {
    let th = &r["toa_huong"];
    let ban_cong = s(r, "lay") == "ban_cong";
    let truoc = if tong > 1 {
        format!("Căn {}: ", i + 1)
    } else {
        String::new()
    };
    v.push(Khoi::H2(format!("{truoc}{}", s(th, "goi"))));
    let dem = &r["dem"];
    v.push(Khoi::P(format!(
        "Hướng {}° ({}). Có {} điều sách nói hợp, {} điều sách nói kỵ, {} điều ghi lại.",
        f(&th["huong"], "do"),
        s(&th["huong"], "phuong"),
        n(dem, "hop"),
        n(dem, "ky"),
        n(dem, "ghi")
    )));
    for (k, t) in [
        ("ky", "Sách nói kỵ"),
        ("hop", "Sách nói hợp"),
        ("ghi", "Ghi lại để biết"),
    ] {
        let ms: Vec<&Value> = ds(r, "muc").iter().filter(|m| s(m, "loai") == k).collect();
        if ms.is_empty() {
            continue;
        }
        v.push(Khoi::H3(t.to_owned()));
        for m in ms {
            let x = loi_muc(m, r);
            let phan: Vec<String> = [format!("{}.", x.tieu_de), x.vi_sao, x.ngu_hanh]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect();
            v.push(Khoi::Li(phan.join(" ")));
        }
        if k == "ky" && !ds(r, "cai_tao").is_empty() {
            v.push(Khoi::H3("Cách sửa có trong sách".to_owned()));
            for c in ds(r, "cai_tao") {
                v.push(Khoi::Li(format!(
                    "{}{}. {}{} (Dương Trạch Thập Thư, quyển {}, {}; vì {}.)",
                    if s(c, "loai") == "tran" {
                        "Vật trấn: "
                    } else {
                        ""
                    },
                    s(c, "ten"),
                    s(c, "dich"),
                    nay(c),
                    n(c, "quyen"),
                    s(c, "muc_sach"),
                    vi_sao_noi(c)
                )));
            }
        }
    }
    let boi = ds(r, "boi_mach");
    if !boi.is_empty() {
        v.push(Khoi::H3("Bồi bổ thế đất theo sách".to_owned()));
        for m in boi {
            v.push(Khoi::Li(format!(
                "{}. {}{} ({}.)",
                s(m, "ten"),
                s(m, "dich"),
                nay(m),
                nguon_boi(m)
            )));
        }
    }
    if ban_cong {
        v.push(Khoi::P("Chung cư, đang tính theo ban công (cách hiểu cho nhà ngày nay, sách không nói về chung cư).".to_owned()));
    }
    let dc = &r["doi_chieu"];
    if dc.is_object() {
        let la = dc_vi(s(dc, "la"));
        v.push(Khoi::H3(format!("Nếu lấy {} làm hướng", la.to_lowercase())));
        v.push(Khoi::P(format!(
            "{}. {la} ở {}, sao {} của chủ nhà. {}",
            s(dc, "goi"),
            s(dc, "phuong"),
            s(&dc["sao"], "vi"),
            s(dc, "ghi")
        )));
    }
    tuc_le(v, r);
}

/// Tục lệ dân gian liên quan tới các điều kỵ của căn.
fn tuc_le(v: &mut Vec<Khoi>, r: &Value) {
    let tl: Vec<&Value> = ds(&r["tuc_le"], "muc")
        .iter()
        .filter(|x| !ds(x, "vi_sao").is_empty())
        .collect();
    if !tl.is_empty() {
        v.push(Khoi::H3(format!(
            "Tục lệ dân gian ({})",
            s(&r["tuc_le"], "nhan").to_lowercase()
        )));
        for x in tl {
            let goi_y = s(x, "goi_y");
            v.push(Khoi::Li(format!(
                "{} ({}): {}{} Sách: {} Lưu ý: {}",
                s(x, "ten"),
                s(x, "han"),
                s(x, "tuc"),
                if goi_y.is_empty() {
                    String::new()
                } else {
                    format!(" {goi_y}")
                },
                s(x, "sach"),
                s(x, "luu_y")
            )));
        }
    }
}

fn phi_tinh(v: &mut Vec<Khoi>, r: &Value) {
    v.push(Khoi::H2(
        "Phi tinh (Huyền Không, theo Thẩm Thị Huyền Không Học)".to_owned(),
    ));
    v.push(Khoi::P(format!(
        "{}, xây năm {}, vận {}{}. Mỗi ô ghi: sơn tinh, hướng tinh, vận bàn.",
        s(&r["toa_huong"], "goi"),
        n(&r["van"], "nam"),
        n(&r["van"], "so"),
        if b(&r["kiem"], "dung_the") {
            ", dùng sao thế"
        } else {
            ""
        }
    )));
    let o = |g: &str| {
        ds(r, "cung")
            .iter()
            .find(|x| s(x, "cung") == g)
            .map_or_else(String::new, |x| {
                let la = match s(x, "la") {
                    "son" => " (sau lưng)",
                    "huong" => " (trước mặt)",
                    _ => "",
                };
                let p = if g == "中" { "Giữa" } else { s(x, "phuong") };
                format!(
                    "{p}{la}: {} · {} · {}",
                    n(x, "son"),
                    n(x, "huong"),
                    n(x, "van")
                )
            })
    };
    let mut bang = vec![vec![
        "Phía Đông".to_owned(),
        "Giữa trục Nam Bắc".to_owned(),
        "Phía Tây".to_owned(),
    ]];
    for hang in NIEN_LAYOUT.chunks(3) {
        bang.push(hang.iter().map(|g| o(g)).collect());
    }
    v.push(Khoi::Bang(bang));
    for (k, t) in [
        ("tot", "Sách nói tốt"),
        ("ky", "Sách nói kỵ"),
        ("ghi", "Ghi lại để biết"),
    ] {
        let xs: Vec<&Value> = ds(r, "cach").iter().filter(|x| s(x, "loai") == k).collect();
        if xs.is_empty() {
            continue;
        }
        v.push(Khoi::H3(t.to_owned()));
        for x in xs {
            v.push(Khoi::Li(format!(
                "{}. {} ({}; quyển {}, {}.)",
                s(x, "ten"),
                s(x, "giai"),
                s(x, "han"),
                n(x, "quyen"),
                s(x, "muc")
            )));
        }
    }
}

/// Tệp .md của tờ tổng hợp.
pub(super) fn markdown(khoi: &[Khoi]) -> String {
    let mut l: Vec<String> = Vec::new();
    let mut ds_ = false;
    for k in khoi {
        if !matches!(k, Khoi::Li(_)) && ds_ {
            l.push(String::new());
            ds_ = false;
        }
        match k {
            Khoi::H1(x) => l.extend([format!("# {x}"), String::new()]),
            Khoi::H2(x) => l.extend([format!("## {x}"), String::new()]),
            Khoi::H3(x) => l.extend([format!("### {x}"), String::new()]),
            Khoi::P(x) => l.extend([x.clone(), String::new()]),
            Khoi::Li(x) => {
                l.push(format!("- {x}"));
                ds_ = true;
            }
            Khoi::Bang(b) => {
                let hang = |r: &[String]| {
                    let o: Vec<String> = r.iter().map(|c| c.replace('|', "\\|")).collect();
                    format!("| {} |", o.join(" | "))
                };
                if let Some(dau) = b.first() {
                    l.push(hang(dau));
                    let mut ke = String::from("|");
                    for (i, _) in dau.iter().enumerate() {
                        if i > 0 {
                            ke.push('|');
                        }
                        ke.push_str(" --- ");
                    }
                    ke.push('|');
                    l.push(ke);
                    for r in &b[1..] {
                        l.push(hang(r));
                    }
                    l.push(String::new());
                }
            }
        }
    }
    let mut ra = l.join("\n");
    let _ = write!(
        ra,
        "\n\n---\n\n*{CUOI} File này do người xem tự tải về; máy chủ không lưu dữ liệu.*\n"
    );
    ra
}

/// Bản in: trang trắng chữ đen, chỉ tờ tổng hợp.
pub(super) fn ban_in(h: &mut Html, khoi: &[Khoi]) {
    h.the("div", &[("class", "pt-in")], |h| {
        let mut i = 0;
        while i < khoi.len() {
            match &khoi[i] {
                Khoi::Li(_) => {
                    h.the("ul", &[], |h| {
                        while let Some(Khoi::Li(x)) = khoi.get(i) {
                            h.the_chu("li", &[], x);
                            i += 1;
                        }
                    });
                    continue;
                }
                Khoi::H1(x) => {
                    h.the_chu("h1", &[], x);
                }
                Khoi::H2(x) => {
                    h.the_chu("h2", &[], x);
                }
                Khoi::H3(x) => {
                    h.the_chu("h3", &[], x);
                }
                Khoi::P(x) => {
                    h.the_chu("p", &[], x);
                }
                Khoi::Bang(b) => {
                    h.the("table", &[], |h| {
                        if let Some(dau) = b.first() {
                            h.the("thead", &[], |h| {
                                h.the("tr", &[], |h| {
                                    for c in dau {
                                        h.the_chu("th", &[], c);
                                    }
                                });
                            });
                        }
                        h.the("tbody", &[], |h| {
                            for r in b.iter().skip(1) {
                                h.the("tr", &[], |h| {
                                    if let Some((dau, sau)) = r.split_first() {
                                        h.the_chu("th", &[], dau);
                                        for c in sau {
                                            h.the_chu("td", &[], c);
                                        }
                                    }
                                });
                            }
                        });
                    });
                }
            }
            i += 1;
        }
        h.the_chu("p", &[("class", "pt-in-cuoi")], CUOI);
    });
}

#[cfg(test)]
mod tests {
    use super::{Khoi, markdown};

    #[test]
    fn md_bang_va_ds() {
        let md = markdown(&[
            Khoi::H1("A".into()),
            Khoi::Li("x".into()),
            Khoi::Li("y".into()),
            Khoi::Bang(vec![
                vec![String::new(), "Căn 1".into()],
                vec!["a|b".into(), "c".into()],
            ]),
        ]);
        assert!(md.starts_with("# A\n\n- x\n- y\n\n|  | Căn 1 |\n| --- | --- |\n| a\\|b | c |\n"));
        assert!(md.ends_with("máy chủ không lưu dữ liệu.*\n"));
    }
}
