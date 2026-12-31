//! Hai trang Hợp tuổi và Nhắc ngày: `POST /phan/hop-tuoi`, `POST /phan/nhac-ngay` (xem trước) và
//! `POST /phan/nhac-ngay-tep` (tệp `.ics`). Ngày sinh và tên chỉ nằm trong thân yêu cầu.

use khk_giao_dien::nhac_ngay::Dong;
use khk_giao_dien::{BoiCanh, Man, hop_tuoi as trang_hop, nhac_ngay as trang_nhac};
use khk_lich::am_lich::LunarDate;
use khk_lich::thoi_gian::Ngay;
use khk_tri_thuc::Loi as LoiTriThuc;
use khk_tri_thuc::nhac_ngay::{
    self, CachXuat, Gio, GioNhac, KemBai, NgayTot, NhacSom, SuKien, YeuCau as CanNhac,
};

use super::{BieuMau, Doan, Phan, ngay_iso};
use crate::api::{ApiError, Loi};
use crate::ghep::hop_tuoi::{self, MucDich, NgaySinh, Nguoi};

/// Tên đoạn trả tệp `.ics`.
pub(super) const TEP: &str = "nhac-ngay-tep";

/// Các đoạn của hai trang.
pub(super) const PHAN: &[Phan] = &[
    Phan {
        ten: "hop-tuoi",
        man: Man::HopTuoi,
        tinh: |f, bc, _| tinh_hop_tuoi(f, bc).map(Doan::ok),
    },
    Phan {
        ten: "nhac-ngay",
        man: Man::NhacNgay,
        tinh: |f, bc, n| xem_truoc(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: TEP,
        man: Man::NhacNgay,
        tinh: |f, bc, n| tep(f, bc, n).map(Doan::ok),
    },
];

const TEN_NGUOI_TOI_DA: usize = 40;

fn sai(ma: &str, thong_bao: impl Into<String>) -> Loi {
    ApiError::new(422, ma, thong_bao.into()).into()
}

fn o<'f>(f: &'f BieuMau, ten: &str) -> &'f str {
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

