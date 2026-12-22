//! Nhắc ngày: mùng 1, rằm, Tết và lễ, giỗ, ngày tốt đã chọn, xuất ra tệp lịch `.ics` (RFC 5545) cho
//! lịch điện thoại, kèm bài văn khấn.
//!
//! Lịch điện thoại không hiểu âm lịch nên mỗi lần nhắc là một sự kiện cả ngày riêng, đã đổi sang ngày
//! dương. Mã sự kiện (`UID`) giữ nguyên giữa các lần xuất để nhập lại thì cập nhật chứ không nhân đôi
//! (tùy ứng dụng lịch). Không lưu gì; tên người chỉ nằm trong tệp trả về.

use khk_lich::am_lich::{self, LunarDate};
use khk_lich::thoi_gian::Ngay;
use serde_json::Map;

use crate::Loi;
use crate::van_khan::{self, ChoTrong, Phat};

/// Số năm xuất nhiều nhất.
pub const SO_NAM_TOI_DA: i32 = 5;
/// Số dòng giỗ, số dòng ngày tốt nhiều nhất.
pub const SO_DONG_TOI_DA: usize = 20;
/// Độ dài tên nhiều nhất (ký tự).
pub const TEN_TOI_DA: usize = 60;

/// Độ dài một dòng tệp `.ics` (octet, không tính CRLF).
const DONG_ICS: usize = 75;

/// Giờ nhắc trong ngày.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GioNhac {
    /// 18:00 hôm trước.
    ToiHomTruoc,
    /// 6:00 sáng hôm đó.
    SangHomDo,
    /// Cả hai.
    CaHai,
}

/// Có nhắc thêm trước ba ngày cho giỗ và lễ lớn hay không.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NhacSom {
    /// Nhắc thêm trước ba ngày.
    Co,
    /// Không nhắc thêm.
    Khong,
}

/// Phần văn khấn đưa vào ghi chú của sự kiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KemBai {
    /// Chỉ liên kết mở bài trên trang.
    LienKet,
    /// Chép cả bài, đọc được khi không có mạng.
    CaBai,
}

/// Một đám giỗ: tên và ngày mất âm lịch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gio {
    /// Tên đám giỗ, ví dụ "ông nội".
    pub ten: String,
    /// Ngày âm 1..=30.
    pub ngay: i64,
    /// Tháng âm 1..=12.
    pub thang: i64,
}

/// Một ngày đã chọn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NgayTot {
    /// Việc, ví dụ "Cưới".
    pub ten: String,
    /// Ngày dương.
    pub ngay: Ngay,
}

/// Những gì cần nhắc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YeuCau {
    /// Mùng 1 hằng tháng.
    pub mung_mot: bool,
    /// Rằm hằng tháng.
    pub ram: bool,
    /// Tết và các lễ có ngày định sẵn.
    pub le: bool,
    /// Các đám giỗ.
    pub gio: Vec<Gio>,
    /// Các ngày đã chọn.
    pub ngay_tot: Vec<NgayTot>,
    /// Số năm kể từ hôm nay, 1..=[`SO_NAM_TOI_DA`].
    pub so_nam: i32,
}

/// Loại của một lần nhắc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loai {
    /// Tết và lễ.
    Le,
    /// Giỗ.
    Gio,
    /// Ngày đã chọn.
    NgayTot,
    /// Mùng 1 hoặc rằm.
    HangThang,
}

/// Một lần nhắc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuKien {
    /// Ngày dương.
    pub ngay: Ngay,
    /// Ngày âm.
    pub am: LunarDate,
    /// Tên hiện trên lịch.
    pub ten: String,
    /// Loại.
    pub loai: Loai,
    /// Mã bài văn khấn, nếu có.
    pub bai: Option<&'static str>,
}

