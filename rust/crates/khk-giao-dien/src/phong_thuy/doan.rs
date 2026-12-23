//! Đoạn kết quả của `POST /phan/phong-thuy`: từng phần mang `data-o="<chỗ>"` (`t1`–`t5` dòng tóm tắt
//! của năm bước, `sao` tên sao tám phương cho vòng la bàn và ô chọn phương, `kl` thẻ Kết luận, `s1`,
//! `s2`, `do`, `van`, `nien`, `hk`, `s5`). JavaScript chuyển mỗi phần vào chỗ `#pt-o-<chỗ>` của trang; không có
//! JavaScript thì các phần hiện liền nhau, mỗi phần có tiêu đề riêng.
//!
//! Lời văn, thứ tự và cách chọn cách sửa theo `phong-thuy.js` của bản cũ.

use std::fmt::Write as _;

use serde_json::Value;

use super::chung::{
    NIEN_LAYOUT, SAO9, b, co, cung_hanh, do_, doan_quet, ds, f, ghi_chu, goi_y, goi_y_quet, han,
    hanh_vi, ket_vi, kl_trong, n, nhan, phuong, s, sao_nhan, sao_tu_dien, thuat, vi_sao,
};
use super::vao::Vao;
use super::xuat;
use crate::html::{Html, ThuocTinh};
use crate::phan::loi;

/// Ngày lập (giờ Việt Nam), in ở đầu tệp tải về.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NgayLap {
    /// Ngày.
    pub ngay: u32,
    /// Tháng.
    pub thang: u32,
    /// Năm.
    pub nam: i32,
}

/// Kết quả đã tính cho một biểu mẫu.
#[derive(Debug, Clone)]
pub struct KetQua<'a> {
    /// Biểu mẫu đã đọc.
    pub vao: &'a Vao,
    /// `POST /api/bat-trach` của từng người trong `vao.nguoi` (`None`: chưa có năm sinh hoặc lỗi).
    pub nguoi: Vec<Option<Value>>,
    /// Lời báo của `POST /api/bat-trach` cho người có năm sinh mà không tính được.
    pub loi_nguoi: Vec<String>,
    /// `ngu_hanh` của cung chủ nhà.
    pub ngu_hanh: Option<Value>,
    /// `toa_huong` của căn đang điền (lỗi: lời báo).
    pub toa: Result<Value, String>,
    /// `van` của năm cần xem.
    pub van: Option<Result<Value, String>>,
    /// `phi_tinh` của căn đang điền (khi có năm xây).
    pub phi: Option<Result<Value, String>>,
    /// `xem_nha` của từng căn (khi có năm sinh của chủ nhà).
    pub xem: Option<Result<Vec<Value>, String>>,
    /// Ngày lập.
    pub ngay: NgayLap,
    /// Số đo nắng gió (`khk_tri_thuc::khoa_hoc()`) và liên kết tới trang Khoa học.
    pub do_duoc: (&'a Value, String),
}

impl KetQua<'_> {
    /// Có phép tính nào báo lỗi không (đoạn khi đó trả mã 422 như `/api/*`).
    pub fn co_loi(&self) -> bool {
        !self.loi_nguoi.is_empty()
            || self.toa.is_err()
            || matches!(self.van, Some(Err(_)))
            || matches!(self.phi, Some(Err(_)))
            || matches!(self.xem, Some(Err(_)))
    }

    fn chu(&self) -> Option<&Value> {
        self.nguoi.first().and_then(Option::as_ref)
    }

    fn van_ok(&self) -> Option<&Value> {
        self.van.as_ref().and_then(|r| r.as_ref().ok())
    }

    fn phi_ok(&self) -> Option<&Value> {
        self.phi.as_ref().and_then(|r| r.as_ref().ok())
    }

    pub(super) fn xem_ok(&self) -> Option<&[Value]> {
        self.xem
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(Vec::as_slice)
    }

    /// Sao của tám phương theo cung chủ nhà: (cung, tên sao, tốt).
    fn vong(&self) -> Vec<(&str, &Value)> {
        self.ngu_hanh.as_ref().map_or_else(Vec::new, |nh| {
            ds(nh, "phuong")
                .iter()
                .map(|x| (s(x, "cung"), &x["sao"]))
                .collect()
        })
    }

    /// Năm cần xem (chỉ khi đã tính được vận, như bản cũ).
    pub(super) fn nam_xem(&self) -> Option<i64> {
        self.van_ok().and(self.vao.nam_xem)
    }
}

/// Dựng đoạn kết quả.
pub fn doan(kq: &KetQua<'_>) -> String {
    let mut h = Html::new();
    tom_tat(&mut h, kq);
    sao_tam_phuong(&mut h, kq);
    phan(&mut h, "kl", "Kết luận", |h| ket_luan(h, kq));
    phan(&mut h, "s1", "Người ở", |h| buoc1(h, kq));
    phan(&mut h, "s2", "Hướng nhà", |h| buoc2(h, kq));
    h.the("div", &[("class", "pt-phan"), ("data-o", "do")], |h| {
        do_duoc(h, kq);
    });
    phan(&mut h, "van", "Vận 20 năm", |h| van(h, kq));
    phan(&mut h, "nien", "Sao năm", |h| nien(h, kq));
    phan(&mut h, "hk", "Huyền Không của nhà", |h| {
        phi_tinh(h, kq);
    });
    phan(&mut h, "s5", "Tổng hợp và cách sửa", |h| {
        buoc5(h, kq);
    });
    h.xong()
}

fn phan(h: &mut Html, cho: &str, ten: &str, than: impl FnOnce(&mut Html)) {
    h.the("div", &[("class", "pt-phan"), ("data-o", cho)], |h| {
        h.the_chu("h2", &[("class", "pt-ph")], ten);
        than(h);
    });
}

fn bao_loi(h: &mut Html, thong_bao: &str) {
    h.chen_html_khong_thoat(&loi(thong_bao));
}

// ---------- Dòng tóm tắt ----------

fn tien_to_can(kq: &KetQua<'_>) -> String {
    if kq.vao.chon {
        format!("Căn {} · ", kq.vao.dang + 1)
    } else {
        String::new()
    }
}

/// Năm dòng tóm tắt ở đầu năm bước.
pub(super) fn cac_dong(kq: &KetQua<'_>) -> [String; 5] {
    let v = kq.vao;
    let c = v.can_dang();
    let t1 = if kq.chu().is_some() {
        let mut parts = Vec::new();
        let mut nhom = Vec::new();
        for (i, r) in kq.nguoi.iter().enumerate() {
            if let Some(r) = r {
                let ai = if i == 0 {
                    "Chủ nhà"
                } else {
                    "Người thứ hai"
                };
                let nam = v.nguoi[i].nam.unwrap_or_default();
                parts.push(format!("{ai} {nam} · {}", s(&r["menh"], "vi")));
                nhom.push(s(&r["menh"], "group"));
            }
        }
        let mut t = parts.join(" · ");
        if nhom.len() == 2 && nhom[0] != nhom[1] {
            t.push_str(" (khác nhóm)");
        }
        t
    } else {
        "Chưa có năm sinh".to_owned()
    };
    let can = tien_to_can(kq);
    let goi = kq
        .toa
        .as_ref()
        .ok()
        .map_or_default(|th| format!(" · {}", s(th, "goi")));
    let t2 = format!(
        "{can}{} · {}{goi}",
        if c.chung_cu {
            "Chung cư"
        } else {
            "Nhà đất"
        },
        do_(c.chinh())
    );
    let mut cho: Vec<String> = Vec::new();
    if let Some(g) = c.cua {
        cho.push(format!("Cửa {}", phuong(g)));
    }
    if let Some(g) = c.bep {
        cho.push(format!("Bếp {}", phuong(g)));
    }
    if let Some(g) = c.phong {
        cho.push(format!("Phòng ngủ {}", phuong(g)));
    }
    if c.so_dieu() > 0 {
        cho.push(format!("đã chọn {} điều", c.so_dieu()));
    }
    let t3 = if cho.is_empty() {
        format!("{can}Chưa chọn gì")
    } else {
        format!("{can}{}", cho.join(" · "))
    };
    let t4 = kq.van_ok().map_or_else(String::new, |r| {
        let mut t = format!(
            "{} · vận {} {} · sao năm {}",
            kq.vao.nam_xem.unwrap_or_default(),
            n(&r["van"], "so"),
            s(&r["van"], "sao"),
            s(&r["nien"], "sao")
        );
        if let Some(p) = kq.phi_ok() {
            let _ = write!(t, " · nhà xây vận {}", n(&p["van"], "so"));
        }
        t
    });
    let t5 = match kq.xem_ok() {
        None => "Cần năm sinh của chủ nhà".to_owned(),
        Some(res) if res.len() > 1 => format!("So {} căn", res.len()),
        Some(res) => {
            let r = &res[0];
            format!(
                "{} điều kỵ · {} cách sửa · {} điều hợp",
                n(&r["dem"], "ky"),
                ds(r, "cai_tao").len() + ds(r, "boi_mach").len(),
                n(&r["dem"], "hop")
            )
        }
    };
    [t1, t2, t3, t4, t5]
}

