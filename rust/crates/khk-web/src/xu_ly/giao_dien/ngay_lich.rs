//! Ba trang R4c của giao diện mới: Chọn ngày, Lịch, Văn khấn.
//!
//! - `GET /chon-ngay`: biểu mẫu (danh sách việc và vai lấy như `GET /api/trach-nhat/actions`,
//!   `GET /api/xem-ngay/roles`); kết quả ở `POST /phan/chon-ngay` (ngày sinh nằm trong thân yêu cầu), tính
//!   bằng cùng hàm với `POST /api/xem-ngay`.
//! - `GET /lich?thang=2027-01[&ngay=2027-01-15]`, `GET /lich?nam=2027`: dựng từ cùng dữ liệu với
//!   `POST /api/lich-thang`; không có dữ liệu cá nhân.
//! - `GET /van-khan[?bai=<mã>&ngay=<yyyy-mm-dd>&phat=0]`: như `POST /api/van-khan`.

use std::sync::Arc;

use khk_giao_dien::{BoiCanh, Man, chon_ngay, lich, man_cho, van_khan};
use khk_lich::thoi_gian::Ngay;
use serde_json::{Value, json};

use super::{BieuMau, Doan, Phan, YeuCau};
use crate::api::{self, ApiError, Loi};
use crate::ghep::{self, Chay, lich_thang, xem_ngay};
use crate::xu_ly::{GioiHanLoai, RELEASE, chan, qs_dau};

/// Các đoạn của ba trang.
pub(super) const PHAN: &[Phan] = &[Phan {
    ten: "chon-ngay",
    man: Man::ChonNgay,
    tinh: |f, bc, n| tinh_chon_ngay(f, bc, n).map(Doan::ok),
}];

/// Việc làm nhà: cần hướng lưng nhà.
const VIEC_NHA: [&str; 4] = ["興造動土", "修造動土", "移徙", "安牀"];
/// Số ngày tối đa của một khoảng (như `MAX_DAYS` của xem-ngay).
const VIEC_DAI_TOI_DA: usize = 40;

fn iso(n: Ngay) -> String {
    format!("{:04}-{:02}-{:02}", n.nam, n.thang, n.ngay)
}

fn truong<'f>(f: &'f BieuMau, ten: &str) -> &'f str {
    f.iter()
        .find(|(k, _)| k == ten)
        .map_or("", |(_, v)| v.trim())
}

fn nhieu<'f>(f: &'f BieuMau, ten: &str) -> Vec<&'f str> {
    f.iter()
        .filter(|(k, _)| k == ten)
        .map(|(_, v)| v.trim())
        .collect()
}

fn so_ngay_thang(nam: i32, thang: u32) -> u32 {
    match thang {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0 => 29,
        _ => 28,
    }
}

fn loi_nhap(ma: &str, thong_bao: &str) -> Loi {
    ApiError::new(422, ma, thong_bao).into()
}

/// Dữ liệu của biểu mẫu Chọn ngày: danh sách việc và vai.
fn du_lieu_bieu_mau() -> Result<(Value, Value), Loi> {
    let viec = json!({"actions": api::trach_nhat_actions().map_err(Loi::Api)?});
    Ok((viec, xem_ngay::roles_api()))
}