/// Các lễ có ngày định sẵn được nhắc (mã bài văn khấn); mùng 1 và rằm hằng tháng chọn riêng.
const LE: [&str; 10] = [
    "ong_tao",
    "tat_nien",
    "giao_thua",
    "mung_mot_tet",
    "hoa_vang",
    "via_than_tai",
    "ram_thang_gieng",
    "thanh_minh",
    "doan_ngo",
    "ram_thang_bay",
];

/// Ngày cúng của giỗ trong năm âm `nam`: tháng thiếu không có ngày 30 thì cúng ngày 29; năm có tháng
/// nhuận thì cúng ở tháng thường.
fn ngay_gio(nam: i64, g: &Gio) -> Option<Ngay> {
    [g.ngay, g.ngay - 1].into_iter().find_map(|ngay| {
        let (d, m, y) = am_lich::lunar_to_solar(LunarDate {
            year: nam,
            month: g.thang,
            day: ngay,
            is_leap: false,
        })
        .ok()?;
        Some(Ngay {
            nam: i32::try_from(y).ok()?,
            thang: u32::try_from(m).ok()?,
            ngay: u32::try_from(d).ok()?,
        })
    })
}

fn kiem(yc: &YeuCau) -> Result<(), Loi> {
    if !(1..=SO_NAM_TOI_DA).contains(&yc.so_nam) {
        return Err(Loi::ma(
            "RANGE_INVALID",
            format!("Số năm từ 1 đến {SO_NAM_TOI_DA}"),
        ));
    }
    if yc.gio.len() > SO_DONG_TOI_DA || yc.ngay_tot.len() > SO_DONG_TOI_DA {
        return Err(Loi::ma(
            "TOO_MANY",
            format!("Mỗi phần tối đa {SO_DONG_TOI_DA} dòng"),
        ));
    }
    let ten = yc
        .gio
        .iter()
        .map(|g| &g.ten)
        .chain(yc.ngay_tot.iter().map(|n| &n.ten));
    if ten.into_iter().any(|t| t.chars().count() > TEN_TOI_DA) {
        return Err(Loi::ma(
            "NAME_TOO_LONG",
            format!("Tên dài tối đa {TEN_TOI_DA} ký tự"),
        ));
    }
    if yc
        .gio
        .iter()
        .any(|g| !(1..=30).contains(&g.ngay) || !(1..=12).contains(&g.thang))
    {
        return Err(Loi::ma(
            "DATE_INVALID",
            "Ngày giỗ âm lịch: ngày từ 1 đến 30, tháng từ 1 đến 12",
        ));
    }
    Ok(())
}

