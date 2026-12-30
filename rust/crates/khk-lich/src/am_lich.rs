//! Âm lịch Việt Nam (UTC+7), bản Rust của `vn_lunar.py`.
//!
//! Thuật toán trăng mới và tiết khí xấp xỉ theo Hồ Ngọc Đức (dựa trên Meeus), profile
//! `VN_AMLICH_UTC7_V1`. Ngoài 1968-2100 thì từ chối thay vì đoán; 1900-1967 có profile riêng
//! tính ở kinh tuyến UTC+8 (`VN_AMLICH_UTC8_1900_1967_V1`). Ngày sinh dùng cặp hàm `*_1900`, tự chọn
//! profile theo năm. Ba tháng trước 1929 lấy theo lịch đã in ([`SOC_THEO_LICH_IN`]).
//!
//! Phép tính số thực giữ đúng thứ tự như bản Python để ra cùng kết quả.

use std::f64::consts::PI;
use std::fmt;

/// Profile chính.
pub const PROFILE_ID: &str = "VN_AMLICH_UTC7_V1";
/// Múi giờ của profile chính.
pub const TZ: f64 = 7.0;
/// Năm nhỏ nhất của profile chính.
pub const MIN_YEAR: i64 = 1968;
/// Năm lớn nhất của profile chính.
pub const MAX_YEAR: i64 = 2100;
/// Profile cho 1900-1967.
pub const PRE1968_PROFILE_ID: &str = "VN_AMLICH_UTC8_1900_1967_V1";
/// Năm nhỏ nhất của profile 1900-1967.
pub const PRE1968_MIN_YEAR: i64 = 1900;

/// Ngày Julius của ba mùng 1 mà múi UTC+8 cho muộn hơn lịch đã in một ngày: 18/11/1914, 04/02/1916,
/// 11/11/1920. Trước năm 1929 lịch in tính theo giờ Bắc Kinh địa phương (sớm hơn UTC+8 khoảng 14 phút),
/// Sóc ba tháng này rơi vào khoảng 14 phút đó. Bảng của Đài thiên văn Hồng Kông, lunar-python và lịch
/// tính ở giờ Hà Nội, Huế đều cho mùng 1 vào ngày trước.
const SOC_THEO_LICH_IN: [i64; 3] = [2_420_455, 2_420_898, 2_422_640];

const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

/// Lỗi đổi lịch: ngoài phạm vi profile (`CalendarRangeError`) hoặc ngày không tồn tại (`ValueError`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmLichError {
    /// Năm ngoài phạm vi của profile.
    NgoaiPhamVi(String),
    /// Ngày, tháng, tháng nhuận không tồn tại.
    KhongTonTai(String),
}

impl fmt::Display for AmLichError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NgoaiPhamVi(m) | Self::KhongTonTai(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for AmLichError {}

/// Ngày âm lịch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LunarDate {
    /// Năm âm lịch.
    pub year: i64,
    /// Tháng 1..=12.
    pub month: i64,
    /// Ngày 1..=30.
    pub day: i64,
    /// Tháng nhuận.
    pub is_leap: bool,
}

impl LunarDate {
    /// Can của năm.
    pub fn year_stem(self) -> &'static str {
        STEMS[idx(self.year - 4, 10)]
    }

    /// Chi của năm.
    pub fn year_branch(self) -> &'static str {
        BRANCHES[idx(self.year - 4, 12)]
    }
}

fn idx(v: i64, m: i64) -> usize {
    usize::try_from(v.rem_euclid(m)).expect("phần dư không âm")
}

/// Số ngày Julius của ngày dương (lịch Julius trước 15/10/1582, như bản Python).
pub fn jd_from_date(dd: i64, mm: i64, yy: i64) -> i64 {
    let a = (14 - mm).div_euclid(12);
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let jd = dd + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        - 32045;
    if jd < 2_299_161 {
        return dd + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - 32083;
    }
    jd
}

