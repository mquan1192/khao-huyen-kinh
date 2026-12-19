//! Lịch KHK: 24 tiết khí, tháng tiết, tứ trụ (Bát Tự) và khoảng cách tới tiết.
//!
//! Bản Rust của `skills/khk-lich/scripts/khk_lich.py` (profile `KHK_LICH_TIET_KHI_JPL_V1`).
//!
//! - Tiết khí đọc từ bảng `skills/khk-lich/data/tiet_khi_utc.csv` (JPL DE440s), nhúng lúc build.
//! - Mọi phép so sánh với tiết làm trên giờ UTC tuyệt đối; múi giờ chỉ dùng để đổi giờ sinh.
//! - Fail-closed: ngoài 1900-2101, thiếu múi giờ cho năm trước 1976, sinh 23:xx mà chưa
//!   chọn quy tắc giờ Tý muộn, đều trả lỗi chứ không đoán.

pub mod am_lich;
pub mod thoi_gian;

use std::fmt;
use std::sync::OnceLock;

use serde::Serialize;

use crate::thoi_gian::{Moc, US_PER_DAY, US_PER_SEC, micro_cua_gio};

/// Mã profile, giống bản Python.
pub const PROFILE_ID: &str = "KHK_LICH_TIET_KHI_JPL_V1";
/// SHA-256 của bảng tiết khí; test kiểm bảng nhúng khớp số này.
pub const DATA_SHA256: &str = "2036ee093727af6377925cb7db5d958b36021ae4f7d4efa3d2fa32889773e518";
/// Năm nhỏ nhất của bảng.
pub const MIN_YEAR: i32 = 1900;
/// Năm lớn nhất của bảng.
pub const MAX_YEAR: i32 = 2101;
/// Từ năm này trở đi mặc định UTC+7; trước đó phải khai múi giờ.
pub const DEFAULT_TZ_FROM_YEAR: i32 = 1976;
/// Múi giờ mặc định.
pub const DEFAULT_UTC_OFFSET: f64 = 7.0;

/// Bảng tiết khí nhúng (CSV `longitude_deg,utc`).
pub const BANG_TIET_KHI: &str = include_str!("../../../../skills/khk-lich/data/tiet_khi_utc.csv");

const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
const STEMS_VI: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];
const BRANCHES_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];

/// Lỗi có mã, để người gọi báo lại thay vì đoán. `Display` in `MÃ: lời`, như `str(e)` của Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LichError {
    /// Mã lỗi, ví dụ `YEAR_OUT_OF_RANGE`.
    pub code: &'static str,
    /// Lời giải thích (không kèm mã).
    pub detail: String,
}

impl LichError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for LichError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for LichError {}

/// Một tiết khí: kinh độ Mặt Trời (độ) và thời điểm UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolarTerm {
    /// Kinh độ hoàng đạo, bội của 15.
    pub longitude: u16,
    /// Thời điểm UTC.
    pub utc: Moc,
}

/// Dạng JSON của một tiết khí (`SolarTerm.to_dict` của Python).
#[derive(Debug, Clone, Serialize)]
pub struct TermDict {
    /// Kinh độ hoàng đạo.
    pub longitude_deg: u16,
    /// Tên chữ Hán.
    pub han: &'static str,
    /// Tên tiếng Việt.
    pub vi: &'static str,
    /// Là tiết (節), không phải trung khí.
    pub is_jie: bool,
    /// `%Y-%m-%dT%H:%M:%SZ`.
    pub utc: String,
    /// Giờ địa phương `%Y-%m-%d %H:%M:%S`.
    pub local: String,
}

fn ten(longitude: u16) -> (&'static str, &'static str) {
    match longitude {
        315 => ("立春", "Lập Xuân"),
        330 => ("雨水", "Vũ Thủy"),
        345 => ("驚蟄", "Kinh Trập"),
        0 => ("春分", "Xuân Phân"),
        15 => ("清明", "Thanh Minh"),
        30 => ("穀雨", "Cốc Vũ"),
        45 => ("立夏", "Lập Hạ"),
        60 => ("小滿", "Tiểu Mãn"),
        75 => ("芒種", "Mang Chủng"),
        90 => ("夏至", "Hạ Chí"),
        105 => ("小暑", "Tiểu Thử"),
        120 => ("大暑", "Đại Thử"),
        135 => ("立秋", "Lập Thu"),
        150 => ("處暑", "Xử Thử"),
        165 => ("白露", "Bạch Lộ"),
        180 => ("秋分", "Thu Phân"),
        195 => ("寒露", "Hàn Lộ"),
        210 => ("霜降", "Sương Giáng"),
        225 => ("立冬", "Lập Đông"),
        240 => ("小雪", "Tiểu Tuyết"),
        255 => ("大雪", "Đại Tuyết"),
        270 => ("冬至", "Đông Chí"),
        285 => ("小寒", "Tiểu Hàn"),
        _ => ("大寒", "Đại Hàn"),
    }
}

