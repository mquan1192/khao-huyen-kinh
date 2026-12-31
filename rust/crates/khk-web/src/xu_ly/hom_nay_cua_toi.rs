//! Hôm nay của tôi: trang `/hom-nay-cua-toi` (giống nhau với mọi người xem) và phần riêng
//! `GET /api/hom-nay-cua-toi` của người đang đăng nhập. Chỉ có khi máy chủ khai báo đăng nhập.
//!
//! Phần riêng là HTML đã dựng (`?gon=1`: một dòng cho Trang chủ), luôn `no-store`. Xung, hợp tính bằng
//! [`xem_ngay`] như trang Chọn ngày; đại hạn, Thái Tuế bằng Tử Vi; việc cần nhắc bằng Nhắc ngày.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::response::Response;
use khk_giao_dien::BoiCanh;
use khk_giao_dien::hom_nay_cua_toi::{
    self as trang, Han, LoaiViec, Nguoi, QuanHe, Rieng, SAP_TOI, SO_NGAY, Viec,
};
use khk_giao_dien::la_so::Nhap;
use khk_lich::am_lich::{LunarDate, lunar_to_solar, solar_to_lunar};
use khk_lich::thoi_gian::{Moc, Ngay};
use khk_tri_thuc::nhac_ngay::Loai;
use serde_json::{Value, json};

use super::giao_dien::hop_nhac;
use super::{GioiHanLoai, May, US_PER_HOUR, YeuCau, chan, log, qs_dau};
use crate::api::Loi;
use crate::cau_hinh::DangNhap;
use crate::ghep::xem_ngay::{self, MAX_PEOPLE};
use crate::ghep::{Chay, chuoi, lich_thang};
use crate::so::{So, doc_o};
use crate::tai_san::BangTaiSan;

/// Đường dẫn của phần riêng.
pub(super) const DUONG_DAN: &str = "/api/hom-nay-cua-toi";

fn iso(d: Ngay) -> String {
    format!("{:04}-{:02}-{:02}", d.nam, d.thang, d.ngay)
}

/// `so` ngày từ `tu`, lấy từ lịch tháng (có bộ nhớ chung).
fn cac_ngay(may: &May, tu: Ngay, so: usize) -> Result<Vec<trang::Ngay>, Loi> {
    (0i64..)
        .take(so)
        .map(|i| {
            let d = tu.cong(i);
            let nho = &may.ghep.lich_thang;
            let thang = lich_thang::thang(i64::from(d.nam), i64::from(d.thang), Chay, nho)?;
            let ngay = iso(d);
            let lich = thang["days"]
                .as_array()
                .and_then(|ds| ds.iter().find(|x| x["date"] == ngay.as_str()))
                .cloned()
                .ok_or(Loi::NoiBo("KeyError"))?;
            let chi: String = chuoi(&lich["ganzhi"]["day"]["han"])
                .chars()
                .skip(1)
                .collect();
            Ok(trang::Ngay {
                chi: xem_ngay::chi_idx(&chi),
                gio: xem_ngay::gio_trong_ngay(&chi),
                lich,
            })
        })
        .collect()
}

/// Năm sinh (can chi, âm lịch) và quan hệ với từng ngày.
#[derive(Debug, Clone)]
struct TheoTuoi {
    tuoi: String,
    chi: usize,
    nam_am: i64,
    kq: Vec<QuanHe>,
}

/// Quan hệ của người tên `ten` trong một ngày của [`xem_ngay::build`].
fn quan_he(ngay: &Value, ten: &str) -> QuanHe {
    let tim = |k: &str| {
        ngay[k]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["person"] == ten))
            .map(|x| chuoi(&x["relation"]).to_owned())
    };
    match (tim("conflicts").as_deref(), tim("supports").as_deref()) {
        (Some("天剋地衝"), _) => QuanHe::XungNang,
        (Some(_), _) => QuanHe::Xung,
        (None, Some("六合")) => QuanHe::LucHop,
        (None, Some(_)) => QuanHe::TamHop,
        (None, None) => QuanHe::Khong,
    }
}

fn nhom(sinh: &[Ngay], tu: Ngay, so: usize) -> Result<Vec<TheoTuoi>, Loi> {
    let den = tu.cong(i64::try_from(so).unwrap_or(1) - 1);
    let nguoi: Vec<Value> = sinh
        .iter()
        .enumerate()
        .map(|(i, d)| json!({"name": format!("n{i}"), "birth_date": iso(*d)}))
        .collect();
    let r = xem_ngay::build(
        // Phép tính cần tên một việc; quan hệ với tuổi không phụ thuộc việc nào.
        &json!({"action": "出行", "start_date": iso(tu), "end_date": iso(den), "people": nguoi}),
        Chay,
    )?;
    let ngay = r["days"].as_array().ok_or(Loi::NoiBo("KeyError"))?;
    if ngay.len() != so {
        return Err(Loi::NoiBo("ValueError"));
    }
    r["people"]
        .as_array()
        .ok_or(Loi::NoiBo("KeyError"))?
        .iter()
        .map(|p| {
            // Xung, hợp tính theo trụ năm (đổi ở Lập Xuân); vị trí trên vòng theo cùng trụ ấy.
            let chi: String = chuoi(&p["year_ganzhi"]).chars().skip(1).collect();
            Ok(TheoTuoi {
                tuoi: chuoi(&p["year_ganzhi_vi"]).to_owned(),
                chi: xem_ngay::chi_idx(&chi),
                nam_am: p["lunar_birth_year"]
                    .as_i64()
                    .ok_or(Loi::NoiBo("KeyError"))?,
                kq: ngay.iter().map(|n| quan_he(n, chuoi(&p["name"]))).collect(),
            })
        })
        .collect()
}