fn tom_tat(h: &mut Html, kq: &KetQua<'_>) {
    for (i, t) in cac_dong(kq).iter().enumerate() {
        let cho = format!("t{}", i + 1);
        h.the_chu("span", &[("class", "pt-tom-d"), ("data-o", &cho)], t);
    }
}

/// Tên sao của tám phương (vòng la bàn tô màu, ô chọn phương thêm tên sao).
fn sao_tam_phuong(h: &mut Html, kq: &KetQua<'_>) {
    let vong = kq.vong();
    h.the("ul", &[("data-o", "sao"), ("hidden", "hidden")], |h| {
        for (g, sao) in vong {
            h.the_chu(
                "li",
                &[
                    ("data-q", g),
                    ("data-tot", if b(sao, "tot") { "1" } else { "0" }),
                ],
                s(sao, "vi"),
            );
        }
    });
}

// ---------- Kết luận ----------

fn ket_luan(h: &mut Html, kq: &KetQua<'_>) {
    let (Some(chu), Some(res)) = (kq.chu(), kq.xem_ok()) else {
        kl_trong(h);
        return;
    };
    let i = if res.len() > 1 {
        kq.vao.dang.min(res.len() - 1)
    } else {
        0
    };
    let r = &res[i];
    if res.len() > 1 {
        nhan(h, &format!("Kết luận · căn {}", i + 1));
    } else {
        nhan(h, "Kết luận");
    }
    h.the_chu("p", &[("class", "pt-kl-goi")], s(&r["toa_huong"], "goi"));
    let m = &chu["menh"];
    h.the("p", &[("class", "pt-kl-sub")], |h| {
        h.chu(&format!("Chủ nhà cung {} ", s(m, "vi")));
        han(h, s(m, "gua"));
        h.chu(&format!(" · {}", s(m, "group_vi")));
        if let (Some(v), Some(y)) = (kq.van_ok(), kq.vao.nam_xem) {
            h.chu(&format!(" · năm {y} vận {}", n(&v["van"], "so")));
        }
    });
    h.the("div", &[("class", "pt-kl-ns")], |h| {
        let sua = ds(r, "cai_tao").len() + ds(r, "boi_mach").len();
        for (lop, so, chu) in [
            ("ky", n(&r["dem"], "ky"), "điều kỵ"),
            ("sua", i64::try_from(sua).unwrap_or_default(), "cách sửa"),
            ("hop", n(&r["dem"], "hop"), "điều hợp"),
        ] {
            let lop = format!("pt-kl-n {lop}");
            h.the("span", &[("class", &lop)], |h| {
                h.so(so);
                h.the_chu("small", &[], chu);
            });
        }
    });
    let mut top: Vec<(&str, usize, &Value)> = Vec::new();
    for (k, toi_da) in [("ky", 3), ("hop", 1)] {
        let ms = ds(r, "muc").iter().filter(|m| s(m, "loai") == k);
        top.extend(ms.take(toi_da).enumerate().map(|(j, m)| (k, j, m)));
    }
    if top.is_empty() {
        goi_y(
            h,
            "Chọn cửa, bếp, phòng hoặc bấm vài điều ở bước 3 để có kết quả.",
        );
    } else {
        h.the("ul", &[("class", "pt-kl-top")], |h| {
            for (k, j, m) in top {
                let fx = cach_sua_cua(r, m);
                let href = format!("#{}", id_dong(i, k, j));
                let lop = format!("pt-kl-i {k}");
                h.the("li", &[], |h| {
                    h.the(
                        "a",
                        &[("class", &lop), ("href", &href), ("data-pt", "toi")],
                        |h| {
                            h.the_chu("span", &[("class", "pt-kl-t")], &loi_muc(m, r).tieu_de);
                            let em = if fx.sua.len() + fx.boi.len() > 0 {
                                "có cách sửa"
                            } else {
                                "xem"
                            };
                            h.the_chu("em", &[], em);
                        },
                    );
                });
            }
        });
    }
    h.the_chu(
        "a",
        &[
            ("class", "pt-kl-go"),
            ("href", "#pt-b5"),
            ("data-pt", "mo-5"),
        ],
        "Xem đủ kết quả",
    );
}

fn id_dong(can: usize, k: &str, j: usize) -> String {
    format!("pt-r{can}-{k}-{j}")
}

// ---------- Bước 1: người ở ----------

const BT_LAYOUT: [Option<&str>; 9] = [
    Some("巽"),
    Some("離"),
    Some("坤"),
    Some("震"),
    None,
    Some("兌"),
    Some("艮"),
    Some("坎"),
    Some("乾"),
];

fn luoi_bat_trach(h: &mut Html, m: &Value, dirs: &[Value]) {
    h.the(
        "div",
        &[
            ("class", "pt-bt"),
            ("role", "list"),
            ("aria-label", "Tám hướng"),
        ],
        |h| {
            for g in BT_LAYOUT {
                let Some(g) = g else {
                    h.the(
                        "div",
                        &[("class", "pt-bt-o giua"), ("role", "listitem")],
                        |h| {
                            h.the_chu("strong", &[], &format!("Cung {}", s(m, "vi")));
                            h.the("span", &[], |h| thuat(h, "Đông tứ mệnh", s(m, "group_vi")));
                            h.the_chu(
                                "small",
                                &[],
                                &format!("{} · {}", s(m, "ganzhi_vi"), s(&m["yuan"], "vi")),
                            );
                        },
                    );
                    continue;
                };
                let Some(d) = dirs.iter().find(|d| s(d, "gua") == g) else {
                    continue;
                };
                let st = &d["star"];
                let lop = format!("pt-bt-o bt-{}", s(st, "group"));
                h.the("div", &[("class", &lop), ("role", "listitem")], |h| {
                    h.the_chu("span", &[("class", "pt-bt-p")], s(d, "direction_vi"));
                    h.the_chu("span", &[("class", "pt-bt-q")], s(d, "gua_vi"));
                    let title = format!("{} · {}", s(st, "han"), s(st, "nine_vi"));
                    h.the("b", &[("title", &title)], |h| {
                        thuat(h, sao_tu_dien(s(st, "vi")), s(st, "vi"));
                    });
                    h.the_chu("small", &[], s(st, "nine_vi"));
                });
            }
        },
    );
}

fn bat_trach(h: &mut Html, r: &Value) {
    h.the("div", &[("class", "pt-bt-w")], |h| {
        luoi_bat_trach(h, &r["menh"], ds(r, "directions"));
        h.the("p", &[("class", "pt-legend")], |h| {
            h.the_chu("span", &[("class", "bt-key cat")], "Sao tốt");
            h.the_chu("span", &[("class", "bt-key hung")], "Sao xấu");
            h.the_chu("span", &[("class", "bt-key ban_cung")], "Bản cung");
        });
        goi_y_quet(h, "Theo sách Dương Trạch Thập Thư: hướng có sao tốt thì đặt cửa, chỗ ở; hướng có sao xấu thì đặt chỗ phụ. Vợ chồng khác cung thì sách lấy cung người chồng.");
        if co(r, "alt") {
            let alt = &r["alt"];
            h.the_chu(
                "h3",
                &[("class", "pt-h3")],
                &format!("Nếu tính năm theo Lập Xuân ({})", s(&alt["menh"], "ganzhi_vi")),
            );
            luoi_bat_trach(h, &alt["menh"], ds(alt, "directions"));
        }
        let canh_bao = ds(r, "warnings");
        if !canh_bao.is_empty() {
            h.the("ul", &[("class", "pt-canh")], |h| {
                for w in canh_bao {
                    h.the_chu("li", &[], w.as_str().unwrap_or_default());
                }
            });
        }
    });
}