impl SolarTerm {
    /// Là tiết (節): kinh độ 315, 345, 15, ... (cách 30°).
    pub fn is_jie(self) -> bool {
        (i32::from(self.longitude) - 315).rem_euclid(30) == 0
    }

    /// Dạng JSON theo múi giờ `utc_offset` (giờ).
    ///
    /// # Errors
    /// `OFFSET_INVALID` khi múi giờ không đổi được (Python báo `ValueError`).
    pub fn to_dict(self, utc_offset: f64) -> Result<TermDict, LichError> {
        let off = micro_cua_gio(utc_offset)
            .filter(|us| us.abs() < US_PER_DAY)
            .ok_or_else(|| LichError::new("OFFSET_INVALID", py_float(utc_offset)))?;
        let (han, vi) = ten(self.longitude);
        Ok(TermDict {
            longitude_deg: self.longitude,
            han,
            vi,
            is_jie: self.is_jie(),
            utc: self.utc.iso_utc(),
            local: self.utc.cong_micro(off).ngay_gio_giay(),
        })
    }
}

/// Toàn bộ tiết khí trong bảng, theo thời gian.
///
/// # Panics
/// Khi bảng nhúng hỏng; test `bang_khop_sha256` giữ cho việc này không xảy ra.
pub fn all_terms() -> &'static [SolarTerm] {
    static BANG: OnceLock<Vec<SolarTerm>> = OnceLock::new();
    BANG.get_or_init(|| {
        BANG_TIET_KHI
            .lines()
            .skip(1)
            .filter(|l| !l.is_empty())
            .map(|l| {
                let (lon, utc) = l.split_once(',').expect("dòng CSV có hai cột");
                SolarTerm {
                    longitude: lon.parse().expect("kinh độ là số"),
                    utc: doc_iso(utc).expect("thời điểm dạng %Y-%m-%dT%H:%M:%SZ"),
                }
            })
            .collect()
    })
}

fn doc_iso(s: &str) -> Option<Moc> {
    let b = s.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[19] != b'Z' {
        return None;
    }
    let so = |a: usize, z: usize| s.get(a..z)?.parse::<u32>().ok();
    Moc::tu_ngay_gio(
        i32::try_from(so(0, 4)?).ok()?,
        so(5, 7)?,
        so(8, 10)?,
        so(11, 13)?,
        so(14, 16)?,
        so(17, 19)?,
    )
}

/// 24 tiết khí có thời điểm UTC rơi vào năm dương lịch `year`.
///
/// # Errors
/// `YEAR_OUT_OF_RANGE` ngoài 1900-2101.
pub fn terms_in_year(year: i128) -> Result<Vec<SolarTerm>, LichError> {
    if !(i128::from(MIN_YEAR)..=i128::from(MAX_YEAR)).contains(&year) {
        return Err(LichError::new(
            "YEAR_OUT_OF_RANGE",
            format!("{year} ngoài {MIN_YEAR}-{MAX_YEAR}"),
        ));
    }
    Ok(all_terms()
        .iter()
        .copied()
        .filter(|t| i128::from(t.utc.ngay().nam) == year)
        .collect())
}

/// Đổi giờ địa phương sang UTC. Năm trước 1976 bắt buộc khai múi giờ.
///
/// # Errors
/// `UTC_OFFSET_REQUIRED`, `UTC_OFFSET_INVALID`, `YEAR_OUT_OF_RANGE`.
pub fn to_utc(local: Moc, utc_offset: Option<f64>) -> Result<(Moc, f64), LichError> {
    let offset = match utc_offset {
        Some(o) => o,
        None if local.ngay().nam < DEFAULT_TZ_FROM_YEAR => {
            return Err(LichError::new(
                "UTC_OFFSET_REQUIRED",
                format!(
                    "sinh trước {DEFAULT_TZ_FROM_YEAR}: múi giờ Việt Nam từng khác UTC+7, cần khai rõ"
                ),
            ));
        }
        None => DEFAULT_UTC_OFFSET,
    };
    if !(-12.0..=14.0).contains(&offset) {
        return Err(LichError::new("UTC_OFFSET_INVALID", py_float(offset)));
    }
    let off = micro_cua_gio(offset).expect("múi giờ trong -12..=14 đổi được ra micro giây");
    let utc = local.cong_micro(-off);
    let dau = Moc::tu_ngay_gio(MIN_YEAR, 2, 20, 0, 0, 0).expect("ngày cố định hợp lệ");
    let cuoi = Moc::tu_ngay_gio(MAX_YEAR, 12, 1, 0, 0, 0).expect("ngày cố định hợp lệ");
    if !(dau..=cuoi).contains(&utc) {
        return Err(LichError::new(
            "YEAR_OUT_OF_RANGE",
            format!("chỉ hỗ trợ khoảng {MIN_YEAR}-02-20 tới {MAX_YEAR}-12-01"),
        ));
    }
    Ok((utc, offset))
}