/// Tính một lượt cho mọi ngày sinh khác nhau; ngày sinh không tính được thì không có trong kết quả.
fn theo_ngay_sinh(mut sinh: Vec<Ngay>, tu: Ngay, so: usize) -> BTreeMap<(i32, u32, u32), TheoTuoi> {
    let khoa = |d: &Ngay| (d.nam, d.thang, d.ngay);
    sinh.sort_by_key(khoa);
    sinh.dedup();
    let mut ra = BTreeMap::new();
    for ds in sinh.chunks(MAX_PEOPLE) {
        if let Ok(kq) = nhom(ds, tu, so) {
            ra.extend(ds.iter().map(khoa).zip(kq));
            continue;
        }
        // Một người lỗi thì cả nhóm lỗi: tính lại từng người.
        for d in ds {
            match nhom(std::slice::from_ref(d), tu, so) {
                Ok(kq) => ra.extend(kq.into_iter().map(|k| (khoa(d), k))),
                // Không ghi ngày sinh vào log.
                Err(_) => log("ERROR hom-nay-cua-toi: một ngày sinh không tính được"),
            }
        }
    }
    ra
}

/// Đại hạn và Thái Tuế trong năm xem của `nhap`.
fn han(nhap: &Nhap) -> Option<Han> {
    let r = Chay.json("tu-vi", &nhap.tu_vi()).ok()?;
    let h = r.get("horoscope")?;
    let dh = &h["dai_han"];
    let cung = |v: &Value| Some(chuoi(v).to_owned()).filter(|x| !x.is_empty());
    Some(Han {
        dai_han: dh["age_start"]
            .as_i64()
            .zip(dh["age_end"].as_i64())
            .zip(cung(&dh["palace_vi"]))
            .map(|((a, b), c)| (a, b, c)),
        thai_tue: cung(&h["year_can_chi_vi"]).zip(cung(&h["luu_nien"]["thai_tue_palace_vi"])),
    })
}

/// Mùng 1 Tết của năm âm `nam`.
fn tet(nam: i64) -> Option<Ngay> {
    let (d, m, y) = lunar_to_solar(LunarDate {
        year: nam,
        month: 1,
        day: 1,
        is_leap: false,
    })
    .ok()?;
    Some(Ngay {
        nam: i32::try_from(y).ok()?,
        thang: u32::try_from(m).ok()?,
        ngay: u32::try_from(d).ok()?,
    })
}

/// Dữ liệu riêng đã tính.
#[derive(Debug)]
struct KetQua {
    ngay: Vec<trang::Ngay>,
    nguoi: Vec<Nguoi>,
    bo: usize,
    viec: Vec<Viec>,
    co_nhac: bool,
}

impl KetQua {
    fn rieng(&self) -> Rieng<'_> {
        Rieng {
            ngay: &self.ngay,
            nguoi: &self.nguoi,
            bo: self.bo,
            viec: &self.viec,
            co_nhac: self.co_nhac,
        }
    }
}

fn viec_can_nhac(so: &So, hom_nay: Ngay) -> Vec<Viec> {
    let het = hom_nay.cong(SAP_TOI);
    let Some(o) = so.o_nhac() else {
        return Vec::new();
    };
    hop_nhac::trong_so(o, hom_nay)
        .into_iter()
        .filter(|s| s.ngay <= het)
        .map(|s| Viec {
            ngay: iso(s.ngay),
            loai: if s.loai == Loai::NgayTot {
                LoaiViec::NgayTot(s.ten)
            } else {
                let nhuan = if s.am.is_leap { " nhuận" } else { "" };
                LoaiViec::Le {
                    ten: s.ten,
                    am: format!("{}/{}{nhuan}", s.am.day, s.am.month),
                    bai: s.bai,
                }
            },
        })
        .collect()
}

/// Phần cần tính.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ban {
    /// Cả trang.
    Du,
    /// Một dòng cho Trang chủ: chỉ hôm nay, không lập lá số.
    Gon,
}

