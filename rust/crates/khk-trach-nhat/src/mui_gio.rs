//! Múi giờ theo `zoneinfo.ZoneInfo` của Python, đủ cho engine Trạch Nhật.
//!
//! Engine đổi 12:00 giờ địa phương sang UTC (tháng tiết lúc trưa) và đổi thời điểm giao tiết từ UTC
//! về ngày địa phương. Bản Rust giữ đúng cách `ZoneInfo` tra bảng chuyển giờ (`fold=0`), với:
//!
//! - `Asia/Ho_Chi_Minh`: bảng chuyển giờ của tzdata (LMT 7:06:30, +07, +08, +09, …, +07 từ 1975);
//! - `UTC`, `GMT` và các múi cố định `Etc/*` (`Etc/GMT-7` là UTC+7, theo quy ước POSIX).
//!
//! Tên khác mà máy chạy bản Python có thể có (ví dụ `Asia/Tokyo`) không được hỗ trợ: xem
//! `docs/rust/KHAC_BIET.md`.

/// Một múi giờ: độ lệch trước mốc đầu, các mốc chuyển (giây UTC, độ lệch sau mốc) và độ lệch sau mốc cuối.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MuiGio {
    truoc: i64,
    /// Mốc chuyển, giây UTC.
    moc_utc: Vec<i64>,
    /// Mốc theo giờ địa phương (`fold=0`): mốc UTC cộng độ lệch lớn hơn của hai bên mốc.
    moc_dia_phuong: Vec<i64>,
    /// Độ lệch sau từng mốc.
    lech: Vec<i64>,
    sau: i64,
}

/// Lỗi tra múi giờ, cùng phân loại với Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoiMuiGio {
    /// `ValueError` của `ZoneInfo` (khóa rỗng, đường dẫn tuyệt đối, có `..`).
    KhoaSai(String),
    /// `ZoneInfoNotFoundError` (Python sập).
    KhongCo(String),
}

/// Bảng chuyển giờ `Asia/Ho_Chi_Minh` (tzdata: `zoneinfo._common.load_data`), giây UTC và độ lệch sau mốc.
const HO_CHI_MINH: [(i64, i64); 10] = [
    (-2_004_073_590, 25_590),
    (-1_851_577_590, 25_200),
    (-852_105_600, 28_800),
    (-782_643_600, 32_400),
    (-767_869_200, 25_200),
    (-718_095_600, 28_800),
    (-457_772_400, 25_200),
    (-315_648_000, 28_800),
    (171_820_800, 25_200),
    (2_147_483_647, 25_200),
];
/// Độ lệch LMT trước mốc đầu tiên.
const HO_CHI_MINH_TRUOC: i64 = 25_590;
/// Chuỗi POSIX `<+07>-7` sau mốc cuối.
const HO_CHI_MINH_SAU: i64 = 25_200;

const UTC_TEN: [&str; 11] = [
    "UTC",
    "GMT",
    "Etc/UTC",
    "Etc/GMT",
    "Etc/UCT",
    "Etc/Universal",
    "Etc/Zulu",
    "Etc/Greenwich",
    "Etc/GMT0",
    "Etc/GMT+0",
    "Etc/GMT-0",
];

impl MuiGio {
    fn co_dinh(lech: i64) -> Self {
        Self {
            truoc: lech,
            moc_utc: Vec::new(),
            moc_dia_phuong: Vec::new(),
            lech: Vec::new(),
            sau: lech,
        }
    }

    fn bang(truoc: i64, chuyen: &[(i64, i64)], sau: i64) -> Self {
        let mut dp = Vec::with_capacity(chuyen.len());
        let mut lech_truoc = truoc;
        for &(utc, lech) in chuyen {
            dp.push(utc + lech_truoc.max(lech));
            lech_truoc = lech;
        }
        Self {
            truoc,
            moc_utc: chuyen.iter().map(|c| c.0).collect(),
            moc_dia_phuong: dp,
            lech: chuyen.iter().map(|c| c.1).collect(),
            sau,
        }
    }

    /// `Asia/Ho_Chi_Minh`, mặc định của CLI.
    pub fn ho_chi_minh() -> Self {
        Self::bang(HO_CHI_MINH_TRUOC, &HO_CHI_MINH, HO_CHI_MINH_SAU)
    }

    /// `ZoneInfo(ten)`.
    ///
    /// # Errors
    /// [`LoiMuiGio::KhoaSai`] khi Python báo `ValueError`; [`LoiMuiGio::KhongCo`] khi không có múi này.
    pub fn tim(ten: &str) -> Result<Self, LoiMuiGio> {
        kiem_khoa(ten)?;
        if ten == "Asia/Ho_Chi_Minh" {
            return Ok(Self::ho_chi_minh());
        }
        if UTC_TEN.contains(&ten) {
            return Ok(Self::co_dinh(0));
        }
        if let Some(so) = ten.strip_prefix("Etc/GMT")
            && let Some(dau) = so.chars().next()
            && (dau == '+' || dau == '-')
            && let Ok(n) = so[1..].parse::<i64>()
            && !so[1..].starts_with('0')
            && !so[1..].starts_with('+')
        {
            // POSIX: Etc/GMT+7 là UTC-7, Etc/GMT-14 là UTC+14.
            if dau == '+' && (1..=12).contains(&n) {
                return Ok(Self::co_dinh(-n * 3600));
            }
            if dau == '-' && (1..=14).contains(&n) {
                return Ok(Self::co_dinh(n * 3600));
            }
        }
        Err(LoiMuiGio::KhongCo(format!(
            "No time zone found with key {ten}"
        )))
    }