fn ngu_hanh(h: &mut Html, r: &Value) {
    h.the("details", &[("class", "pt-more")], |h| {
        h.the_chu("summary", &[], "Ngũ hành của tám phương");
        goi_y_quet(h, "Mỗi sao có một hành, mỗi phương cũng có một hành. Sao và phương sinh nhau thì sách cho là tốt hơn, khắc nhau thì kém đi.");
        h.the("ul", &[("class", "pt-nh")], |h| {
            for x in ds(r, "phuong") {
                let sao = &x["sao"];
                let lop = if b(sao, "tot") { "tot" } else { "xau" };
                h.the("li", &[("class", lop)], |h| {
                    h.the_chu(
                        "span",
                        &[("class", "pt-nh-p")],
                        &format!("{} · {}", s(x, "phuong"), s(x, "vi")),
                    );
                    h.the("b", &[], |h| thuat(h, sao_tu_dien(s(sao, "vi")), s(sao, "vi")));
                    h.the("span", &[("class", "pt-nh-r")], |h| {
                        hanh(h, s(sao, "hanh_vi"));
                        h.chu(" vào ");
                        hanh(h, s(x, "hanh_cung_vi"));
                        h.the_chu("small", &[], s(x, "quan_he_vi"));
                    });
                    let sach = &x["sach"];
                    let loi = if sach.is_object() {
                        format!("{}. {}", ket_vi(s(sach, "ket")), s(sach, "dich"))
                    } else {
                        "Bài này không nói riêng cho Phục Vị.".to_owned()
                    };
                    h.the_chu("small", &[("class", "pt-nh-s")], &loi);
                });
            }
        });
    });
}

fn hanh(h: &mut Html, vi: &str) {
    let lop = format!("el el-{}", lop_hanh(vi));
    h.the_chu("span", &[("class", &lop)], vi);
}

fn lop_hanh(vi: &str) -> &'static str {
    match vi {
        "Mộc" => "moc",
        "Hỏa" => "hoa",
        "Thổ" => "tho",
        "Kim" => "kim",
        _ => "thuy",
    }
}

fn buoc1(h: &mut Html, kq: &KetQua<'_>) {
    for e in &kq.loi_nguoi {
        bao_loi(h, e);
    }
    let Some(chu) = kq.chu() else {
        goi_y(h, "Gõ năm sinh âm lịch của chủ nhà, đủ 4 số.");
        return;
    };
    h.the("div", &[("class", "pt-menhs")], |h| {
        for (i, r) in kq.nguoi.iter().enumerate() {
            let Some(r) = r else { continue };
            let m = &r["menh"];
            h.the("div", &[("class", "pt-menh")], |h| {
                nhan(
                    h,
                    if i == 0 {
                        "Chủ nhà"
                    } else {
                        "Người thứ hai"
                    },
                );
                h.the("b", &[], |h| {
                    thuat(h, "Cung mệnh", "Cung");
                    h.chu(&format!(" {} ", s(m, "vi")));
                    super::chung::han(h, s(m, "gua"));
                });
                h.the("small", &[], |h| {
                    thuat(h, s(m, "group_vi"), s(m, "group_vi"));
                    h.chu(&format!(" · {}", s(m, "ganzhi_vi")));
                });
                if let (0, Some(nh)) = (i, kq.ngu_hanh.as_ref()) {
                    h.the("small", &[], |h| {
                        h.chu("Hành của cung: ");
                        let vi = hanh_vi(s(nh, "hanh"));
                        let lop = format!("el el-{}", lop_hanh(vi));
                        h.the("span", &[("class", &lop)], |h| thuat(h, "Ngũ hành", vi));
                    });
                }
            });
        }
    });
    let nhom: Vec<&str> = kq
        .nguoi
        .iter()
        .flatten()
        .map(|r| s(&r["menh"], "group"))
        .collect();
    if nhom.len() == 2 && nhom[0] != nhom[1] {
        doan_quet(
            h,
            "p",
            "pt-warn",
            "Hai người khác nhóm. Sách lấy cung người chồng làm chính, và chỉ cách chia gian cho vợ ở bước 5.",
        );
    }
    h.the("details", &[("class", "pt-more"), ("open", "open")], |h| {
        h.the_chu("summary", &[], "Tám phương của chủ nhà");
        bat_trach(h, chu);
    });
    if let Some(nh) = &kq.ngu_hanh {
        ngu_hanh(h, nh);
    }
}

// ---------- Bước 2: tọa hướng ----------

fn lech(x: &Value) -> String {
    let v = f(x, "lech").abs();
    if v < 0.25 {
        return "đúng tâm sơn".to_owned();
    }
    let mut t = format!("lệch {} về phía {}", do_(v), s(&x["ke"], "vi"));
    if v >= 6.0 {
        t.push_str(" (sát ranh, nên đo lại)");
    }
    t
}

fn buoc2(h: &mut Html, kq: &KetQua<'_>) {
    let r = match &kq.toa {
        Ok(r) => r,
        Err(e) => return bao_loi(h, e),
    };
    let vong = kq.vong();
    let c = kq.vao.can_dang();
    let (cc, bc) = (c.chung_cu, c.lay_ban_cong());
    doan_quet(h, "h3", "pt-goi", s(r, "goi"));
    h.the("div", &[("class", "pt-dirs")], |h| {
        let nhan_h = if bc {
            "Hướng (ban công)"
        } else if cc {
            "Hướng (cửa căn hộ)"
        } else {
            "Hướng (mặt nhà)"
        };
        let nhan_t = if cc {
            "Tọa (phía sau)"
        } else {
            "Tọa (lưng nhà)"
        };
        for (nhan_, x, lop) in [
            (nhan_h, &r["huong"], "pt-dir h"),
            (nhan_t, &r["toa"], "pt-dir t"),
        ] {
            h.the("div", &[("class", lop)], |h| {
                nhan(h, nhan_);
                h.the("b", &[], |h| {
                    han(h, s(x, "han"));
                    h.chu(&format!(" {}", s(x, "vi")));
                });
                h.the_chu(
                    "small",
                    &[],
                    &format!("{} · quái {}", s(x, "phuong"), s(x, "que_vi")),
                );
                if let Some((_, sao)) = vong.iter().find(|(g, _)| *g == s(x, "que")) {
                    sao_nhan(h, sao);
                }
                h.the_chu("small", &[], &lech(x));
            });
        }
    });
    if vong.is_empty() {
        goi_y(
            h,
            "Điền năm sinh ở bước 1 để biết mặt nhà và lưng nhà rơi vào sao nào.",
        );
    }
    ghi_chu(h, ds(r, "ghi_chu"));
}

/// Tấm "Đo được" cuối bước 2, trải hết chiều ngang; phần rỗng vẫn gửi để xóa tấm của lần tính trước.
fn do_duoc(h: &mut Html, kq: &KetQua<'_>) {
    let Ok(r) = &kq.toa else { return };
    let c = kq.vao.can_dang();
    // Cửa căn hộ thường mở vào hành lang nên hướng cửa không cho biết nắng gió.
    if !c.chung_cu || c.lay_ban_cong() {
        let tot: Vec<&str> = kq
            .vong()
            .iter()
            .filter(|(_, sao)| b(sao, "tot"))
            .map(|(q, _)| *q)
            .collect();
        let (d, lien_ket) = &kq.do_duoc;
        crate::khoa_hoc::tam_phong_thuy(h, d, s(&r["huong"], "que"), &tot, lien_ket);
    }
}

// ---------- Bước 4: vận, sao năm, phi tinh ----------

const VAN_NAM: i64 = 20;