/// Số viết toàn chữ số, dài nhiều nhất `dai`.
fn so(s: &str, dai: usize) -> Option<u32> {
    (!s.is_empty() && s.len() <= dai && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

// ------------------------------------------------------------------ hợp tuổi

fn doc_nguoi(f: &BieuMau, i: u8, nhan: &str) -> Result<Nguoi, Loi> {
    let lay = |ma: &str| o(f, &format!("{ma}{i}"));
    let (Some(ngay), Some(thang), Some(nam)) = (so(lay("d"), 2), so(lay("m"), 2), so(lay("y"), 4))
    else {
        return Err(sai(
            "INPUT_INVALID",
            format!("{nhan}: gõ đủ ngày, tháng và năm sinh (năm 4 số)"),
        ));
    };
    let sinh = if lay("lich") == "am" {
        NgaySinh::Am(LunarDate {
            year: i64::from(nam),
            month: i64::from(thang),
            day: i64::from(ngay),
            is_leap: !lay("nhuan").is_empty(),
        })
    } else {
        NgaySinh::Duong(Ngay {
            nam: i32::try_from(nam).unwrap_or_default(),
            thang,
            ngay,
        })
    };
    let gioi = match lay("g") {
        "nam" => "nam",
        "nữ" => "nữ",
        _ => return Err(sai("GENDER_REQUIRED", format!("{nhan}: chọn nam hoặc nữ"))),
    };
    Ok(Nguoi {
        ten: lay("ten").chars().take(TEN_NGUOI_TOI_DA).collect(),
        sinh,
        gioi,
    })
}

fn tinh_hop_tuoi(f: &BieuMau, bc: &BoiCanh<'_>) -> Result<String, Loi> {
    let muc = if o(f, "muc") == "lam-an" {
        MucDich::LamAn
    } else {
        MucDich::Cuoi
    };
    let a = doc_nguoi(f, 1, "Người thứ nhất")?;
    let b = doc_nguoi(f, 2, "Người thứ hai")?;
    let r = hop_tuoi::build(muc, [&a, &b])?;
    Ok(trang_hop::ket_qua(bc, &r))
}

// ------------------------------------------------------------------ nhắc ngày

fn loi_tri_thuc(e: LoiTriThuc) -> Loi {
    match e {
        LoiTriThuc::Ma { code, message } => sai(code, message),
        LoiTriThuc::Sap(_) => sai("DATE_OUT_OF_RANGE", "Khoảng ngày vượt quá năm 2100"),
    }
}

/// Cách xử lý dòng đang gõ dở.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DongDo {
    /// Báo lỗi cho người đang gửi biểu mẫu.
    BaoLoi,
    /// Bỏ qua: danh sách trong sổ tự lưu khi còn đang sửa.
    BoQua,
}

fn doc_can_nhac(f: &BieuMau, dong_do: DongDo) -> Result<CanNhac, Loi> {
    let (gten, gd, gm) = (nhieu(f, "gten"), nhieu(f, "gd"), nhieu(f, "gm"));
    let mut gio = Vec::new();
    for ((ten, d), m) in gten.iter().zip(&gd).zip(&gm) {
        if ten.is_empty() && d.is_empty() && m.is_empty() {
            continue;
        }
        if dong_do == DongDo::BoQua
            && (ten.is_empty()
                || !so(d, 2).is_some_and(|n| (1..=30).contains(&n))
                || !so(m, 2).is_some_and(|n| (1..=12).contains(&n)))
        {
            continue;
        }
        let (Some(ngay), Some(thang)) = (so(d, 2), so(m, 2)) else {
            return Err(sai("INPUT_INVALID", "Giỗ: gõ đủ ngày và tháng âm lịch"));
        };
        if ten.is_empty() {
            return Err(sai("INPUT_INVALID", "Giỗ: gõ tên người được giỗ"));
        }
        gio.push(Gio {
            ten: (*ten).to_owned(),
            ngay: i64::from(ngay),
            thang: i64::from(thang),
        });
    }
    let (viec, chon) = (nhieu(f, "nten"), nhieu(f, "nngay"));
    let mut ngay_tot = Vec::new();
    for (ten, d) in viec.iter().zip(&chon) {
        if d.is_empty() {
            if ten.is_empty() || dong_do == DongDo::BoQua {
                continue;
            }
            return Err(sai("INPUT_INVALID", "Ngày tốt: chọn ngày dương lịch"));
        }
        let ngay = khk_tri_thuc::van_khan::fromisoformat(d)
            .and_then(|_| ngay_iso(d))
            .ok_or_else(|| sai("DATE_INVALID", "Ngày tốt: ngày không có trong lịch"))?;
        ngay_tot.push(NgayTot {
            ten: if ten.is_empty() { "Ngày tốt" } else { ten }.to_owned(),
            ngay,
        });
    }
    let bat = |ten: &str| !o(f, ten).is_empty();
    Ok(CanNhac {
        mung_mot: bat("mung1"),
        ram: bat("ram"),
        le: bat("le"),
        gio,
        ngay_tot,
        so_nam: match o(f, "nam") {
            "" => 1,
            v => so(v, 2)
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or_default(),
        },
    })
}

fn danh_sach(f: &BieuMau, hom_nay: Ngay) -> Result<Vec<SuKien>, Loi> {
    nhac_ngay::danh_sach(&doc_can_nhac(f, DongDo::BaoLoi)?, hom_nay).map_err(loi_tri_thuc)
}

/// Các lần nhắc trong một năm tới của danh sách giữ trong sổ; danh sách trống thì trả trống.
pub(in crate::xu_ly) fn trong_so(f: &BieuMau, hom_nay: Ngay) -> Vec<SuKien> {
    let Ok(mut yc) = doc_can_nhac(f, DongDo::BoQua) else {
        return Vec::new();
    };
    yc.so_nam = 1;
    nhac_ngay::danh_sach(&yc, hom_nay).unwrap_or_default()
}

fn thu(d: Ngay) -> &'static str {
    // 01/01/1970 (số ngày 0) là thứ Năm.
    const THU: [&str; 7] = [
        "Thứ Năm",
        "Thứ Sáu",
        "Thứ Bảy",
        "Chủ nhật",
        "Thứ Hai",
        "Thứ Ba",
        "Thứ Tư",
    ];
    let n = khk_lich::thoi_gian::so_ngay(d.nam, d.thang, d.ngay).rem_euclid(7);
    THU[usize::try_from(n).unwrap_or_default()]
}

fn xem_truoc(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let ds: Vec<Dong> = danh_sach(f, hom_nay)?
        .into_iter()
        .map(|s| {
            let d = s.ngay;
            Dong {
                ten: s.ten,
                iso: format!("{:04}-{:02}-{:02}", d.nam, d.thang, d.ngay),
                ngay: format!("{}, {:02}/{:02}/{}", thu(d), d.ngay, d.thang, d.nam),
                am: format!(
                    "{}/{}{} âm lịch",
                    s.am.day,
                    s.am.month,
                    if s.am.is_leap { " nhuận" } else { "" }
                ),
                bai: s.bai,
            }
        })
        .collect();
    Ok(trang_nhac::ket_qua(bc, &ds))
}

fn tep(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let ds = danh_sach(f, hom_nay)?;
    let cach = CachXuat {
        gio: match o(f, "nhac") {
            "sang" => GioNhac::SangHomDo,
            "ca-hai" => GioNhac::CaHai,
            _ => GioNhac::ToiHomTruoc,
        },
        som: if o(f, "som").is_empty() {
            NhacSom::Khong
        } else {
            NhacSom::Co
        },
        kem: if o(f, "bai").is_empty() {
            KemBai::LienKet
        } else {
            KemBai::CaBai
        },
        dia_chi: bc.dia_chi(),
    };
    nhac_ngay::ics(&ds, cach, hom_nay).map_err(loi_tri_thuc)
}