/// (tiết gần nhất đã qua, tiết kế tiếp), chỉ 12 tiết 節.
///
/// # Errors
/// `YEAR_OUT_OF_RANGE` khi thời điểm nằm ngoài bảng.
pub fn jie_around(utc: Moc) -> Result<(SolarTerm, SolarTerm), LichError> {
    let jie: Vec<SolarTerm> = all_terms().iter().copied().filter(|t| t.is_jie()).collect();
    let i = jie.partition_point(|t| t.utc <= utc);
    if i == 0 || i >= jie.len() {
        return Err(LichError::new(
            "YEAR_OUT_OF_RANGE",
            "không có tiết bao quanh thời điểm này trong bảng",
        ));
    }
    Ok((jie[i - 1], jie[i]))
}

fn lap_xuan_truoc(utc: Moc) -> SolarTerm {
    *all_terms()
        .iter()
        .rfind(|t| t.longitude == 315 && t.utc <= utc)
        .expect("to_utc chỉ nhận thời điểm sau Lập Xuân đầu bảng")
}

/// Một trụ can chi.
#[derive(Debug, Clone, Serialize)]
pub struct GanZhi {
    /// Can chi chữ Hán.
    pub han: String,
    /// Can chi tiếng Việt.
    pub vi: String,
    /// Can.
    pub stem: &'static str,
    /// Chi.
    pub branch: &'static str,
    /// Vị trí trong vòng 60.
    pub index60: usize,
}

/// Can chi của vị trí `index` trong vòng 60.
pub fn ganzhi(index: usize) -> GanZhi {
    let (s, b) = (index % 10, index % 12);
    GanZhi {
        han: format!("{}{}", STEMS[s], BRANCHES[b]),
        vi: format!("{} {}", STEMS_VI[s], BRANCHES_VI[b]),
        stem: STEMS[s],
        branch: BRANCHES[b],
        index60: index % 60,
    }
}

fn cycle_index(stem: usize, branch: usize) -> usize {
    (0..60)
        .find(|i| i % 10 == stem && i % 12 == branch)
        .expect("can và chi cùng tính chẵn lẻ")
}

fn idx(v: i64, m: i64) -> usize {
    usize::try_from(v.rem_euclid(m)).expect("phần dư không âm")
}

/// Quy tắc giờ Tý muộn (23:00-23:59).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LateZiRule {
    /// Trụ ngày tính sang ngày hôm sau.
    NextDay,
    /// Trụ ngày giữ ngày dân sự (phái 早晚子時).
    SameDay,
}

impl LateZiRule {
    /// Đọc từ chuỗi `next_day` / `same_day`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "next_day" => Some(Self::NextDay),
            "same_day" => Some(Self::SameDay),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::NextDay => "next_day",
            Self::SameDay => "same_day",
        }
    }
}

/// Đầu vào được ghi lại trong kết quả tứ trụ.
#[derive(Debug, Clone, Serialize)]
pub struct PillarsInput {
    /// Giờ địa phương `%Y-%m-%d %H:%M`.
    pub local: String,
    /// Múi giờ đã dùng.
    pub utc_offset: f64,
    /// Quy tắc giờ Tý muộn, chỉ có khi sinh 23:xx.
    pub late_zi_rule: Option<&'static str>,
}

/// Bốn trụ.
#[derive(Debug, Clone, Serialize)]
pub struct Pillars {
    /// Trụ năm.
    pub year: GanZhi,
    /// Trụ tháng.
    pub month: GanZhi,
    /// Trụ ngày.
    pub day: GanZhi,
    /// Trụ giờ.
    pub hour: GanZhi,
}

/// Hai tiết bao quanh.
#[derive(Debug, Clone, Serialize)]
pub struct JiePair {
    /// Tiết vừa qua.
    pub previous: TermDict,
    /// Tiết kế tiếp.
    pub next: TermDict,
}