fn van(h: &mut Html, kq: &KetQua<'_>) {
    let r = match &kq.van {
        None => return,
        Some(Err(e)) => return bao_loi(h, e),
        Some(Ok(r)) => r,
    };
    let nam_xem = kq.vao.nam_xem.unwrap_or_default();
    let v = &r["van"];
    let (so, sao) = (n(v, "so"), s(v, "sao"));
    let dau = n(v, "tu") - (so - 1) * VAN_NAM;
    h.the("h3", &[("class", "pt-goi")], |h| {
        thuat(h, "Vận", &format!("Vận {so}"));
        h.chu(&format!(", sao {sao}"));
    });
    let ng = &r["nguyen"];
    h.the("p", &[("class", "pt-sub")], |h| {
        thuat(h, "Tam nguyên", s(ng, "vi"));
        h.chu(&format!(
            " {}–{} · vận {so} từ {} đến {}",
            n(ng, "tu"),
            n(ng, "den"),
            n(v, "tu"),
            n(v, "den")
        ));
    });
    h.the(
        "ol",
        &[("class", "pt-strip"), ("aria-label", "Chín vận")],
        |h| {
            for (i, ten) in SAO9.iter().enumerate() {
                let i64_i = i64::try_from(i).unwrap_or_default();
                let tu_nam = dau + i64_i * VAN_NAM;
                let nhom = (i / 3).to_string();
                let mut tt: Vec<ThuocTinh<'_>> = vec![("data-n", &nhom)];
                if i64_i + 1 == so {
                    tt.push(("class", "on"));
                    tt.push(("aria-current", "true"));
                }
                h.the("li", &tt, |h| {
                    h.the_chu("b", &[], &(i + 1).to_string());
                    h.the_chu("span", &[], ten);
                    h.the_chu("small", &[], &format!("{tu_nam}–{}", tu_nam + VAN_NAM - 1));
                });
            }
        },
    );
    h.the("p", &[("class", "pt-legend pt-yuan")], |h| {
        h.the_chu("span", &[], "Vận 1–3 Thượng nguyên");
        h.the_chu("span", &[], "4–6 Trung nguyên");
        h.the_chu("span", &[], "7–9 Hạ nguyên");
    });
    van_la_gi(h, so, sao, n(v, "tu"), n(v, "den"), nam_xem, dau);
    linh_chinh(h, &r["linh_chinh"]);
    ghi_chu(h, ds(r, "ghi_chu"));
}

/// Tấm "Vận là gì": ba đoạn ngắn cho người chưa biết gì, số năm lấy theo năm đang xem.
fn van_la_gi(h: &mut Html, so: i64, sao: &str, tu: i64, den: i64, y: i64, dau: i64) {
    let het = dau + 9 * VAN_NAM;
    let cuoi = if so == 9 {
        format!(" Đây là vận cuối của vòng. Năm {het} bắt đầu vòng mới, vận 1.")
    } else {
        String::new()
    };
    let doan = |h: &mut Html, dau: &str, chu: &str| {
        h.the("p", &[], |h| {
            h.the_chu("b", &[], dau);
            h.chu(" ");
            super::quet::quet(h, chu);
        });
    };
    h.the("details", &[("class", "pt-more pt-vlg")], |h| {
        h.the_chu("summary", &[], "Vận là gì, đang ở vận nào");
        doan(h, "Vận là gì.", "Người xưa chia thời gian thành từng vòng 180 năm. Mỗi vòng có ba chặng 60 năm, gọi là Thượng nguyên, Trung nguyên, Hạ nguyên. Mỗi chặng lại chia ba, mỗi phần 20 năm, gọi là một vận. Cả vòng có chín vận, đánh số 1 đến 9.");
        doan(h, "Đang ở đâu.", &format!("Năm {y} nằm trong vận {so}, kéo dài từ {tu} đến {den}.{cuoi}"));
        doan(
            h,
            &format!("Vận {so} nghĩa là gì."),
            &format!("Mỗi vận mang tên một trong chín sao. Vận {so} mang tên sao {sao}. Tên chín sao là số và màu: Nhất Bạch là một trắng, Nhị Hắc hai đen, Tam Bích ba xanh biếc, Tứ Lục bốn xanh lục, Ngũ Hoàng năm vàng, Lục Bạch sáu trắng, Thất Xích bảy đỏ, Bát Bạch tám trắng, Cửu Tử chín tím. Phái Huyền Không coi sao của vận đang chạy là sao mạnh nhất trong 20 năm đó và dùng nó để xét hướng nhà."),
        );
        doan(h, "Phần nào chắc, phần nào chưa.", "Vòng 180 năm và ba chặng 60 năm có ghi trong hai sách QMystic đã đọc. Cách chia mỗi vận 20 năm có trong Thẩm Thị Huyền Không Học; chỉ một sách nói thẳng, nên QMystic ghi rõ là một nguồn. Phần phi tinh ngay dưới xét căn nhà theo vận, theo sách này. Bước 1 đến bước 3 xét theo Bát Trạch.");
    });
}

/// Chính thần, linh thần của vận đang xem.
fn linh_chinh(h: &mut Html, x: &Value) {
    if !x.is_object() {
        return;
    }
    h.the("section", &[("class", "pt-lc")], |h| {
        h.the_chu("h4", &[], "Phương hợp nước, phương hợp đất cao");
        h.the("p", &[("class", "pt-lc-row")], |h| {
            for (lop, ten, k, loi) in [
                ("pt-lc-b linh", "Linh thần", "linh", "hợp chỗ thấp, có nước"),
                ("pt-lc-b chinh", "Chính thần", "chinh", "hợp đất cao, đất đặc"),
            ] {
                h.the("span", &[("class", lop)], |h| {
                    h.the("small", &[], |h| thuat(h, ten, ten));
                    h.the_chu("b", &[], s(&x[k], "phuong"));
                    h.the_chu("small", &[], loi);
                });
            }
        });
        if b(x, "gui") {
            goi_y(h, "Vận 5 không có phương riêng: mười năm đầu gửi ở Khôn (Tây Nam), mười năm sau gửi ở Cấn (Đông Bắc).");
        }
        goi_y_quet(
            h,
            &format!(
                "{} Phương tính từ giữa nhà nhìn ra; chỉ có nghĩa khi phương đó thật sự có nước hoặc đất cao.",
                s(x, "ghi")
            ),
        );
    });
}

/// Lưới chín cung của sao năm, Nam ở trên.
fn luoi_nien(h: &mut Html, nien: &Value) {
    let cung = ds(nien, "cung");
    h.the(
        "div",
        &[
            ("class", "pt-nien"),
            ("role", "list"),
            ("aria-label", "Chín cung của sao năm"),
        ],
        |h| {
            for g in NIEN_LAYOUT {
                let Some(c) = cung.iter().find(|c| s(c, "cung") == g) else {
                    continue;
                };
                let lop = if g == "中" {
                    format!("pt-cung s{} mid", n(c, "so"))
                } else {
                    format!("pt-cung s{}", n(c, "so"))
                };
                h.the("div", &[("class", &lop), ("role", "listitem")], |h| {
                    let p = if g == "中" {
                        "Giữa".to_owned()
                    } else {
                        format!("{} · {}", s(c, "phuong"), s(c, "vi"))
                    };
                    h.the_chu("span", &[("class", "pt-cung-p")], &p);
                    h.the_chu("b", &[], &n(c, "so").to_string());
                    h.the_chu("small", &[], s(c, "sao"));
                });
            }
        },
    );
}

fn nien(h: &mut Html, kq: &KetQua<'_>) {
    let r = match &kq.van {
        None => return,
        Some(Err(e)) => return bao_loi(h, e),
        Some(Ok(r)) => r,
    };
    let y = kq.vao.nam_xem.unwrap_or_default();
    let nien = &r["nien"];
    h.the_chu(
        "h3",
        &[("class", "pt-goi")],
        &format!("Sao năm {y}: {} vào giữa", s(nien, "sao")),
    );
    goi_y_quet(
        h,
        "Vận đổi 20 năm một lần, sao năm đổi mỗi năm. Hai thứ này khác nhau. Mỗi năm một trong chín sao vào ô giữa, tám sao còn lại xếp ra tám phương theo thứ tự cố định.",
    );
    luoi_nien(h, nien);
    if let Ok(th) = &kq.toa {
        let c = kq.vao.can_dang();
        let cua = c.cua.unwrap_or_else(|| s(&th["huong"], "que"));
        if let Some(x) = ds(nien, "cung").iter().find(|x| s(x, "cung") == cua) {
            let can = if kq.vao.chon {
                format!(" (căn {})", kq.vao.dang + 1)
            } else {
                String::new()
            };
            doan_quet(
                h,
                "p",
                "pt-sub",
                &format!(
                    "Năm {y}, phương cửa chính ({}) có sao {}{can}. Bát Trạch không xét sao năm; đây chỉ là chỗ để xem, chưa có lời sách.",
                    s(x, "phuong"),
                    s(x, "sao")
                ),
            );
        }
    }
    goi_y(
        h,
        "Sao năm đổi ở Lập Xuân (khoảng 4/2 dương lịch), không đổi ở Tết.",
    );
}

fn kiem_vi(k: &str) -> &'static str {
    match k {
        "kiem_duoc" => "kiêm được",
        "sai_am_duong" => "sai âm dương",
        "xuat_quai" => "ra khỏi quái",
        _ => "",
    }
}