fn tinh(may: &May, so: &So, hom_nay: Ngay, ban: Ban) -> Result<KetQua, Loi> {
    let so_ngay = if ban == Ban::Gon { 1 } else { SO_NGAY };
    let nam_am = solar_to_lunar(
        i64::from(hom_nay.ngay),
        i64::from(hom_nay.thang),
        i64::from(hom_nay.nam),
    )
    .map_err(|_| Loi::NoiBo("ValueError"))?
    .year;
    let nam_xem = i32::try_from(nam_am).map_err(|_| Loi::NoiBo("OverflowError"))?;
    let doc: Vec<_> = so
        .cac_la_so()
        .map(|(id, ten, o)| (id, ten, doc_o(o, nam_xem).ok()))
        .collect();
    let sinh = doc
        .iter()
        .filter_map(|(_, _, d)| Some(d.as_ref()?.sinh))
        .collect();
    let bang = theo_ngay_sinh(sinh, hom_nay, so_ngay);
    let tet = tet(nam_am + 1).filter(|t| *t <= hom_nay.cong(SAP_TOI));
    let mut viec = viec_can_nhac(so, hom_nay);
    let (mut nguoi, mut bo) = (Vec::new(), 0);
    for (id, ten, d) in &doc {
        let Some((d, t)) = d
            .as_ref()
            .and_then(|d| Some((d, bang.get(&(d.sinh.nam, d.sinh.thang, d.sinh.ngay))?)))
        else {
            bo += 1;
            continue;
        };
        let nhap = d.co_gio.as_ref().filter(|_| ban == Ban::Du);
        let nay = nhap.and_then(han);
        // Tuổi mụ thêm một vào mùng 1 Tết, nên đại hạn chỉ đổi vào ngày đó.
        if let (Some(tet), Some(n)) = (tet, nhap) {
            let mut sau = n.clone();
            sau.nam_xem += 1;
            let moi = han(&sau).and_then(|h| h.dai_han);
            if let Some(moi) =
                moi.filter(|m| nay.as_ref().and_then(|h| h.dai_han.as_ref()) != Some(m))
            {
                viec.push(Viec {
                    ngay: iso(tet),
                    loai: LoaiViec::DaiHan {
                        id: *id,
                        ten: (*ten).to_owned(),
                        han: moi,
                    },
                });
            }
        }
        nguoi.push(Nguoi {
            id: *id,
            ten: (*ten).to_owned(),
            tuoi: t.tuoi.clone(),
            chi: t.chi,
            tuoi_mu: nam_am - t.nam_am + 1,
            kq: t.kq.clone(),
            han: nay,
        });
    }
    viec.sort_by(|a, b| a.ngay.cmp(&b.ngay));
    Ok(KetQua {
        ngay: cac_ngay(may, hom_nay, so_ngay)?,
        nguoi,
        bo,
        viec,
        co_nhac: so.o_nhac().is_some(),
    })
}

impl YeuCau<'_> {
    /// Trang chung: lịch 14 ngày từ hôm nay, tải lại khi hết canh giờ hoặc sang ngày.
    pub(super) async fn trang_hom_nay_cua_toi(&self) -> Result<String, Loi> {
        let us = self.bay_gio() + 7 * US_PER_HOUR;
        let gio = Moc::tu_micro(us).gio();
        let trong_ngay = us.div_euclid(1_000_000).rem_euclid(86_400);
        // Canh giờ đổi ở giờ lẻ; 23 giờ thì chờ tới nửa đêm.
        let het = i64::from(gio.div_ceil(2) * 2 + 1).min(24) * 3600;
        let may = Arc::clone(&self.may_arc);
        let hom_nay = self.hom_nay();
        let ds = chan(move || cac_ngay(&may, hom_nay, SO_NGAY)).await?;
        Ok(trang::trang(&self.boi_canh(), &ds, gio, het - trong_ngay))
    }

    /// `GET /api/hom-nay-cua-toi`.
    pub(super) async fn hom_nay_cua_toi_get(&self, d: &DangNhap) -> Result<(u16, Response), Loi> {
        let sub = self.sub(d).await?;
        self.gioi_han(GioiHanLoai::PhepTinh)?;
        let ban = match qs_dau(&self.query, "gon") {
            Some(_) => Ban::Gon,
            None => Ban::Du,
        };
        let kho = Arc::clone(&d.so);
        let may = Arc::clone(&self.may_arc);
        let hom_nay = self.hom_nay();
        let goc = self.cfg().base_path.clone();
        let dang_nhap = self.kieu_dang_nhap();
        let html = self
            .tinh_gioi_han(move || {
                let kq = tinh(&may, &kho.doc(&sub)?, hom_nay, ban)?;
                let bc = BoiCanh::new(&goc, &BangTaiSan).voi_dang_nhap(dang_nhap);
                Ok(if ban == Ban::Gon {
                    trang::gon(&bc, &kq.rieng())
                } else {
                    trang::rieng(&bc, &kq.rieng())
                })
            })
            .await?;
        Ok(self.gui_doan_rieng(html))
    }
}