/// Ranh giới của kết quả.
#[derive(Debug, Clone, Serialize)]
pub struct Boundaries {
    /// Chưa hiệu chỉnh giờ Mặt Trời thực.
    pub true_solar_time: &'static str,
    /// SHA-256 của bảng.
    pub data_sha256: &'static str,
    /// Loại quy tắc.
    pub rule_type: &'static str,
    /// Không phải lời dự đoán.
    pub predictive_claim: bool,
}

/// Kết quả tứ trụ.
#[derive(Debug, Clone, Serialize)]
pub struct FourPillars {
    /// Profile.
    pub profile: &'static str,
    /// Đầu vào.
    pub input: PillarsInput,
    /// Thời điểm UTC.
    pub utc: String,
    /// Bốn trụ.
    pub pillars: Pillars,
    /// `YANG` hoặc `YIN`.
    pub year_polarity: &'static str,
    /// Hai tiết bao quanh.
    pub jie: JiePair,
    /// Ranh giới.
    pub boundaries: Boundaries,
}

/// Tứ trụ theo tiết khí.
///
/// Trụ năm đổi tại Lập Xuân; trụ tháng đổi tại mỗi tiết 節 (Ngũ Hổ Độn); trụ giờ theo
/// Ngũ Thử Độn; trụ ngày theo ngày dân sự địa phương (JDN+49) mod 60. Sinh 23:00-23:59
/// phải chọn `late_zi_rule`.
///
/// # Errors
/// Như [`to_utc`], thêm `LATE_ZI_RULE_REQUIRED`.
pub fn four_pillars(
    local: Moc,
    utc_offset: Option<f64>,
    late_zi_rule: Option<LateZiRule>,
) -> Result<FourPillars, LichError> {
    let (utc, offset) = to_utc(local, utc_offset)?;
    let late_zi = local.gio() == 23;
    if late_zi && late_zi_rule.is_none() {
        return Err(LichError::new(
            "LATE_ZI_RULE_REQUIRED",
            "giờ từ 23:00 tới 23:59: cần chọn tính sang hôm sau (next_day) hoặc giữ ngày cũ (same_day)",
        ));
    }
    let (prev_jie, next_jie) = jie_around(utc)?;
    let year_num = i64::from(lap_xuan_truoc(utc).utc.ngay().nam);
    let year_idx = idx(year_num - 4, 60);

    let month_branch = (2 + idx(i64::from(prev_jie.longitude) - 315, 360) / 30) % 12;
    let first_month_stem = ((year_idx % 10) % 5 * 2 + 2) % 10;
    let month_stem =
        (first_month_stem + idx(i64::try_from(month_branch).unwrap_or(0) - 2, 12)) % 10;
    let month_idx = cycle_index(month_stem, month_branch);

    let civil = local.ngay();
    let hour_branch = usize::try_from(local.gio().div_ceil(2) % 12).expect("nhỏ hơn 12");
    let day_date = if late_zi && late_zi_rule == Some(LateZiRule::NextDay) {
        civil.cong(1)
    } else {
        civil
    };
    let day_idx = idx(day_date.jdn() + 49, 60);
    let stem_day_for_hour = if late_zi {
        idx(civil.cong(1).jdn() + 49, 10)
    } else {
        day_idx % 10
    };
    let hour_stem = (stem_day_for_hour % 5 * 2 + hour_branch) % 10;
    let hour_idx = cycle_index(hour_stem, hour_branch);

    Ok(FourPillars {
        profile: PROFILE_ID,
        input: PillarsInput {
            local: local.ngay_gio_phut(),
            utc_offset: offset,
            late_zi_rule: if late_zi {
                late_zi_rule.map(LateZiRule::as_str)
            } else {
                None
            },
        },
        utc: utc.iso_utc(),
        pillars: Pillars {
            year: ganzhi(year_idx),
            month: ganzhi(month_idx),
            day: ganzhi(day_idx),
            hour: ganzhi(hour_idx),
        },
        year_polarity: if year_idx.is_multiple_of(2) {
            "YANG"
        } else {
            "YIN"
        },
        jie: JiePair {
            previous: prev_jie.to_dict(offset)?,
            next: next_jie.to_dict(offset)?,
        },
        boundaries: Boundaries {
            true_solar_time: "NOT_APPLIED",
            data_sha256: DATA_SHA256,
            rule_type: "TRADITIONAL_RULE",
            predictive_claim: false,
        },
    })
}