/// Ngày dương `(ngày, tháng, năm)` của số ngày Julius.
#[expect(
    clippy::many_single_char_names,
    reason = "giữ tên biến của thuật toán gốc để dễ đối chiếu"
)]
pub fn jd_to_date(jd: i64) -> (i64, i64, i64) {
    let (b, c) = if jd > 2_299_160 {
        let a = jd + 32044;
        let b = (4 * a + 3).div_euclid(146_097);
        (b, a - (b * 146_097).div_euclid(4))
    } else {
        (0, jd + 32082)
    };
    let d = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * d).div_euclid(4);
    let m = (5 * e + 2).div_euclid(153);
    let day = e - (153 * m + 2).div_euclid(5) + 1;
    let month = m + 3 - 12 * m.div_euclid(10);
    let year = b * 100 + d - 4800 + m.div_euclid(10);
    (day, month, year)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "k nhỏ (vài nghìn), đổi chính xác như float(k) của Python"
)]
fn new_moon(k: i64) -> f64 {
    let t = k as f64 / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let dr = PI / 180.0;
    let kf = k as f64;
    let mut jd1 = 2_415_020.759_33 + 29.530_588_68 * kf + 0.000_117_8 * t2 - 0.000_000_155 * t3;
    jd1 += 0.000_33 * ((166.56 + 132.87 * t - 0.009_173 * t2) * dr).sin();
    let m = 359.2242 + 29.105_356_08 * kf - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let mpr = 306.0253 + 385.816_918_06 * kf + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.2964 + 390.670_506_46 * kf - 0.001_652_8 * t2 - 0.000_002_39 * t3;
    let mut c1 = (0.1734 - 0.000_393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 = c1 - 0.4068 * (mpr * dr).sin() + 0.0161 * (dr * 2.0 * mpr).sin();
    c1 -= 0.0004 * (dr * 3.0 * mpr).sin();
    c1 = c1 + 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mpr)).sin();
    c1 = c1 - 0.0074 * (dr * (m - mpr)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 = c1 - 0.0004 * (dr * (2.0 * f - m)).sin() - 0.0006 * (dr * (2.0 * f + mpr)).sin();
    c1 = c1 + 0.0010 * (dr * (2.0 * f - mpr)).sin() + 0.0005 * (dr * (2.0 * mpr + m)).sin();
    let deltat = if t < -11.0 {
        0.001 + 0.000_839 * t + 0.000_226_1 * t2 - 0.000_008_45 * t3 - 0.000_000_081 * t * t3
    } else {
        -0.000_278 + 0.000_265 * t + 0.000_262 * t2
    };
    jd1 + c1 - deltat
}

fn floor_i64(x: f64) -> i64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "giá trị là số ngày Julius, nằm xa trong i64"
    )]
    let v = x.floor() as i64;
    v
}

fn new_moon_day(k: i64, tz: f64) -> i64 {
    let ngay = floor_i64(new_moon(k) + 0.5 + tz / 24.0);
    // Ở UTC+7 ba Sóc này đã rơi vào ngày trước nên không gặp danh sách.
    ngay - i64::from(SOC_THEO_LICH_IN.contains(&ngay))
}