fn phi_tinh(h: &mut Html, kq: &KetQua<'_>) {
    let r = match &kq.phi {
        None => return goi_y(h, "Điền năm xây xong để lập bàn."),
        Some(Err(e)) => return bao_loi(h, e),
        Some(Ok(r)) => r,
    };
    let v = n(&r["van"], "so");
    let kiem = &r["kiem"];
    let mut sau = format!(" ({}–{})", n(&r["van"], "tu"), n(&r["van"], "den"));
    if f(kiem, "lech") >= 0.25 {
        let _ = write!(
            sau,
            " · lệch {} về {} ({})",
            do_(f(kiem, "lech")),
            s(&kiem["ke"], "vi"),
            kiem_vi(s(kiem, "loai"))
        );
    }
    if b(kiem, "dung_the") {
        sau.push_str(" · dùng sao thế");
    }
    h.the("p", &[("class", "pt-sub")], |h| {
        h.chu(&format!(
            "{} · xây năm {}, ",
            s(&r["toa_huong"], "goi"),
            n(&r["van"], "nam")
        ));
        thuat(h, "Vận", &format!("vận {v}"));
        h.chu(&sau);
    });
    let tp = &r["thuy_phap"];
    h.the(
        "div",
        &[
            ("class", "pt-nien pt-pt"),
            ("role", "list"),
            ("aria-label", "Phi tinh chín cung"),
        ],
        |h| {
            for g in NIEN_LAYOUT {
                let Some(x) = ds(r, "cung").iter().find(|x| s(x, "cung") == g) else {
                    continue;
                };
                o_phi_tinh(h, x, g, v, tp);
            }
        },
    );
    h.the("p", &[("class", "pt-legend pt-pt-leg")], |h| {
        for (lop, a, b_) in [
            ("s", "trái", " sơn tinh"),
            ("h", "phải", " hướng tinh"),
            ("m", "giữa", " vận bàn"),
        ] {
            h.the("span", &[], |h| {
                h.the_chu("i", &[("class", lop)], a);
                h.chu(b_);
            });
        }
        h.the("span", &[], |h| {
            h.the_chu("i", &[("class", "vuong")], &v.to_string());
            h.chu(&format!(" sao vượng vận {v}"));
        });
    });
    thuy_phap(h, tp, kq.vao.nam_xem);
    if let Some(y) = kq.nam_xem() {
        sao_thang(h, &r["luu_nien"]["thang"], y);
    }
    cach_cuc(h, r);
    h.the("details", &[("class", "pt-more")], |h| {
        h.the_chu("summary", &[], "Cách đọc bàn");
        let doan = |h: &mut Html, dau: &str, chu: &str| {
            h.the("p", &[], |h| {
                h.the_chu("b", &[], dau);
                super::quet::quet(h, chu);
            });
        };
        doan(h, "Số to giữa ô.", " Vận bàn: số của vận lúc xây đặt vào ô giữa rồi đi ra tám phương.");
        doan(h, "Hai số nhỏ.", " Số ở ô sau lưng nhà và ô trước mặt nhà lại đặt vào giữa, mỗi số lập một bàn: bên trái là sơn tinh, bên phải là hướng tinh. Sách dẫn câu 山管人丁水管財: sơn lo người, nước lo của.");
        doan(
            h,
            &format!("Số {v} sáng lên."),
            &format!(" Đó là sao vượng của vận {v}, lúc nhà xây. Sách muốn sao này của bàn sơn ở sau lưng nhà, của bàn hướng ở trước mặt nhà."),
        );
    });
    ghi_chu(h, ds(r, "ghi_chu"));
}

/// Các cách cục của bàn (hợp thập, tam ban, đả kiếp...) theo nhóm tốt / kỵ / ghi lại.
fn cach_cuc(h: &mut Html, r: &Value) {
    for (k, t) in [
        ("tot", "Sách nói tốt"),
        ("ky", "Sách nói kỵ"),
        ("ghi", "Ghi lại để biết"),
    ] {
        let xs: Vec<&Value> = ds(r, "cach").iter().filter(|x| s(x, "loai") == k).collect();
        if xs.is_empty() {
            continue;
        }
        let lop = format!("pt-pt-g {k}");
        h.the("div", &[("class", &lop)], |h| {
            h.the_chu("h4", &[], t);
            h.the("ul", &[], |h| {
                for x in xs {
                    h.the("li", &[], |h| {
                        h.the("details", &[("class", "pt-row")], |h| {
                            h.the("summary", &[], |h| {
                                h.the_chu("b", &[], s(x, "ten"));
                            });
                            doan_quet(h, "p", "", s(x, "giai"));
                            h.the("small", &[("class", "pt-src")], |h| {
                                han(h, s(x, "han"));
                                let nguon = if s(x, "nguon_vi").is_empty() {
                                    "Thẩm Thị Huyền Không Học"
                                } else {
                                    s(x, "nguon_vi")
                                };
                                h.chu(&format!(
                                    " ({nguon}, quyển {}, {})",
                                    n(x, "quyen"),
                                    s(x, "muc")
                                ));
                            });
                        });
                    });
                }
            });
        });
    }
}

fn o_phi_tinh(h: &mut Html, x: &Value, g: &str, vuong: i64, tp: &Value) {
    let la = s(x, "la");
    let nhan_ = match la {
        "son" => "Sau lưng",
        "huong" => "Trước mặt",
        _ if g == "中" => "Giữa",
        _ => s(x, "phuong"),
    };
    let nuoc = g != "中" && s(&tp["nuoc"], "cung") == g;
    let cao = g != "中" && s(&tp["cao"], "cung") == g;
    let mut lop = "pt-cung pt-pt-c".to_owned();
    if g == "中" {
        lop.push_str(" mid");
    }
    if !la.is_empty() {
        let _ = write!(lop, " la-{la}");
    }
    let mut aria = format!(
        "{nhan_}: sơn {}, hướng {}, vận {}",
        n(x, "son"),
        n(x, "huong"),
        n(x, "van")
    );
    if nuoc {
        aria.push_str(", hợp nước");
    }
    if cao {
        aria.push_str(", hợp đất cao");
    }
    h.the(
        "div",
        &[("class", &lop), ("role", "listitem"), ("aria-label", &aria)],
        |h| {
            h.the_chu("span", &[("class", "pt-cung-p")], nhan_);
            if nuoc || cao {
                let (lop_mk, tieu, ky_hieu) = if nuoc {
                    ("pt-tp-mk nuoc", "Hợp nước", "≈")
                } else {
                    ("pt-tp-mk cao", "Hợp đất cao", "▲")
                };
                h.the_chu(
                    "span",
                    &[("class", lop_mk), ("aria-hidden", "true"), ("title", tieu)],
                    ky_hieu,
                );
            }
            h.the("span", &[("class", "pt-pt-sh")], |h| {
                for (k, chu, ten) in [("son", "s", "Sơn tinh"), ("huong", "h", "Hướng tinh")] {
                    let mut lop = format!("pt-pt-n {chu}");
                    if n(x, k) == vuong {
                        lop.push_str(" vuong");
                    }
                    h.the("span", &[("class", &lop)], |h| {
                        thuat(h, ten, &n(x, k).to_string());
                    });
                }
            });
            h.the_chu("b", &[], &n(x, "van").to_string());
        },
    );
}