/// Các lần nhắc từ `hom_nay` trong `so_nam` năm, xếp theo ngày. Mùng 1 hoặc rằm trùng một lễ đã có
/// trong danh sách thì chỉ giữ lễ.
///
/// # Errors
///
/// `RANGE_INVALID`, `TOO_MANY`, `NAME_TOO_LONG`, `DATE_INVALID` khi đầu vào sai; `EMPTY` khi không có
/// gì để nhắc; `DATE_OUT_OF_RANGE` khi vượt năm 2100.
pub fn danh_sach(yc: &YeuCau, hom_nay: Ngay) -> Result<Vec<SuKien>, Loi> {
    kiem(yc)?;
    let so_ngay = i64::from(yc.so_nam) * 366;
    let het = hom_nay.cong(so_ngay);
    let mut ra: Vec<SuKien> = Vec::new();
    if yc.le {
        for bai in LE {
            for ngay in van_khan::cac_ngay(bai, hom_nay, het)? {
                ra.push(SuKien {
                    ngay,
                    am: van_khan::lunar_of(ngay)?,
                    ten: van_khan::ten_bai(bai).to_owned(),
                    loai: Loai::Le,
                    bai: Some(bai),
                });
            }
        }
    }
    let nam_am = van_khan::lunar_of(hom_nay)?.year;
    for g in &yc.gio {
        for nam in nam_am..=nam_am + i64::from(yc.so_nam) + 1 {
            let Some(ngay) = ngay_gio(nam, g).filter(|d| (hom_nay..het).contains(d)) else {
                continue;
            };
            ra.push(SuKien {
                ngay,
                am: van_khan::lunar_of(ngay)?,
                ten: format!("Giỗ {}", g.ten),
                loai: Loai::Gio,
                bai: Some("gio_thuong"),
            });
        }
    }
    for n in yc.ngay_tot.iter().filter(|n| n.ngay >= hom_nay) {
        ra.push(SuKien {
            ngay: n.ngay,
            am: van_khan::lunar_of(n.ngay)?,
            ten: n.ten.clone(),
            loai: Loai::NgayTot,
            bai: None,
        });
    }
    if yc.mung_mot || yc.ram {
        let mut thang = Vec::new();
        for ngay in van_khan::cac_ngay("mung_mot_ram", hom_nay, het)? {
            let am = van_khan::lunar_of(ngay)?;
            let mung_mot = am.day == 1;
            if (mung_mot && !yc.mung_mot)
                || (!mung_mot && !yc.ram)
                || ra.iter().any(|s| s.loai == Loai::Le && s.ngay == ngay)
            {
                continue;
            }
            let ngay_goi = if mung_mot { "Mùng 1" } else { "Rằm" };
            thang.push(SuKien {
                ngay,
                am,
                ten: format!("{ngay_goi} {}", ten_thang(am)),
                loai: Loai::HangThang,
                bai: Some("mung_mot_ram"),
            });
        }
        ra.append(&mut thang);
    }
    if ra.is_empty() {
        return Err(Loi::ma(
            "EMPTY",
            "Chưa có ngày nào để nhắc: chọn ít nhất một mục, hoặc thêm giỗ, ngày tốt sắp tới",
        ));
    }
    ra.sort_by(|a, b| (a.ngay, a.loai, &a.ten).cmp(&(b.ngay, b.loai, &b.ten)));
    Ok(ra)
}

/// "tháng Giêng", "tháng 6 nhuận".
fn ten_thang(am: LunarDate) -> String {
    let ten = match am.month {
        1 => "Giêng".to_owned(),
        12 => "Chạp".to_owned(),
        m => m.to_string(),
    };
    format!("tháng {ten}{}", if am.is_leap { " nhuận" } else { "" })
}

// ------------------------------------------------------------------ tệp .ics

/// Cách xuất tệp.
#[derive(Debug, Clone, Copy)]
pub struct CachXuat<'a> {
    /// Giờ nhắc.
    pub gio: GioNhac,
    /// Nhắc sớm ba ngày cho giỗ và lễ.
    pub som: NhacSom,
    /// Phần văn khấn.
    pub kem: KemBai,
    /// Địa chỉ công khai của trang, có `/` cuối; `None` thì không kèm liên kết.
    pub dia_chi: Option<&'a str>,
}

/// Thoát chữ theo RFC 5545 § 3.3.11; bỏ ký tự điều khiển.
fn thoat(s: &str) -> String {
    let mut ra = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => ra.push_str("\\\\"),
            ';' => ra.push_str("\\;"),
            ',' => ra.push_str("\\,"),
            '\n' => ra.push_str("\\n"),
            c if c.is_control() => {}
            c => ra.push(c),
        }
    }
    ra
}

/// Ghi một dòng, gấp ở 75 octet (không cắt giữa ký tự UTF-8), kết thúc bằng CRLF.
fn dong(ra: &mut String, s: &str) {
    let mut dai = 0;
    for c in s.chars() {
        let n = c.len_utf8();
        if dai + n > DONG_ICS {
            ra.push_str("\r\n ");
            dai = 1;
        }
        ra.push(c);
        dai += n;
    }
    ra.push_str("\r\n");
}