/// Kết quả khoảng cách tới tiết để khởi đại vận.
#[derive(Debug, Clone, Serialize)]
pub struct DayunJie {
    /// Profile.
    pub profile: &'static str,
    /// `FORWARD` hoặc `REVERSE`.
    pub direction: &'static str,
    /// `YANG` hoặc `YIN`.
    pub year_polarity: &'static str,
    /// Số ngày (có phần lẻ), không làm tròn.
    pub days_to_relevant_jie: f64,
    /// Tiết dùng để đếm.
    pub relevant_jie: TermDict,
}

/// Giới tính cho đại vận.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sex {
    /// Nam.
    Male,
    /// Nữ.
    Female,
}

/// Số ngày từ giờ sinh tới tiết liên quan: thuận (dương nam, âm nữ) đếm tới tiết kế tiếp,
/// nghịch đếm lùi về tiết vừa qua.
///
/// # Errors
/// Như [`to_utc`].
pub fn days_to_relevant_jie(
    local: Moc,
    sex: Sex,
    utc_offset: Option<f64>,
) -> Result<DayunJie, LichError> {
    let (utc, offset) = to_utc(local, utc_offset)?;
    let (prev_jie, next_jie) = jie_around(utc)?;
    let yang = (i64::from(lap_xuan_truoc(utc).utc.ngay().nam) - 4).rem_euclid(2) == 0;
    let forward = (yang && sex == Sex::Male) || (!yang && sex == Sex::Female);
    let target = if forward { next_jie } else { prev_jie };
    let diff = (target.utc.micro() - utc.micro()).abs();
    #[expect(
        clippy::cast_precision_loss,
        reason = "hiệu nhỏ hơn 2^53 micro giây, đổi chính xác"
    )]
    let giay = diff as f64 / 1e6;
    Ok(DayunJie {
        profile: PROFILE_ID,
        direction: if forward { "FORWARD" } else { "REVERSE" },
        year_polarity: if yang { "YANG" } else { "YIN" },
        days_to_relevant_jie: giay / 86_400.0,
        relevant_jie: target.to_dict(offset)?,
    })
}

/// Số thực in như `repr(float)` của Python (dùng trong lời báo lỗi).
pub fn py_float(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let e = format!("{x:e}");
    let (mant, exp) = e.split_once('e').expect("dạng khoa học có chữ e");
    let exp: i32 = exp.parse().expect("số mũ là số nguyên");
    if (-4..16).contains(&exp) {
        let s = format!("{x}");
        if s.contains('.') { s } else { format!("{s}.0") }
    } else {
        format!("{mant}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    }
}

const _: () = assert!(US_PER_SEC == 1_000_000);

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::{BANG_TIET_KHI, DATA_SHA256, LateZiRule, all_terms, four_pillars, py_float};
    use crate::thoi_gian::Moc;

    #[test]
    fn bang_khop_sha256() {
        let h = Sha256::digest(BANG_TIET_KHI.as_bytes());
        let hex: String = h.iter().fold(String::new(), |mut acc, b| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{b:02x}");
            acc
        });
        assert_eq!(hex, DATA_SHA256);
        assert_eq!(all_terms().len(), 4848);
    }

    #[test]
    fn tu_tru_mau() {
        // Cùng ví dụ với skill: 1990-05-15 14:30, UTC+7 -> 庚午 辛巳 庚辰 癸未.
        let local = Moc::tu_ngay_gio(1990, 5, 15, 14, 30, 0).expect("ngày hợp lệ");
        let r = four_pillars(local, Some(7.0), None).expect("trong phạm vi bảng");
        let tru = [
            &r.pillars.year,
            &r.pillars.month,
            &r.pillars.day,
            &r.pillars.hour,
        ];
        let han: Vec<&str> = tru.iter().map(|g| g.han.as_str()).collect();
        assert_eq!(han, ["庚午", "辛巳", "庚辰", "癸未"]);
    }

    #[test]
    fn gio_ty_muon_can_quy_tac() {
        let local = Moc::tu_ngay_gio(2000, 1, 1, 23, 10, 0).expect("ngày hợp lệ");
        assert_eq!(
            four_pillars(local, None, None).err().map(|e| e.code),
            Some("LATE_ZI_RULE_REQUIRED")
        );
        assert!(four_pillars(local, None, Some(LateZiRule::SameDay)).is_ok());
    }

    #[test]
    fn so_thuc_nhu_python() {
        assert_eq!(py_float(7.0), "7.0");
        assert_eq!(py_float(15.5), "15.5");
        assert_eq!(py_float(1e20), "1e+20");
        assert_eq!(py_float(1.5e-5), "1.5e-05");
        assert_eq!(py_float(-100.0), "-100.0");
        assert_eq!(py_float(f64::NAN), "nan");
    }
}