fn thuy_phap(h: &mut Html, tp: &Value, nam_xem: Option<i64>) {
    if !tp.is_object() {
        return;
    }
    let o = |x: &Value| {
        if b(x, "giua") {
            "giữa nhà".to_owned()
        } else {
            s(x, "phuong").to_owned()
        }
    };
    h.the("section", &[("class", "pt-lc pt-tp")], |h| {
        h.the_chu(
            "h4",
            &[],
            &format!("Vận {}: nước ở đâu, đất cao ở đâu", n(tp, "van")),
        );
        h.the("p", &[("class", "pt-lc-row")], |h| {
            let nuoc_td = b(tp, "nuoc_tuong_dac");
            let lop = if nuoc_td {
                "pt-lc-b linh hop"
            } else {
                "pt-lc-b linh"
            };
            h.the("span", &[("class", lop)], |h| {
                h.the_chu("small", &[], "≈ Hợp nước, chỗ thấp");
                h.the_chu("b", &[], &o(&tp["nuoc"]));
                let t = if nuoc_td {
                    "trùng linh thần".to_owned()
                } else {
                    format!("linh thần ở {}", s(&tp["linh"], "phuong"))
                };
                h.the_chu("small", &[], &t);
            });
            let cao_td = b(tp, "cao_tuong_dac");
            let lop = if cao_td {
                "pt-lc-b chinh hop"
            } else {
                "pt-lc-b chinh"
            };
            h.the("span", &[("class", lop)], |h| {
                h.the_chu("small", &[], "▲ Hợp đất cao, nhà đặc");
                h.the_chu("b", &[], &o(&tp["cao"]));
                let t = if cao_td {
                    "trùng chính thần".to_owned()
                } else {
                    format!("chính thần ở {}", s(&tp["chinh"], "phuong"))
                };
                h.the_chu("small", &[], &t);
            });
        });
        let t = if s(tp, "theo") == "nam_xem" {
            format!(
                "Tính theo vận của năm {}. Có nước hay nhà cao thật ở phía đó mới tính.",
                nam_xem.unwrap_or_default()
            )
        } else {
            "Tính theo vận lúc xây. Có nước hay nhà cao thật ở phía đó mới tính.".to_owned()
        };
        goi_y(h, &t);
    });
}

fn ngay_ngan(x: &str) -> String {
    match (x.get(8..10), x.get(5..7)) {
        (Some(d), Some(m)) => format!("{d}/{m}"),
        _ => String::new(),
    }
}

fn sao_thang(h: &mut Html, st: &Value, y: i64) {
    h.the("section", &[("class", "pt-thang-box")], |h| {
        h.the("h4", &[], |h| {
            thuat(h, "Sao tháng", "Sao tháng");
            h.chu(&format!(" năm {y}"));
        });
        if st.is_object() {
            let tiet = &st["tiet"];
            let mut t = format!("Tháng {}", n(st, "thang"));
            if !s(tiet, "tu").is_empty() {
                let _ = write!(t,
                    " ({} đến {})",
                    ngay_ngan(s(tiet, "tu")),
                    ngay_ngan(s(tiet, "den"))
                );
            }
            t.push_str(": ");
            let nh = s(st, "ngu_hoang");
            if nh == "中" {
                t.push_str("Ngũ Hoàng vào giữa, cả tháng không nên động thổ.");
            } else {
                let p = ds(st, "cung")
                    .iter()
                    .find(|c| s(c, "cung") == nh)
                    .map_or("", |c| s(c, "phuong"));
                let _ = write!(t, "sao {} vào giữa, Ngũ Hoàng ở phía {p}.", s(st, "sao"));
            }
            h.the_chu("p", &[("class", "pt-sub")], &t);
        } else {
            goi_y(h, "Chọn tháng để xem phía nào nên tránh động thổ. Tháng 1 bắt đầu từ Lập Xuân (khoảng 4/2).");
        }
    });
}

// ---------- Bước 5: tổng hợp ----------

/// Lời của một mục, dùng chung cho trang, tệp .md và bản in.
pub(super) struct LoiMuc {
    /// Phần trước tên sao (`Cửa chính ở Nam: `), rỗng khi không phải mục sao.
    pub(super) dau: String,
    /// Tên sao (mục sao).
    pub(super) sao: String,
    /// Cả dòng.
    pub(super) tieu_de: String,
    /// Lời giải.
    pub(super) vi_sao: String,
    /// Ngũ hành.
    pub(super) ngu_hanh: String,
    /// Câu chữ Hán.
    pub(super) han: String,
}

fn cho_vi(cho: &str) -> &'static str {
    match cho {
        "cua" => "Cửa chính",
        "toa" => "Lưng nhà",
        "bep" => "Bếp",
        "phong" => "Phòng ngủ",
        _ => "",
    }
}

pub(super) fn loi_muc(m: &Value, r: &Value) -> LoiMuc {
    if s(m, "nhom") != "sao" {
        return LoiMuc {
            dau: String::new(),
            sao: String::new(),
            tieu_de: s(m, "ten").to_owned(),
            vi_sao: s(m, "dich").to_owned(),
            ngu_hanh: String::new(),
            han: s(m, "han").to_owned(),
        };
    }
    let sao = &m["sao"];
    let tot = b(sao, "tot");
    let ai = if s(m, "vai") == "nguoi_2" {
        " (người thứ hai)"
    } else {
        ""
    };
    let ch = s(m, "cho");
    let cho = if s(r, "lay") == "ban_cong" && ch == "cua" {
        "Ban công"
    } else {
        cho_vi(ch)
    };
    let vi_sao = match (ch, tot) {
        ("bep", true) => "Sách dặn bếp đặt ở phương sao xấu để đè cái xấu; đây là phương sao tốt.",
        ("bep", false) => "Bếp ở phương sao xấu, đúng lời sách dặn.",
        ("toa", _) => "Sách xét theo cửa và hướng nhà, không xét riêng lưng nhà. Ghi lại để biết.",
        (_, true) => "Phương sao tốt: sách dặn đặt cửa và chỗ ở.",
        (_, false) => "Phương sao xấu: sách dặn dùng làm chỗ phụ.",
    };
    let ket = s(&m["ngu_hanh"], "ket");
    let ngu_hanh = if ket.is_empty() {
        String::new()
    } else {
        format!(
            "Ngũ hành: sao {} vào phương {}, {}.",
            hanh_vi(s(sao, "hanh")),
            hanh_vi(cung_hanh(s(m, "cung"))),
            ket_vi(ket)
        )
    };
    let dau = format!("{cho}{ai} ở {}: ", s(m, "phuong"));
    LoiMuc {
        tieu_de: format!("{dau}{}", s(sao, "vi")),
        dau,
        sao: s(sao, "vi").to_owned(),
        vi_sao: vi_sao.to_owned(),
        ngu_hanh,
        han: String::new(),
    }
}

/// Cách sửa và câu bồi bổ đi kèm một điều của căn nhà (máy chủ trả `khop`: điều nào làm cách sửa
/// hiện ra).
pub(super) struct CachSua<'v> {
    pub(super) sua: Vec<&'v Value>,
    pub(super) boi: Vec<&'v Value>,
}

fn co_chuoi(v: &Value, x: &str) -> bool {
    v.as_array()
        .is_some_and(|a| a.iter().any(|y| y.as_str() == Some(x)))
}

pub(super) fn cach_sua_cua<'v>(r: &'v Value, m: &Value) -> CachSua<'v> {
    let nhom = s(m, "nhom");
    let cho = s(m, "cho");
    let ma = match nhom {
        "trach" => Some("cua"),
        "sao" => match cho {
            "cua" => Some("cua"),
            "phong" => Some("o"),
            "toa" => Some("cao"),
            _ => None,
        },
        _ => None,
    };
    let id = s(m, "id");
    let sua = ds(r, "cai_tao")
        .iter()
        .filter(|c| {
            let k = &c["khop"];
            if nhom == "vo_chong" {
                return co_chuoi(&c["vi_sao"], "khac_nhom");
            }
            if nhom == "sao" && cho == "bep" {
                return s(m, "loai") == "ky" && co_chuoi(&c["vi_sao"], "bep_tot");
            }
            if let Some(ma) = ma {
                let sao_xau = !m["sao"].is_object() || !b(&m["sao"], "tot");
                return sao_xau && co_chuoi(&k["sao_xau"], ma);
            }
            !id.is_empty() && co_chuoi(&k[nhom], id)
        })
        .collect();
    let boi = if id.is_empty() {
        Vec::new()
    } else {
        ds(r, "boi_mach")
            .iter()
            .filter(|bm| co_chuoi(&bm[nhom], id))
            .collect()
    };
    CachSua { sua, boi }
}

fn mot_cach_sua(h: &mut Html, c: &Value) {
    let tran = s(c, "loai") == "tran";
    let lop = if tran { "pt-fixb tran" } else { "pt-fixb" };
    h.the("div", &[("class", lop)], |h| {
        h.the_chu(
            "small",
            &[("class", "pt-fixb-k")],
            if tran {
                "Vật trấn trong sách"
            } else {
                "Cách sửa trong sách"
            },
        );
        h.the_chu("b", &[], s(c, "ten"));
        doan_quet(h, "p", "", s(c, "dich"));
        nha_nay(h, c);
        let vi: Vec<&str> = ds(c, "vi_sao")
            .iter()
            .filter_map(Value::as_str)
            .map(vi_sao)
            .collect();
        h.the_chu(
            "small",
            &[("class", "pt-why")],
            &format!("Vì: {}", vi.join(", ")),
        );
        h.the("small", &[], |h| han(h, s(c, "han")));
        h.the_chu(
            "small",
            &[("class", "pt-mo")],
            &format!(
                "Dương Trạch Thập Thư, quyển {}, {}",
                n(c, "quyen"),
                s(c, "muc_sach")
            ),
        );
    });
}