/// FNV-1a 64 bit: mã ngắn, cố định cho tên trong `UID`.
fn bam(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn yyyymmdd(d: Ngay) -> String {
    format!("{:04}{:02}{:02}", d.nam, d.thang, d.ngay)
}

/// Lời ghi chú của một sự kiện.
fn mo_ta(s: &SuKien, x: CachXuat<'_>) -> Result<String, Loi> {
    let mut doan = vec![format!(
        "Âm lịch {}/{}{}, năm {}, ngày {}.",
        s.am.day,
        s.am.month,
        if s.am.is_leap { " nhuận" } else { "" },
        van_khan::year_ganzhi(s.am.year),
        van_khan::day_ganzhi(s.ngay),
    )];
    let Some(bai) = s.bai else {
        return Ok(doan.remove(0));
    };
    if let Some(url) = lien_ket(s, x) {
        doan.push(format!("Văn khấn và sắm lễ: {url}"));
    }
    if x.kem == KemBai::CaBai {
        let b = van_khan::fill(
            bai,
            Some(s.ngay),
            &Map::new(),
            Phat::Co,
            s.ngay,
            ChoTrong::Dien,
        )?;
        for k in b["bai_khan"].as_array().into_iter().flatten() {
            doan.push(k["ten"].as_str().unwrap_or_default().to_uppercase());
            let loi: Vec<&str> = k["loi"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|l| l.as_str())
                .collect();
            doan.push(loi.join("\n"));
        }
    }
    Ok(doan.join("\n\n"))
}

fn lien_ket(s: &SuKien, x: CachXuat<'_>) -> Option<String> {
    Some(format!(
        "{}van-khan?bai={}&ngay={:04}-{:02}-{:02}",
        x.dia_chi?, s.bai?, s.ngay.nam, s.ngay.thang, s.ngay.ngay
    ))
}

/// Tệp `.ics` của các lần nhắc. `hom_nay` là ngày xuất (`DTSTAMP`).
///
/// # Errors
///
/// Lỗi điền văn khấn của [`van_khan::fill`].
pub fn ics(ds: &[SuKien], x: CachXuat<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let mut ra = String::with_capacity(ds.len() * 512);
    for d in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//QMystic//Nhac ngay//VI",
        "CALSCALE:GREGORIAN",
        "METHOD:PUBLISH",
        "X-WR-CALNAME:QMystic nhắc ngày",
    ] {
        dong(&mut ra, d);
    }
    let dau = format!("DTSTAMP:{}T000000Z", yyyymmdd(hom_nay));
    for s in ds {
        dong(&mut ra, "BEGIN:VEVENT");
        let uid = format!(
            "UID:{}-{:016x}@qmystic",
            yyyymmdd(s.ngay),
            bam(&format!("{:?}/{}", s.loai, s.ten))
        );
        dong(&mut ra, &uid);
        dong(&mut ra, &dau);
        dong(&mut ra, &format!("DTSTART;VALUE=DATE:{}", yyyymmdd(s.ngay)));
        dong(
            &mut ra,
            &format!("DTEND;VALUE=DATE:{}", yyyymmdd(s.ngay.cong(1))),
        );
        dong(&mut ra, &format!("SUMMARY:{}", thoat(&s.ten)));
        dong(&mut ra, &format!("DESCRIPTION:{}", thoat(&mo_ta(s, x)?)));
        if let Some(url) = lien_ket(s, x) {
            dong(&mut ra, &format!("URL:{url}"));
        }
        // Sự kiện cả ngày, không chiếm lịch bận.
        dong(&mut ra, "TRANSP:TRANSPARENT");
        // Sự kiện bắt đầu lúc 0 giờ: lùi 6 giờ là 18:00 hôm trước, tiến 6 giờ là 6:00 sáng.
        let mut nhac: Vec<&str> = match x.gio {
            GioNhac::ToiHomTruoc => vec!["-PT6H"],
            GioNhac::SangHomDo => vec!["PT6H"],
            GioNhac::CaHai => vec!["-PT6H", "PT6H"],
        };
        if x.som == NhacSom::Co && s.loai != Loai::HangThang {
            // 8:00 sáng, trước ba ngày (lùi 64 giờ).
            nhac.push("-P2DT16H");
        }
        for t in nhac {
            dong(&mut ra, "BEGIN:VALARM");
            dong(&mut ra, "ACTION:DISPLAY");
            dong(&mut ra, &format!("DESCRIPTION:{}", thoat(&s.ten)));
            dong(&mut ra, &format!("TRIGGER:{t}"));
            dong(&mut ra, "END:VALARM");
        }
        dong(&mut ra, "END:VEVENT");
    }
    dong(&mut ra, "END:VCALENDAR");
    Ok(ra)
}