    /// Độ lệch (giây) của một giờ địa phương (`fold=0`), `ts` là số giây dân sự kể từ 1970-01-01.
    pub fn lech_dia_phuong(&self, ts: i64) -> i64 {
        self.tra(&self.moc_dia_phuong, ts)
    }

    /// Độ lệch (giây) tại một thời điểm UTC, `ts` là số giây UTC (đã làm tròn xuống).
    pub fn lech_utc(&self, ts: i64) -> i64 {
        self.tra(&self.moc_utc, ts)
    }

    /// `ZoneInfo` tra mốc: trước mốc đầu, sau mốc cuối, hoặc `bisect_right` giữa các mốc.
    fn tra(&self, moc: &[i64], ts: i64) -> i64 {
        match (moc.first(), moc.last()) {
            (Some(&dau), _) if ts < dau => self.truoc,
            (Some(_), Some(&cuoi)) if ts <= cuoi => {
                let idx = moc.partition_point(|&m| m <= ts);
                self.lech[idx - 1]
            }
            _ => self.sau,
        }
    }
}

/// `zoneinfo._tzpath._validate_tzfile_path`.
fn kiem_khoa(ten: &str) -> Result<(), LoiMuiGio> {
    if ten.starts_with('/') {
        return Err(LoiMuiGio::KhoaSai(format!(
            "ZoneInfo keys may not be absolute paths, got: {ten}"
        )));
    }
    let chuan = normpath(ten);
    if chuan.chars().count() != ten.chars().count() {
        return Err(LoiMuiGio::KhoaSai(format!(
            "ZoneInfo keys must be normalized relative paths, got: {ten}"
        )));
    }
    if !normpath(&format!("_/{chuan}")).starts_with("_/") {
        return Err(LoiMuiGio::KhoaSai(format!(
            "ZoneInfo keys must refer to subdirectories of TZPATH, got: {ten}"
        )));
    }
    Ok(())
}

/// `posixpath.normpath` cho đường dẫn tương đối.
fn normpath(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let mut out: Vec<&str> = Vec::new();
    for c in p.split('/') {
        if c.is_empty() || c == "." {
            continue;
        }
        if c != ".." || out.is_empty() || out.last() == Some(&"..") {
            out.push(c);
        } else {
            out.pop();
        }
    }
    let s = out.join("/");
    if s.is_empty() { ".".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::{LoiMuiGio, MuiGio};

    #[test]
    fn ho_chi_minh_qua_cac_thoi_ky() {
        let z = MuiGio::ho_chi_minh();
        // 1905-06-01 12:00 LMT; 1950-01-01 12:00 (+08); 2026-01-01 12:00 (+07); 2090 (sau mốc 2038).
        assert_eq!(z.lech_dia_phuong(-2_037_268_800), 25_590);
        assert_eq!(z.lech_dia_phuong(-631_108_800), 28_800);
        assert_eq!(z.lech_dia_phuong(1_767_268_800), 25_200);
        assert_eq!(z.lech_dia_phuong(3_786_825_600), 25_200);
        assert_eq!(z.lech_utc(-782_643_600), 32_400);
        assert_eq!(z.lech_utc(-782_643_601), 28_800);
    }

    #[test]
    fn khoa_nhu_zoneinfo() {
        assert!(matches!(MuiGio::tim(""), Err(LoiMuiGio::KhoaSai(_))));
        assert!(matches!(MuiGio::tim("/etc"), Err(LoiMuiGio::KhoaSai(_))));
        assert!(matches!(MuiGio::tim("../x"), Err(LoiMuiGio::KhoaSai(_))));
        assert!(matches!(MuiGio::tim("a//b"), Err(LoiMuiGio::KhoaSai(_))));
        assert!(matches!(MuiGio::tim("."), Err(LoiMuiGio::KhoaSai(_))));
        assert!(matches!(MuiGio::tim("Foo/Bar"), Err(LoiMuiGio::KhongCo(_))));
        assert!(matches!(
            MuiGio::tim("Etc/GMT+13"),
            Err(LoiMuiGio::KhongCo(_))
        ));
        assert_eq!(MuiGio::tim("Etc/GMT-7").map(|z| z.lech_utc(0)), Ok(25_200));
        assert_eq!(
            MuiGio::tim("Etc/GMT+12").map(|z| z.lech_utc(0)),
            Ok(-43_200)
        );
        assert_eq!(MuiGio::tim("UTC").map(|z| z.lech_utc(0)), Ok(0));
    }
}