/// `POST /phan/chon-ngay`: các ô `act` hoặc `khac` (việc), `prole`, `pname`, `pbirth` (mỗi người một
/// bộ), `site` (chi lưng nhà), `year`, `tu`, `den` (tháng); tính như `POST /api/xem-ngay`.
fn tinh_chon_ngay(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let viec = match truong(f, "khac") {
        "" => match truong(f, "act") {
            "" => "嫁娶",
            v => v,
        },
        v => v,
    };
    if viec.chars().count() > 16 {
        return Err(loi_nhap("ACTION_INVALID", "việc không hợp lệ"));
    }
    let nam: i32 = match truong(f, "year") {
        "" => hom_nay.nam,
        v => v
            .parse()
            .map_err(|_| loi_nhap("YEAR_INVALID", "năm không hợp lệ"))?,
    };
    if !(1901..=2100).contains(&nam) {
        return Err(loi_nhap("YEAR_INVALID", "năm phải trong khoảng 1901–2100"));
    }
    let thang = |ten: &str, mac_dinh: u32| -> u32 {
        truong(f, ten)
            .parse::<u32>()
            .ok()
            .filter(|m| (1..=12).contains(m))
            .unwrap_or(mac_dinh)
    };
    let (tu, den) = (thang("tu", 1), thang("den", 12));
    let (tu, den) = if den < tu { (den, tu) } else { (tu, den) };
    let (vai, ten, sinh) = (nhieu(f, "prole"), nhieu(f, "pname"), nhieu(f, "pbirth"));
    let nguoi: Vec<Value> = sinh
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.is_empty())
        .take(VIEC_DAI_TOI_DA)
        .map(|(i, b)| {
            json!({"role": vai.get(i).copied().unwrap_or(""), "name": ten.get(i).copied().unwrap_or(""),
                   "birth_date": b})
        })
        .collect();
    if nguoi.is_empty() {
        return Err(loi_nhap(
            "BIRTH_DATE_REQUIRED",
            "Nhập ngày sinh ít nhất một người",
        ));
    }
    let mut payload = json!({
        "action": viec,
        "start_date": format!("{nam:04}-{tu:02}-01"),
        "end_date": format!("{nam:04}-{den:02}-{:02}", so_ngay_thang(nam, den)),
        "people": nguoi,
    });
    let huong = truong(f, "site");
    if !huong.is_empty() && VIEC_NHA.contains(&viec) && huong.chars().count() == 1 {
        payload["site"] = json!({"sitting_branch": huong});
    }
    let r = xem_ngay::build(&payload, Chay)?;
    let hom_nay = iso(hom_nay);
    Ok(chon_ngay::ket_qua(
        bc,
        &chon_ngay::KetQua {
            r: &r,
            hom_nay: &hom_nay,
        },
    ))
}

/// Trang đầy đủ của màn `man` có đoạn kết quả `html` (biểu mẫu gửi không có JavaScript); `None` khi
/// `man` không thuộc ba trang này.
pub(super) fn trang_voi_ket_qua(
    bc: &BoiCanh<'_>,
    man: Man,
    html: &str,
    nam: i32,
) -> Option<String> {
    match man {
        Man::ChonNgay => {
            let (viec, vai) = du_lieu_bieu_mau().ok()?;
            Some(chon_ngay::trang(
                bc,
                &chon_ngay::BieuMau {
                    viec: &viec,
                    vai: &vai,
                    nam: i64::from(nam),
                },
                Some(html),
            ))
        }
        Man::Lich | Man::VanKhan => Some(man_cho::trang(bc, man, Some(html))),
        _ => None,
    }
}

/// `YYYY-MM` → (năm, tháng) trong khoảng của lịch.
fn doc_thang(s: &str) -> Option<(i64, i64)> {
    let (n, t) = s.split_once('-')?;
    let (n, t): (i64, i64) = (n.parse().ok()?, t.parse().ok()?);
    ((lich::NAM_MIN..=lich::NAM_MAX).contains(&n) && (1..=12).contains(&t)).then_some((n, t))
}