#[cfg(test)]
mod tests {
    use khk_lich::thoi_gian::Ngay;

    use super::{
        CachXuat, Gio, GioNhac, KemBai, LE, Loai, NgayTot, NhacSom, YeuCau, danh_sach, ics,
        ngay_gio,
    };

    const HOM_NAY: Ngay = Ngay {
        nam: 2026,
        thang: 12,
        ngay: 22,
    };

    fn trong() -> YeuCau {
        YeuCau {
            mung_mot: false,
            ram: false,
            le: false,
            gio: Vec::new(),
            ngay_tot: Vec::new(),
            so_nam: 1,
        }
    }

    fn cach(kem: KemBai) -> CachXuat<'static> {
        CachXuat {
            gio: GioNhac::CaHai,
            som: NhacSom::Co,
            kem,
            dia_chi: Some("https://vi.du/"),
        }
    }

    fn gio(ten: &str, ngay: i64, thang: i64) -> Gio {
        Gio {
            ten: ten.to_owned(),
            ngay,
            thang,
        }
    }

    #[test]
    fn hang_thang_khong_trung_le() {
        let yc = YeuCau {
            mung_mot: true,
            ram: true,
            le: true,
            ..trong()
        };
        let ds = danh_sach(&yc, HOM_NAY).unwrap();
        // Rằm tháng 11 ngày 23/12/2026.
        assert_eq!((ds[0].ngay.ngay, ds[0].ten.as_str()), (23, "Rằm tháng 11"));
        // Mỗi lễ đúng một lần (khoảng 366 ngày có thể chứa hai lần của lễ sát hôm nay).
        for bai in LE {
            let n = ds
                .iter()
                .filter(|s| s.loai == Loai::Le && s.bai == Some(bai))
                .count();
            assert_eq!(n, 1, "{bai}");
        }
        // Mùng 1 Tết đã là lễ thì không nhắc lại là "Mùng 1 tháng Giêng".
        assert!(ds.iter().all(|s| s.ten != "Mùng 1 tháng Giêng"));
        assert!(
            ds.iter()
                .all(|s| s.ten != "Rằm tháng Giêng" || s.loai == Loai::Le)
        );
        assert!(ds.windows(2).all(|w| w[0].ngay <= w[1].ngay));
        assert!(ds.iter().filter(|s| s.loai == Loai::HangThang).count() >= 20);
        // Chỉ rằm.
        let ds = danh_sach(
            &YeuCau {
                ram: true,
                ..trong()
            },
            HOM_NAY,
        )
        .unwrap();
        assert!(ds.iter().all(|s| s.am.day == 15));
    }

    #[test]
    fn gio_ngay_30_thang_thieu() {
        let g = gio("bà", 30, 1);
        for nam in 2026..2040 {
            let d = ngay_gio(nam, &g).unwrap();
            let am = crate::van_khan::lunar_of(d).unwrap();
            let mai = crate::van_khan::lunar_of(d.cong(1)).unwrap();
            assert_eq!((am.month, am.is_leap, mai.day), (1, false, 1), "{nam}");
        }
    }

    #[test]
    fn gio_va_ngay_tot() {
        let yc = YeuCau {
            gio: vec![gio("ông nội", 10, 3)],
            ngay_tot: vec![
                NgayTot {
                    ten: "Cưới".into(),
                    ngay: Ngay {
                        nam: 2027,
                        thang: 1,
                        ngay: 15,
                    },
                },
                NgayTot {
                    ten: "Đã qua".into(),
                    ngay: Ngay {
                        nam: 2020,
                        thang: 1,
                        ngay: 15,
                    },
                },
            ],
            so_nam: 3,
            ..trong()
        };
        let ds = danh_sach(&yc, HOM_NAY).unwrap();
        assert_eq!(ds.len(), 4);
        assert_eq!(ds[0].ten, "Cưới");
        assert!(ds[1..].iter().all(|s| (s.am.day, s.am.month) == (10, 3)));
    }

    #[test]
    fn dau_vao_sai() {
        let ma = |yc: &YeuCau| match danh_sach(yc, HOM_NAY) {
            Err(crate::Loi::Ma { code, .. }) => code,
            _ => "",
        };
        assert_eq!(ma(&trong()), "EMPTY");
        assert_eq!(
            ma(&YeuCau {
                so_nam: 6,
                ram: true,
                ..trong()
            }),
            "RANGE_INVALID"
        );
        assert_eq!(
            ma(&YeuCau {
                gio: vec![gio("a", 31, 1)],
                ..trong()
            }),
            "DATE_INVALID"
        );
        assert_eq!(
            ma(&YeuCau {
                gio: vec![gio(&"a".repeat(61), 1, 1)],
                ..trong()
            }),
            "NAME_TOO_LONG"
        );
        assert_eq!(
            ma(&YeuCau {
                gio: vec![gio("a", 1, 1); 21],
                ..trong()
            }),
            "TOO_MANY"
        );
    }

    #[test]
    fn tep_ics() {
        let yc = YeuCau {
            gio: vec![gio("ông; nội, \\ A\r\nBEGIN:VEVENT", 10, 3)],
            le: true,
            ..trong()
        };
        let ds = danh_sach(&yc, HOM_NAY).unwrap();
        for kem in [KemBai::LienKet, KemBai::CaBai] {
            let t = ics(&ds, cach(kem), HOM_NAY).unwrap();
            assert!(t.starts_with("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n"));
            assert!(t.ends_with("END:VCALENDAR\r\n"));
            assert!(t.replace("\r\n", "").chars().all(|c| !c.is_control()));
            assert!(t.split("\r\n").all(|d| d.len() <= 75), "dòng quá 75 octet");
            // Tên có xuống dòng không chèn được sự kiện giả.
            let lien = t.replace("\r\n ", "");
            assert_eq!(
                lien.split("\r\n").filter(|d| *d == "BEGIN:VEVENT").count(),
                ds.len()
            );
            assert!(lien.contains("SUMMARY:Giỗ ông\\; nội\\, \\\\ A\\nBEGIN:VEVENT\r\n"));
            assert!(lien.contains("URL:https://vi.du/van-khan?bai=giao_thua&ngay=2027-02-05\r\n"));
            assert_eq!(lien.matches("TRIGGER:-P2DT16H").count(), ds.len());
            assert_eq!(lien.contains("Nam mô"), kem == KemBai::CaBai);
        }
        // Xuất lại thì UID giữ nguyên.
        let uid = |t: &str| -> Vec<String> {
            t.split("\r\n")
                .filter(|d| d.starts_with("UID:"))
                .map(str::to_owned)
                .collect()
        };
        let (a, b) = (
            ics(&ds, cach(KemBai::LienKet), HOM_NAY).unwrap(),
            ics(&ds, cach(KemBai::CaBai), HOM_NAY.cong(1)).unwrap(),
        );
        assert_eq!(uid(&a), uid(&b));
        let mut u = uid(&a);
        u.sort();
        u.dedup();
        assert_eq!(u.len(), ds.len());
    }
}
