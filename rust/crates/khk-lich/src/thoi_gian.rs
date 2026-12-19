//! Ngày giờ dân sự không múi giờ, tính bằng micro giây kể từ 1970-01-01 00:00.
//!
//! Chỉ đủ cho lịch KHK: đổi ngày ↔ số ngày, cộng trừ, in theo dạng `strftime` của Python.
//! Thuật toán đổi ngày theo H. Hinnant, "chrono-Compatible Low-Level Date Algorithms".

/// Số micro giây trong một giây.
pub const US_PER_SEC: i64 = 1_000_000;
/// Số micro giây trong một ngày.
pub const US_PER_DAY: i64 = 86_400 * US_PER_SEC;

/// Mốc thời gian không múi giờ (giờ địa phương hoặc UTC tùy ngữ cảnh), độ phân giải micro giây.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moc(i64);

/// Ngày dương lịch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ngay {
    /// Năm.
    pub nam: i32,
    /// Tháng 1..=12.
    pub thang: u32,
    /// Ngày 1..=31.
    pub ngay: u32,
}

/// Số ngày kể từ 1970-01-01 của một ngày dương lịch (lịch Gregory kéo dài).
pub fn so_ngay(nam: i32, thang: u32, ngay: u32) -> i64 {
    let y = i64::from(nam) - i64::from(thang <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(thang);
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(ngay) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Ngày dương lịch của số ngày kể từ 1970-01-01.
pub fn ngay_cua(so: i64) -> Ngay {
    let z = so + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    Ngay {
        nam: i32::try_from(y).expect("năm nằm trong i32 với mọi mốc của bảng tiết khí"),
        thang: u32::try_from(m).expect("tháng 1..=12"),
        ngay: u32::try_from(d).expect("ngày 1..=31"),
    }
}

/// Số ngày của tháng `thang` năm `nam`.
pub fn so_ngay_trong_thang(nam: i32, thang: u32) -> u32 {
    match thang {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let nhuan = (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0;
            if nhuan { 29 } else { 28 }
        }
    }
}

impl Ngay {
    /// Số ngày Julius (JDN) của ngày này, bằng `date.toordinal() + 1721425` của Python.
    pub fn jdn(self) -> i64 {
        so_ngay(self.nam, self.thang, self.ngay) + 2_440_588
    }

    /// Ngày kế tiếp sau `n` ngày.
    #[must_use]
    pub fn cong(self, n: i64) -> Ngay {
        ngay_cua(so_ngay(self.nam, self.thang, self.ngay) + n)
    }
}

impl Moc {
    /// Mốc từ ngày giờ; trả `None` khi ngày hoặc giờ không hợp lệ (như `datetime(...)` báo lỗi).
    pub fn tu_ngay_gio(
        nam: i32,
        thang: u32,
        ngay: u32,
        gio: u32,
        phut: u32,
        giay: u32,
    ) -> Option<Moc> {
        if !(1..=9999).contains(&nam)
            || !(1..=12).contains(&thang)
            || ngay == 0
            || ngay > so_ngay_trong_thang(nam, thang)
            || gio > 23
            || phut > 59
            || giay > 59
        {
            return None;
        }
        let giay_trong_ngay = i64::from(gio) * 3600 + i64::from(phut) * 60 + i64::from(giay);
        Some(Moc(
            so_ngay(nam, thang, ngay) * US_PER_DAY + giay_trong_ngay * US_PER_SEC
        ))
    }

    /// Mốc từ số micro giây kể từ 1970-01-01 00:00.
    pub const fn tu_micro(us: i64) -> Moc {
        Moc(us)
    }

    /// Số micro giây kể từ 1970-01-01 00:00.
    pub const fn micro(self) -> i64 {
        self.0
    }

    /// Cộng thêm `us` micro giây.
    #[must_use]
    pub const fn cong_micro(self, us: i64) -> Moc {
        Moc(self.0 + us)
    }

    /// Ngày dương lịch chứa mốc này.
    pub fn ngay(self) -> Ngay {
        ngay_cua(self.0.div_euclid(US_PER_DAY))
    }

    /// Giờ (0..=23) của mốc.
    pub fn gio(self) -> u32 {
        let s = self.0.rem_euclid(US_PER_DAY) / US_PER_SEC;
        u32::try_from(s / 3600).expect("giờ trong ngày nhỏ hơn 24")
    }

    fn gio_phut_giay(self) -> (i64, i64, i64) {
        let s = self.0.rem_euclid(US_PER_DAY) / US_PER_SEC;
        (s / 3600, s % 3600 / 60, s % 60)
    }

    /// Dạng `%Y-%m-%d %H:%M` của Python.
    pub fn ngay_gio_phut(self) -> String {
        let n = self.ngay();
        let (h, m, _) = self.gio_phut_giay();
        format!("{}-{:02}-{:02} {h:02}:{m:02}", n.nam, n.thang, n.ngay)
    }

    /// Dạng `%Y-%m-%d %H:%M:%S` của Python.
    pub fn ngay_gio_giay(self) -> String {
        let n = self.ngay();
        let (h, m, s) = self.gio_phut_giay();
        format!(
            "{}-{:02}-{:02} {h:02}:{m:02}:{s:02}",
            n.nam, n.thang, n.ngay
        )
    }

    /// Dạng `%Y-%m-%dT%H:%M:%SZ` (mốc UTC).
    pub fn iso_utc(self) -> String {
        let n = self.ngay();
        let (h, m, s) = self.gio_phut_giay();
        format!(
            "{}-{:02}-{:02}T{h:02}:{m:02}:{s:02}Z",
            n.nam, n.thang, n.ngay
        )
    }
}

/// Số micro giây của `timedelta(hours=h)` trong Python (làm tròn tới micro giây, nửa về chẵn).
pub fn micro_cua_gio(h: f64) -> Option<i64> {
    let us = (h * 3600.0 * 1e6).round_ties_even();
    if !us.is_finite() || us.abs() > 9.0e18 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "đã kiểm hữu hạn và nằm trong i64"
    )]
    Some(us as i64)
}

#[cfg(test)]
mod tests {
    use super::{Moc, Ngay, ngay_cua, so_ngay};

    #[test]
    fn doi_ngay_hai_chieu() {
        for so in -800_000..800_000 {
            let n = ngay_cua(so);
            assert_eq!(so_ngay(n.nam, n.thang, n.ngay), so);
        }
        assert_eq!(so_ngay(1970, 1, 1), 0);
        assert_eq!(so_ngay(2000, 3, 1), 11_017);
    }

    #[test]
    fn jdn_nhu_python() {
        // date(2000, 1, 1).toordinal() + 1721425 == 2451545
        let n = Ngay {
            nam: 2000,
            thang: 1,
            ngay: 1,
        };
        assert_eq!(n.jdn(), 2_451_545);
    }

    #[test]
    fn ngay_khong_hop_le() {
        assert!(Moc::tu_ngay_gio(2023, 2, 29, 0, 0, 0).is_none());
        assert!(Moc::tu_ngay_gio(2024, 2, 29, 0, 0, 0).is_some());
        assert!(Moc::tu_ngay_gio(0, 1, 1, 0, 0, 0).is_none());
    }

    #[test]
    fn in_dinh_dang() {
        let m = Moc::tu_ngay_gio(1990, 5, 15, 14, 30, 5).expect("ngày hợp lệ");
        assert_eq!(m.ngay_gio_phut(), "1990-05-15 14:30");
        assert_eq!(m.ngay_gio_giay(), "1990-05-15 14:30:05");
        assert_eq!(m.iso_utc(), "1990-05-15T14:30:05Z");
    }
}