fn nha_nay(h: &mut Html, c: &Value) {
    if !s(c, "nay").is_empty() {
        h.the("p", &[("class", "pt-nay")], |h| {
            h.the_chu("em", &[], "Nhà ngày nay: ");
            h.chu(s(c, "nay"));
        });
    }
}

fn mot_boi(h: &mut Html, m: &Value) {
    h.the("div", &[("class", "pt-fixb boi")], |h| {
        h.the_chu(
            "small",
            &[("class", "pt-fixb-k")],
            "Bồi bổ thế đất theo sách",
        );
        h.the_chu("b", &[], s(m, "ten"));
        doan_quet(h, "p", "", s(m, "dich"));
        nha_nay(h, m);
        h.the("small", &[], |h| han(h, s(m, "han")));
        let mut nguon = super::trang::nguon_boi(m);
        if s(m, "goc") == "am" {
            nguon.push_str(" · sách nói về mộ phần, chỉ lấy nguyên lý");
        }
        h.the_chu("small", &[("class", "pt-mo")], &nguon);
    });
}

/// Một điều của căn nhà: một dòng; chạm thì hiện lời sách và cách sửa của chính điều đó.
fn mot_muc(h: &mut Html, m: &Value, r: &Value, fx: &CachSua<'_>, id: &str) {
    let t = loi_muc(m, r);
    let so_sua = fx.sua.len() + fx.boi.len();
    let lop = format!("pt-muc {}", s(m, "loai"));
    h.the("li", &[("class", &lop)], |h| {
        h.the("details", &[("class", "pt-row"), ("id", id)], |h| {
            h.the("summary", &[], |h| {
                h.the("b", &[], |h| {
                    if t.sao.is_empty() {
                        h.chu(&t.tieu_de);
                    } else {
                        h.chu(&t.dau);
                        h.chu(&t.sao);
                    }
                });
                if so_sua > 0 {
                    let tag = if s(m, "loai") == "ky" {
                        "có cách sửa"
                    } else {
                        "có lưu ý"
                    };
                    h.the_chu("span", &[("class", "pt-tag")], tag);
                }
            });
            // Nút tra nghĩa của sao nằm ngoài <summary>: nút lồng trong nút thì bàn phím và trình đọc màn hình lẫn.
            if !t.sao.is_empty() {
                h.the("small", &[], |h| {
                    h.chu("Nghĩa của sao: ");
                    thuat(h, sao_tu_dien(&t.sao), &t.sao);
                });
            }
            doan_quet(h, "small", "", &t.vi_sao);
            if !t.ngu_hanh.is_empty() {
                h.the_chu("small", &[], &t.ngu_hanh);
            }
            if !t.han.is_empty() {
                h.the("small", &[], |h| han(h, &t.han));
            }
            for c in &fx.sua {
                mot_cach_sua(h, c);
            }
            for x in &fx.boi {
                mot_boi(h, x);
            }
        });
    });
}

fn dc_vi(la: &str) -> &'static str {
    if la == "ban_cong" {
        "Ban công"
    } else {
        "Cửa căn hộ"
    }
}

fn doi_chieu(h: &mut Html, r: &Value) {
    let bc = &r["doi_chieu"];
    if !bc.is_object() {
        return;
    }
    let la = dc_vi(s(bc, "la"));
    h.the("section", &[("class", "pt-sum-g bc")], |h| {
        h.the_chu(
            "h3",
            &[("class", "pt-h3")],
            &format!("Nếu lấy {} làm hướng", la.to_lowercase()),
        );
        h.the("p", &[], |h| {
            super::quet::quet(
                h,
                &format!("{}. {la} ở {}, rơi vào sao ", s(bc, "goi"), s(bc, "phuong")),
            );
            sao_nhan(h, &bc["sao"]);
            h.chu(" của chủ nhà.");
        });
        goi_y(h, s(bc, "ghi"));
    });
}

fn tuc_le(h: &mut Html, r: &Value) {
    let t = &r["tuc_le"];
    h.the("div", &[("class", "pt-tuc")], |h| {
        h.the("p", &[("class", "pt-hint")], |h| {
            h.the_chu("span", &[("class", "pt-tag tuc")], s(t, "nhan"));
            h.chu(" Những cách dưới đây người ta hay làm, nhưng các sách QMystic đã đọc không dặn. Ghi lại để biết, không phải lời sách.");
        });
        h.the("ul", &[("class", "pt-fix pt-tuc-l")], |h| {
            for x in ds(t, "muc") {
                let vs: Vec<&str> = ds(x, "vi_sao")
                    .iter()
                    .filter_map(Value::as_str)
                    .map(vi_sao)
                    .collect();
                h.the("li", &[], |h| {
                    h.the("details", &[("class", "pt-row")], |h| {
                        h.the("summary", &[], |h| {
                            h.the("b", &[], |h| {
                                h.chu(s(x, "ten"));
                                h.chu(" ");
                                han(h, s(x, "han"));
                            });
                            if !vs.is_empty() {
                                h.the_chu("span", &[("class", "pt-tag")], "liên quan");
                            }
                        });
                        if !vs.is_empty() {
                            h.the_chu(
                                "small",
                                &[("class", "pt-why")],
                                &format!("Hay dùng khi: {}", vs.join(", ")),
                            );
                        }
                        h.the_chu("p", &[], s(x, "tuc"));
                        if !s(x, "goi_y").is_empty() {
                            h.the("p", &[("class", "pt-nay")], |h| {
                                h.the_chu("em", &[], "Theo cung mệnh: ");
                                h.chu(s(x, "goi_y"));
                            });
                        }
                        h.the("small", &[], |h| {
                            h.the_chu("em", &[], "Sách: ");
                            h.chu(s(x, "sach"));
                        });
                        h.the("small", &[], |h| {
                            h.the_chu("em", &[], "Lưu ý: ");
                            h.chu(s(x, "luu_y"));
                        });
                    });
                });
            }
        });
    });
}

type Tam<'f> = (
    &'static str,
    &'static str,
    Option<i64>,
    &'f dyn Fn(&mut Html),
);