impl YeuCau<'_> {
    /// Ba trang R4c: (mã, HTML).
    pub(super) async fn trang_ngay_lich(&self, man: Man) -> Result<(u16, String), Loi> {
        match man {
            Man::ChonNgay => self.trang_chon_ngay().map(|h| (200, h)),
            Man::Lich => self.trang_lich().await.map(|h| (200, h)),
            _ => self.trang_van_khan().await,
        }
    }

    fn trang_chon_ngay(&self) -> Result<String, Loi> {
        let (viec, vai) = du_lieu_bieu_mau()?;
        let bc = self.boi_canh();
        Ok(chon_ngay::trang(
            &bc,
            &chon_ngay::BieuMau {
                viec: &viec,
                vai: &vai,
                nam: i64::from(self.hom_nay().nam),
            },
            None,
        ))
    }

    async fn trang_lich(&self) -> Result<String, Loi> {
        let hn = self.hom_nay();
        let hom_nay = iso(hn);
        let goc = self.cfg().base_path.clone();
        let dia_chi = self.dia_chi_rieng();
        let dang_nhap = self.kieu_dang_nhap();
        let may = Arc::clone(&self.may_arc);
        let nam: Option<i64> = qs_dau(&self.query, "nam")
            .and_then(|v| v.parse().ok())
            .filter(|n| (lich::NAM_MIN..=lich::NAM_MAX).contains(n));
        if let Some(nam) = nam {
            self.gioi_han(GioiHanLoai::PhepTinh)?;
            // Qua chỗ tính: một năm lịch giữ hơn mười MB lúc dựng, chạy tự do thì vài chục người
            // xem cùng lúc vượt giới hạn bộ nhớ của dịch vụ.
            return self
                .tinh_gioi_han(move || {
                    let mut thang: Vec<Arc<Value>> = Vec::with_capacity(12);
                    for m in 1..=12 {
                        thang.push(lich_thang::thang(nam, m, Chay, &may.ghep.lich_thang)?);
                    }
                    let ds: Vec<&Value> = thang.iter().map(|t| &**t).collect();
                    let bc = BoiCanh::new(&goc, &crate::tai_san::BangTaiSan)
                        .voi_dia_chi(dia_chi.as_deref())
                        .voi_dang_nhap(dang_nhap);
                    Ok(lich::trang_nam(
                        &bc,
                        &lich::LichNam {
                            nam,
                            thang: &ds,
                            hom_nay: &hom_nay,
                        },
                    ))
                })
                .await;
        }
        let (n, t) = qs_dau(&self.query, "thang")
            .and_then(|v| doc_thang(&v))
            .or_else(|| {
                let y: i64 = qs_dau(&self.query, "y")?.parse().ok()?;
                let m: i64 = qs_dau(&self.query, "m")?.parse().ok()?;
                doc_thang(&format!("{y}-{m}"))
            })
            .unwrap_or((i64::from(hn.nam), i64::from(hn.thang)));
        let tien_to = format!("{n}-{t:02}-");
        let chon = qs_dau(&self.query, "ngay").filter(|d| {
            d.starts_with(&tien_to)
                && d.len() == 10
                && d[8..].parse::<u32>().is_ok_and(|x| {
                    (1..=so_ngay_thang(
                        i32::try_from(n).unwrap_or(0),
                        u32::try_from(t).unwrap_or(1),
                    ))
                        .contains(&x)
                })
        });
        let chon = chon.unwrap_or_else(|| {
            if hom_nay.starts_with(&tien_to) {
                hom_nay.clone()
            } else {
                format!("{tien_to}01")
            }
        });
        self.tinh_gioi_han(move || {
            let r = lich_thang::thang(n, t, Chay, &may.ghep.lich_thang)?;
            let bc = BoiCanh::new(&goc, &crate::tai_san::BangTaiSan)
                .voi_dia_chi(dia_chi.as_deref())
                .voi_dang_nhap(dang_nhap);
            Ok(lich::trang_thang(
                &bc,
                &lich::LichThang {
                    thang: &r,
                    hom_nay: &hom_nay,
                    chon: &chon,
                },
            ))
        })
        .await
    }

    async fn trang_van_khan(&self) -> Result<(u16, String), Loi> {
        let hom_nay = self.hom_nay();
        let goc = self.cfg().base_path.clone();
        let dia_chi = self.dia_chi_rieng();
        let dang_nhap = self.kieu_dang_nhap();
        let may = Arc::clone(&self.may_arc);
        let bai = qs_dau(&self.query, "bai");
        let ngay = qs_dau(&self.query, "ngay");
        let phat = qs_dau(&self.query, "phat").as_deref() != Some("0");
        if bai.is_some() {
            self.gioi_han(GioiHanLoai::PhepTinh)?;
        }
        chan(move || {
            let bc = BoiCanh::new(&goc, &crate::tai_san::BangTaiSan)
                .voi_dia_chi(dia_chi.as_deref())
                .voi_dang_nhap(dang_nhap);
            let danh_sach = || {
                ghep::build(
                    "van-khan",
                    &json!({"action": "list"}),
                    hom_nay,
                    &may.ghep,
                    RELEASE.trim(),
                )
            };
            let Some(bai) = bai else {
                return Ok((200, van_khan::trang_danh_sach(&bc, &danh_sach()?, None)));
            };
            let mut payload = json!({"bai": bai, "phat": phat});
            if let Some(n) = ngay {
                payload["ngay"] = Value::from(n);
            }
            match ghep::build("van-khan", &payload, hom_nay, &may.ghep, RELEASE.trim()) {
                Ok(b) => Ok((200, van_khan::trang_bai(&bc, &b, phat))),
                Err(Loi::Api(e)) => Ok((
                    e.status,
                    van_khan::trang_danh_sach(&bc, &danh_sach()?, Some(&e.message)),
                )),
                Err(e) => Err(e),
            }
        })
        .await
    }
}