fn sun_longitude(jdn: f64) -> f64 {
    let t = (jdn - 2_451_545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.529_10 + 35_999.050_30 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l0 = 280.466_45 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let mut dl = (1.914_600 - 0.004_817 * t - 0.000_014 * t2) * (dr * m).sin();
    dl += (0.019_993 - 0.000_101 * t) * (dr * 2.0 * m).sin() + 0.000_290 * (dr * 3.0 * m).sin();
    let lon = (l0 + dl) * dr;
    lon - PI * 2.0 * (lon / (PI * 2.0)).floor()
}

#[expect(clippy::cast_precision_loss, reason = "số ngày Julius nhỏ hơn 2^53")]
fn sun_sector(day_number: i64, tz: f64) -> i64 {
    floor_i64(sun_longitude(day_number as f64 - 0.5 - tz / 24.0) / PI * 6.0)
}

#[expect(clippy::cast_precision_loss, reason = "số ngày Julius nhỏ hơn 2^53")]
fn lunar_month_11(yy: i64, tz: f64) -> i64 {
    let off = jd_from_date(31, 12, yy) - 2_415_021;
    let k = floor_i64(off as f64 / 29.530_588_853);
    let nm = new_moon_day(k, tz);
    if sun_sector(nm, tz) >= 9 {
        new_moon_day(k - 1, tz)
    } else {
        nm
    }
}

#[expect(clippy::cast_precision_loss, reason = "số ngày Julius nhỏ hơn 2^53")]
fn leap_month_offset(a11: i64, tz: f64) -> i64 {
    let k = floor_i64((a11 as f64 - 2_415_021.076_998_695) / 29.530_588_853 + 0.5);
    let mut i = 1;
    let mut arc = sun_sector(new_moon_day(k + i, tz), tz);
    loop {
        let last = arc;
        i += 1;
        arc = sun_sector(new_moon_day(k + i, tz), tz);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

fn check_year(year: i64) -> Result<(), AmLichError> {
    if (MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Ok(());
    }
    Err(AmLichError::NgoaiPhamVi(format!(
        "năm {year} nằm ngoài phạm vi {MIN_YEAR}..{MAX_YEAR} của lịch {PROFILE_ID}; \
         QMystic chưa đổi lịch Việt Nam cho các năm ngoài phạm vi này"
    )))
}

/// Dương lịch sang âm lịch, profile UTC+7 (1968-2100).
///
/// # Errors
/// [`AmLichError::NgoaiPhamVi`] ngoài 1968-2100.
pub fn solar_to_lunar(dd: i64, mm: i64, yy: i64) -> Result<LunarDate, AmLichError> {
    check_year(yy)?;
    Ok(solar_to_lunar_tz(dd, mm, yy, TZ))
}

/// Âm lịch cho ngày dương 1900-1967, tính ở kinh tuyến UTC+8 (profile riêng); 1901-1967 khớp từng ngày
/// với bảng của Đài thiên văn Hồng Kông.
///
/// # Errors
/// [`AmLichError::NgoaiPhamVi`] ngoài 1900-1967.
pub fn solar_to_lunar_pre1968(dd: i64, mm: i64, yy: i64) -> Result<LunarDate, AmLichError> {
    if !(PRE1968_MIN_YEAR..MIN_YEAR).contains(&yy) {
        return Err(AmLichError::NgoaiPhamVi(format!(
            "năm {yy} nằm ngoài phạm vi {PRE1968_MIN_YEAR}..{} của lịch {PRE1968_PROFILE_ID}",
            MIN_YEAR - 1
        )));
    }
    Ok(solar_to_lunar_tz(dd, mm, yy, 8.0))
}

#[expect(clippy::cast_precision_loss, reason = "số ngày Julius nhỏ hơn 2^53")]
fn solar_to_lunar_tz(dd: i64, mm: i64, yy: i64, tz: f64) -> LunarDate {
    let day_number = jd_from_date(dd, mm, yy);
    let k = floor_i64((day_number as f64 - 2_415_021.076_998_695) / 29.530_588_853);
    let mut month_start = new_moon_day(k + 1, tz);
    if month_start > day_number {
        month_start = new_moon_day(k, tz);
    }
    if month_start > day_number {
        // k ước lượng theo tháng trung bình có thể dư một (ngày 19/04/1939), khi đó ngày âm ra 0.
        month_start = new_moon_day(k - 1, tz);
    }
    let mut a11 = lunar_month_11(yy, tz);
    let mut b11 = a11;
    let mut lunar_year;
    if a11 >= month_start {
        lunar_year = yy;
        a11 = lunar_month_11(yy - 1, tz);
    } else {
        lunar_year = yy + 1;
        b11 = lunar_month_11(yy + 1, tz);
    }
    let lunar_day = day_number - month_start + 1;
    let diff = (month_start - a11).div_euclid(29);
    let mut is_leap = false;
    let mut lunar_month = diff + 11;
    if b11 - a11 > 365 {
        let leap_diff = leap_month_offset(a11, tz);
        if diff >= leap_diff {
            lunar_month = diff + 10;
            if diff == leap_diff {
                is_leap = true;
            }
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    if lunar_month >= 11 && diff < 4 {
        lunar_year -= 1;
    }
    LunarDate {
        year: lunar_year,
        month: lunar_month,
        day: lunar_day,
        is_leap,
    }
}

/// Dương lịch sang âm lịch cho người sinh 1900-2100: 1900-1967 tính ở UTC+8, từ 1968 ở UTC+7. Trả
/// kèm mã profile đã dùng.
///
/// # Errors
/// [`AmLichError::NgoaiPhamVi`] ngoài 1900-2100.
pub fn solar_to_lunar_1900(
    dd: i64,
    mm: i64,
    yy: i64,
) -> Result<(LunarDate, &'static str), AmLichError> {
    if (PRE1968_MIN_YEAR..MIN_YEAR).contains(&yy) {
        return solar_to_lunar_pre1968(dd, mm, yy).map(|l| (l, PRE1968_PROFILE_ID));
    }
    solar_to_lunar(dd, mm, yy).map(|l| (l, PROFILE_ID))
}

/// Ngày âm theo lịch miền Nam (UTC+8) từ 1968 tới 30/04/1975, khi khác [`solar_to_lunar`]: 110 ngày
/// trong khoảng này, gồm Tết 1968 và 1969. `None` khi hai lịch như nhau hoặc ngoài khoảng.
pub fn lich_mien_nam_lech(dd: i64, mm: i64, yy: i64) -> Option<LunarDate> {
    if !((MIN_YEAR, 1, 1)..=(1975, 4, 30)).contains(&(yy, mm, dd)) {
        return None;
    }
    let nam = solar_to_lunar_tz(dd, mm, yy, 8.0);
    (nam != solar_to_lunar_tz(dd, mm, yy, TZ)).then_some(nam)
}

/// Âm lịch sang dương lịch `(ngày, tháng, năm)`.
///
/// # Errors
/// [`AmLichError::NgoaiPhamVi`] ngoài 1968-2100; [`AmLichError::KhongTonTai`] khi tháng nhuận
/// hoặc ngày 30 không có.
pub fn lunar_to_solar(am: LunarDate) -> Result<(i64, i64, i64), AmLichError> {
    check_year(am.year)?;
    let (dd, mm, yy) = lunar_to_solar_tz(am, TZ)?;
    khop(am, solar_to_lunar(dd, mm, yy)?)?;
    Ok((dd, mm, yy))
}

/// Âm lịch sang dương lịch cho người sinh 1900-2100, ngược của [`solar_to_lunar_1900`]: ngày dương
/// trước 1968 tính ở UTC+8, từ 01/01/1968 ở UTC+7 (cuối năm Đinh Mùi nằm trong tháng 1/1968).
///
/// # Errors
/// [`AmLichError::NgoaiPhamVi`] ngoài 1900-2100; [`AmLichError::KhongTonTai`] khi tháng nhuận
/// hoặc ngày 30 không có.
pub fn lunar_to_solar_1900(am: LunarDate) -> Result<(i64, i64, i64), AmLichError> {
    if !(PRE1968_MIN_YEAR..MIN_YEAR).contains(&am.year) {
        return lunar_to_solar(am);
    }
    let mut d = lunar_to_solar_tz(am, 8.0)?;
    if d.2 >= MIN_YEAR {
        d = lunar_to_solar_tz(am, TZ)?;
    }
    khop(am, solar_to_lunar_1900(d.0, d.1, d.2)?.0)?;
    Ok(d)
}

/// Đổi ngược lại phải ra đúng ngày âm ban đầu; không thì ngày đó không có (ngày 30 của tháng thiếu).
fn khop(am: LunarDate, lai: LunarDate) -> Result<(), AmLichError> {
    if am == lai {
        return Ok(());
    }
    Err(AmLichError::KhongTonTai(format!(
        "ngày âm lịch {}/{}/{}{} không tồn tại",
        am.day,
        am.month,
        am.year,
        if am.is_leap { " nhuận" } else { "" }
    )))
}

#[expect(clippy::cast_precision_loss, reason = "số ngày Julius nhỏ hơn 2^53")]
fn lunar_to_solar_tz(am: LunarDate, tz: f64) -> Result<(i64, i64, i64), AmLichError> {
    let LunarDate {
        year,
        month,
        day,
        is_leap,
    } = am;
    if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
        return Err(AmLichError::KhongTonTai(
            "tháng âm lịch phải từ 1 đến 12, ngày từ 1 đến 30".into(),
        ));
    }
    let (a11, b11) = if month < 11 {
        (lunar_month_11(year - 1, tz), lunar_month_11(year, tz))
    } else {
        (lunar_month_11(year, tz), lunar_month_11(year + 1, tz))
    };
    let k = floor_i64(0.5 + (a11 as f64 - 2_415_021.076_998_695) / 29.530_588_853);
    let mut off = month - 11;
    if off < 0 {
        off += 12;
    }
    if b11 - a11 > 365 {
        let leap_off = leap_month_offset(a11, tz);
        let mut leap_month = leap_off - 2;
        if leap_month < 0 {
            leap_month += 12;
        }
        if is_leap && month != leap_month {
            return Err(AmLichError::KhongTonTai(format!(
                "năm âm lịch {year} không nhuận tháng {month}"
            )));
        }
        if is_leap || off >= leap_off {
            off += 1;
        }
    } else if is_leap {
        return Err(AmLichError::KhongTonTai(format!(
            "năm âm lịch {year} không có tháng nhuận"
        )));
    }
    let month_start = new_moon_day(k + off, tz);
    Ok(jd_to_date(month_start + day - 1))
}

/// Cộng `n` ngày vào ngày dương.
pub fn add_days(dd: i64, mm: i64, yy: i64, n: i64) -> (i64, i64, i64) {
    jd_to_date(jd_from_date(dd, mm, yy) + n)
}

#[cfg(test)]
mod tests {
    use super::{
        AmLichError, LunarDate, PRE1968_PROFILE_ID, PROFILE_ID, add_days, lich_mien_nam_lech,
        lunar_to_solar, lunar_to_solar_1900, solar_to_lunar, solar_to_lunar_1900,
    };

    #[test]
    fn hai_chieu_1900_2100() {
        // Mọi ngày dương có năm âm từ 1900 đổi sang âm rồi đổi lại phải ra chính nó, kể cả tháng nhuận
        // và chỗ nối 31/12/1967, 01/01/1968.
        let (mut d, mut nhuan) = ((31, 1, 1900), 0);
        while d.2 <= 2100 {
            let (am, ma) = solar_to_lunar_1900(d.0, d.1, d.2).expect("trong phạm vi");
            assert!((1..=30).contains(&am.day), "{d:?} {am:?}");
            assert_eq!(ma == PRE1968_PROFILE_ID, d.2 < 1968, "{d:?}");
            assert_eq!(lunar_to_solar_1900(am), Ok(d), "{am:?}");
            nhuan += u32::from(am.is_leap);
            d = add_days(d.0, d.1, d.2, 1);
        }
        assert!(nhuan > 700, "{nhuan}");
    }

    /// Bảng đổi lịch của Đài thiên văn Hồng Kông (hko.gov.hk, tệp `T1901e.txt` đến `T1967e.txt`), năm âm
    /// 1901-1966: mùng 1 Tết (tháng x 100 + ngày), tháng nhuận (0 là không), các tháng đủ 30 ngày (bit 0 là
    /// tháng Giêng, kể cả tháng nhuận theo thứ tự).
    const BANG_HKO: [(i64, i64, u16); 66] = [
        (219, 0, 0x0752),
        (208, 0, 0x0ea5),
        (129, 5, 0x164a),
        (216, 0, 0x064b),
        (204, 0, 0x0a9b),
        (125, 4, 0x1556),
        (213, 0, 0x056a),
        (202, 0, 0x0b59),
        (122, 2, 0x1752),
        (210, 0, 0x0752),
        (130, 6, 0x1b25),
        (218, 0, 0x0b25),
        (206, 0, 0x0a4b),
        (126, 5, 0x14ab),
        (214, 0, 0x02ad),
        (203, 0, 0x056b),
        (123, 2, 0x0b69),
        (211, 0, 0x0da9),
        (201, 7, 0x1d92),
        (220, 0, 0x0e92),
        (208, 0, 0x0d25),
        (128, 5, 0x1a4d),
        (216, 0, 0x0a56),
        (205, 0, 0x02b6),
        (124, 4, 0x15b5),
        (213, 0, 0x06d4),
        (202, 0, 0x0ea9),
        (123, 2, 0x1e92),
        (210, 0, 0x0e92),
        (130, 6, 0x0d26),
        (217, 0, 0x052b),
        (206, 0, 0x0a57),
        (126, 5, 0x12b6),
        (214, 0, 0x0b5a),
        (204, 0, 0x06d4),
        (124, 3, 0x0ec9),
        (211, 0, 0x0749),
        (131, 7, 0x1693),
        (219, 0, 0x0a93),
        (208, 0, 0x052b),
        (127, 6, 0x0a5b),
        (215, 0, 0x0aad),
        (205, 0, 0x056a),
        (125, 4, 0x1b55),
        (213, 0, 0x0ba4),
        (202, 0, 0x0b49),
        (122, 2, 0x1a93),
        (210, 0, 0x0a95),
        (129, 7, 0x152d),
        (217, 0, 0x0536),
        (206, 0, 0x0aad),
        (127, 5, 0x15aa),
        (214, 0, 0x05b2),
        (203, 0, 0x0da5),
        (124, 3, 0x1d4a),
        (212, 0, 0x0d4a),
        (131, 8, 0x0a95),
        (218, 0, 0x0a97),
        (208, 0, 0x0556),
        (128, 6, 0x0ab5),
        (215, 0, 0x0ad5),
        (205, 0, 0x06d2),
        (125, 4, 0x0ea5),
        (213, 0, 0x0ea5),
        (202, 0, 0x064a),
        (121, 3, 0x0c97),
    ];

    #[test]
    fn khop_dai_thien_van_hong_kong_1901_1966() {
        let mut d = (19, 2, 1901);
        for ((tet, nhuan, du), nam) in BANG_HKO.into_iter().zip(1901..) {
            assert_eq!((d.1 * 100 + d.0, d.2), (tet, nam), "mùng 1 Tết");
            let mut thang: Vec<(i64, bool)> = (1..=12).map(|m| (m, false)).collect();
            if nhuan > 0 {
                let sau = usize::try_from(nhuan).expect("tháng nhỏ");
                thang.insert(sau, (nhuan, true));
            }
            for (k, (month, is_leap)) in thang.into_iter().enumerate() {
                for day in 1..=29 + i64::from(du >> k & 1) {
                    let (am, _) = solar_to_lunar_1900(d.0, d.1, d.2).expect("trong phạm vi");
                    let mong = LunarDate {
                        year: nam,
                        month,
                        day,
                        is_leap,
                    };
                    assert_eq!(am, mong, "{d:?}");
                    d = add_days(d.0, d.1, d.2, 1);
                }
            }
        }
        assert_eq!(d, (9, 2, 1967));
    }

    #[test]
    fn mien_nam_1968_1975() {
        let (mut d, mut lech) = ((1, 1, 1967), 0);
        while d.2 <= 1976 {
            lech += u32::from(lich_mien_nam_lech(d.0, d.1, d.2).is_some());
            d = add_days(d.0, d.1, d.2, 1);
        }
        assert_eq!(lech, 110);
    }

    #[test]
    fn tet_truoc_1968() {
        // Tết Giáp Thìn 13/02/1964, Tết Ất Tỵ 02/02/1965.
        for (d, nam) in [((13, 2, 1964), 1964), ((2, 2, 1965), 1965)] {
            let (l, ma) = solar_to_lunar_1900(d.0, d.1, d.2).expect("trong phạm vi");
            assert_eq!((l.year, l.month, l.day, l.is_leap), (nam, 1, 1, false));
            assert_eq!(ma, PRE1968_PROFILE_ID);
        }
        assert_eq!(
            solar_to_lunar_1900(17, 2, 2026).expect("trong phạm vi").1,
            PROFILE_ID
        );
        assert!(matches!(
            solar_to_lunar_1900(31, 12, 1899),
            Err(AmLichError::NgoaiPhamVi(_))
        ));
        // Năm 1964 không nhuận tháng 3; tháng âm không có ngày 31.
        for (month, day, is_leap) in [(3, 1, true), (1, 31, false)] {
            let am = LunarDate {
                year: 1964,
                month,
                day,
                is_leap,
            };
            assert!(matches!(
                lunar_to_solar_1900(am),
                Err(AmLichError::KhongTonTai(_))
            ));
        }
    }

    #[test]
    fn tet_2026() {
        // Tết Bính Ngọ: 17/02/2026.
        let l = solar_to_lunar(17, 2, 2026).expect("trong phạm vi");
        assert_eq!((l.year, l.month, l.day, l.is_leap), (2026, 1, 1, false));
        assert_eq!(l.year_stem(), "丙");
        assert_eq!(l.year_branch(), "午");
        assert_eq!(
            lunar_to_solar(LunarDate {
                year: 2026,
                month: 1,
                day: 1,
                is_leap: false
            }),
            Ok((17, 2, 2026))
        );
    }

    #[test]
    fn ngoai_pham_vi() {
        assert!(matches!(
            solar_to_lunar(1, 1, 1967),
            Err(AmLichError::NgoaiPhamVi(_))
        ));
        assert!(matches!(
            lunar_to_solar(LunarDate {
                year: 2026,
                month: 1,
                day: 1,
                is_leap: true
            }),
            Err(AmLichError::KhongTonTai(_))
        ));
    }
}
