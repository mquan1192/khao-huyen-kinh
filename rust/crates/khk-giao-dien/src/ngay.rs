//! Ngày dương lịch dạng `YYYY-MM-DD`: đọc, thứ trong tuần, cách viết `dd/mm/yyyy`.

/// Một ngày dương lịch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NgayDuong {
    /// Năm.
    pub nam: i64,
    /// Tháng 1–12.
    pub thang: i64,
    /// Ngày 1–31.
    pub ngay: i64,
}

impl NgayDuong {
    /// Đọc `YYYY-MM-DD`; `None` khi sai dạng.
    pub fn doc(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let so = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
        let n = Self {
            nam: so(0, 4)?,
            thang: so(5, 7)?,
            ngay: so(8, 10)?,
        };
        ((1..=12).contains(&n.thang) && (1..=31).contains(&n.ngay)).then_some(n)
    }

    /// Số ngày kể từ 1970-01-01 (thuật toán `days_from_civil`).
    pub fn so_ngay(self) -> i64 {
        let y = if self.thang <= 2 {
            self.nam - 1
        } else {
            self.nam
        };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = self.thang;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.ngay - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Tên thứ: `Thứ Hai` … `Chủ nhật`.
    pub fn thu(self) -> &'static str {
        // 1970-01-01 là Thứ Năm.
        const THU: [&str; 7] = [
            "Thứ Năm",
            "Thứ Sáu",
            "Thứ Bảy",
            "Chủ nhật",
            "Thứ Hai",
            "Thứ Ba",
            "Thứ Tư",
        ];
        THU[usize::try_from(self.so_ngay().rem_euclid(7)).unwrap_or(0)]
    }

    /// `19/12/2026`.
    pub fn dd_mm_yyyy(self) -> String {
        format!("{:02}/{:02}/{}", self.ngay, self.thang, self.nam)
    }

    /// `19/12`.
    pub fn dd_mm(self) -> String {
        format!("{:02}/{:02}", self.ngay, self.thang)
    }
}

/// Số ngày từ `a` tới `b`.
pub fn cach(a: NgayDuong, b: NgayDuong) -> i64 {
    b.so_ngay() - a.so_ngay()
}

#[cfg(test)]
mod tests {
    use super::{NgayDuong, cach};

    #[test]
    fn thu_va_cach() {
        let a = NgayDuong::doc("2026-12-19").unwrap();
        assert_eq!(a.thu(), "Thứ Bảy");
        assert_eq!(NgayDuong::doc("2000-01-01").unwrap().thu(), "Thứ Bảy");
        assert_eq!(NgayDuong::doc("2027-01-01").unwrap().thu(), "Thứ Sáu");
        assert_eq!(cach(a, NgayDuong::doc("2027-01-30").unwrap()), 42);
        assert_eq!(a.dd_mm_yyyy(), "19/12/2026");
        assert_eq!(a.dd_mm(), "19/12");
        assert!(NgayDuong::doc("2026-13-01").is_none());
        assert!(NgayDuong::doc("2026/12/01").is_none());
    }
}