/// Thanh chọn tấm trong đoạn kết quả; `dau` là tấm mở sẵn.
fn cac_tam(h: &mut Html, nhan_: &str, dau: &str, tam: &[Tam<'_>]) {
    h.the("div", &[("class", "pt-tabs")], |h| {
        h.the(
            "div",
            &[
                ("class", "sub"),
                ("role", "group"),
                ("aria-label", nhan_),
                ("hidden", "hidden"),
            ],
            |h| {
                for (k, ten, dem, _) in tam {
                    let bam = if *k == dau { "true" } else { "false" };
                    h.the(
                        "button",
                        &[("type", "button"), ("data-k", k), ("aria-pressed", bam)],
                        |h| {
                            h.chu(ten);
                            if let Some(d) = dem.filter(|d| *d > 0) {
                                h.the_chu("span", &[("class", "pt-dem")], &d.to_string());
                            }
                        },
                    );
                }
            },
        );
        for (k, ten, _, than) in tam {
            h.the("div", &[("class", "pt-tam"), ("data-tam", k)], |h| {
                h.the_chu("h3", &[("class", "pt-ph")], ten);
                than(h);
            });
        }
    });
}

/// Danh sách điều của một nhóm (`ky`, `hop`, `ghi`); ghi lại cách sửa đã gắn vào một điều.
fn ds_muc(r: &Value, k: &str, i: usize, dung: &mut Vec<String>) -> String {
    let mut v = Html::new();
    v.the("ul", &[("class", "pt-muc-l")], |v| {
        let ms = ds(r, "muc").iter().filter(|m| s(m, "loai") == k);
        for (j, m) in ms.enumerate() {
            let fx = cach_sua_cua(r, m);
            dung.extend(fx.sua.iter().map(|c| s(c, "id").to_owned()));
            dung.extend(fx.boi.iter().map(|x| format!("b:{}", s(x, "id"))));
            mot_muc(v, m, r, &fx, &id_dong(i, k, j));
        }
    });
    v.xong()
}

fn to_ket_qua(h: &mut Html, r: &Value, i: usize) {
    let mut dung: Vec<String> = Vec::new();
    let ky = ds_muc(r, "ky", i, &mut dung);
    let hop = ds_muc(r, "hop", i, &mut dung);
    let ghi = ds_muc(r, "ghi", i, &mut dung);
    let le_sua: Vec<&Value> = ds(r, "cai_tao")
        .iter()
        .filter(|c| !dung.iter().any(|d| d == s(c, "id")))
        .collect();
    let le_boi: Vec<&Value> = ds(r, "boi_mach")
        .iter()
        .filter(|x| !dung.iter().any(|d| *d == format!("b:{}", s(x, "id"))))
        .collect();
    let dem = &r["dem"];
    let (n_ky, n_hop, n_ghi) = (n(dem, "ky"), n(dem, "hop"), n(dem, "ghi"));
    if n_ky == 0 && n_hop == 0 {
        goi_y(
            h,
            "Chưa có gì để tổng hợp. Chọn cửa, bếp, phòng hoặc bấm vài điều ở bước 3.",
        );
    }
    let tam_ky = |h: &mut Html| {
        if n_ky > 0 {
            h.chen_html_khong_thoat(&ky);
        } else {
            goi_y(h, "Không có điều nào sách nói kỵ.");
        }
        if !le_sua.is_empty() || !le_boi.is_empty() {
            h.the("section", &[("class", "pt-sum-g sua")], |h| {
                h.the_chu("h3", &[("class", "pt-h3")], "Cách sửa chung");
                for c in &le_sua {
                    mot_cach_sua(h, c);
                }
                for x in &le_boi {
                    mot_boi(h, x);
                }
            });
        }
    };
    let tam_hop = |h: &mut Html| {
        if n_hop > 0 {
            h.chen_html_khong_thoat(&hop);
        } else {
            goi_y(h, "Chưa có điều nào sách nói hợp.");
        }
    };
    let tam_ghi = |h: &mut Html| {
        h.chen_html_khong_thoat(&ghi);
        doi_chieu(h, r);
    };
    let tam_tuc = |h: &mut Html| tuc_le(h, r);
    let mut tam: Vec<Tam<'_>> = vec![
        ("ky", "Cần sửa", Some(n_ky), &tam_ky),
        ("hop", "Hợp", Some(n_hop), &tam_hop),
    ];
    if n_ghi > 0 || r["doi_chieu"].is_object() {
        tam.push(("ghi", "Ghi lại", Some(n_ghi), &tam_ghi));
    }
    if !ds(&r["tuc_le"], "muc").is_empty() {
        tam.push(("tuc", "Tục lệ", None, &tam_tuc));
    }
    cac_tam(h, "Nhóm kết quả", if n_ky > 0 { "ky" } else { "hop" }, &tam);
}

fn sao_so(h: &mut Html, r: &Value, cho: &str) {
    let m = ds(r, "muc").iter().find(|x| {
        s(x, "nhom") == "sao"
            && s(x, "cho") == cho
            && (if s(x, "vai").is_empty() {
                "chu"
            } else {
                s(x, "vai")
            }) == "chu"
    });
    match m {
        Some(m) => {
            let lop = match s(m, "loai") {
                "hop" => "pt-star tot",
                "ky" => "pt-star xau",
                _ => "pt-star ghi",
            };
            h.the_chu(
                "span",
                &[("class", lop)],
                &format!("{} · {}", s(m, "phuong"), s(&m["sao"], "vi")),
            );
        }
        None => {
            h.the_chu("span", &[("class", "pt-mo")], "chưa chọn");
        }
    }
}

fn so_can(h: &mut Html, res: &[Value]) {
    type Dong<'a> = (&'a str, Box<dyn Fn(&mut Html, &Value) + 'a>);
    let mut dong: Vec<Dong<'_>> = vec![
        (
            "Hướng nhà",
            Box::new(|h, r| {
                h.chu(s(&r["toa_huong"], "goi"));
            }),
        ),
        ("Cửa chính", Box::new(|h, r| sao_so(h, r, "cua"))),
        ("Lưng nhà", Box::new(|h, r| sao_so(h, r, "toa"))),
        ("Bếp", Box::new(|h, r| sao_so(h, r, "bep"))),
        ("Phòng ngủ", Box::new(|h, r| sao_so(h, r, "phong"))),
    ];
    if res.iter().any(|r| r["doi_chieu"].is_object()) {
        dong.push((
            "Hướng đối chiếu",
            Box::new(|h, r| {
                let dc = &r["doi_chieu"];
                if dc.is_object() {
                    let lop = if b(&dc["sao"], "tot") {
                        "pt-star tot"
                    } else {
                        "pt-star xau"
                    };
                    h.the_chu(
                        "span",
                        &[("class", lop)],
                        &format!(
                            "{} {} · {}",
                            dc_vi(s(dc, "la")),
                            s(dc, "phuong"),
                            s(&dc["sao"], "vi")
                        ),
                    );
                } else {
                    h.the_chu("span", &[("class", "pt-mo")], "chưa đo");
                }
            }),
        ));
    }
    dong.push((
        "Điều sách nói hợp",
        Box::new(|h, r| {
            h.the_chu(
                "b",
                &[("class", "pt-n-hop")],
                &n(&r["dem"], "hop").to_string(),
            );
        }),
    ));
    dong.push((
        "Điều sách nói kỵ",
        Box::new(|h, r| {
            h.the_chu(
                "b",
                &[("class", "pt-n-ky")],
                &n(&r["dem"], "ky").to_string(),
            );
        }),
    ));
    dong.push((
        "Cách sửa có sách",
        Box::new(|h, r| {
            h.chu(&ds(r, "cai_tao").len().to_string());
        }),
    ));
    h.the("div", &[("class", "pt-cmp-w")], |h| {
        h.the("table", &[("class", "pt-cmp")], |h| {
            h.the("thead", &[], |h| {
                h.the("tr", &[], |h| {
                    h.the("th", &[], |_| {});
                    for i in 0..res.len() {
                        h.the_chu("th", &[("scope", "col")], &format!("Căn {}", i + 1));
                    }
                });
            });
            h.the("tbody", &[], |h| {
                for (t, ve) in &dong {
                    h.the("tr", &[], |h| {
                        h.the_chu("th", &[("scope", "row")], t);
                        for r in res {
                            h.the("td", &[], |h| ve(h, r));
                        }
                    });
                }
            });
        });
    });
}

fn buoc5(h: &mut Html, kq: &KetQua<'_>) {
    if kq.chu().is_none() {
        return goi_y(h, "Cần năm sinh của chủ nhà ở bước 1.");
    }
    let res = match &kq.xem {
        None => return goi_y(h, "Cần năm sinh của chủ nhà ở bước 1."),
        Some(Err(e)) => return bao_loi(h, e),
        Some(Ok(r)) => r,
    };
    if res.len() > 1 {
        so_can(h, res);
    }
    for (i, r) in res.iter().enumerate() {
        if res.len() == 1 {
            h.the("div", &[("class", "pt-sum")], |h| to_ket_qua(h, r, i));
        } else {
            let mut tt: Vec<ThuocTinh<'_>> = vec![("class", "pt-more pt-sum")];
            if i == kq.vao.dang {
                tt.push(("open", "open"));
            }
            h.the("details", &tt, |h| {
                h.the_chu(
                    "summary",
                    &[],
                    &format!("Chi tiết căn {}: {}", i + 1, s(&r["toa_huong"], "goi")),
                );
                to_ket_qua(h, r, i);
            });
        }
    }
    if let Some(r) = res.first() {
        ghi_chu(h, ds(r, "ghi_chu"));
    }
    h.the("div", &[("class", "pt-save")], |h| {
        h.the_chu(
            "button",
            &[("type", "button"), ("class", "pt-nut"), ("data-pt", "md")],
            "Tải file .md",
        );
        h.the_chu(
            "button",
            &[
                ("type", "button"),
                ("class", "pt-nut nhe"),
                ("data-pt", "in"),
            ],
            "In hoặc lưu PDF",
        );
        h.the("small", &[("class", "pt-hint"), ("role", "status")], |_| {});
    });
    let khoi = xuat::khoi(kq);
    h.the("template", &[("class", "pt-md")], |h| {
        h.chu(&xuat::markdown(&khoi));
    });
    h.the("template", &[("class", "pt-in-t")], |h| {
        xuat::ban_in(h, &khoi);
    });
}
