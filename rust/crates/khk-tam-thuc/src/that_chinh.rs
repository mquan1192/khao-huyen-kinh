//! Thất Chính Tứ Dư: vị trí 七政 và 羅 計 孛 trên hoàng đạo, 二十八宿, 十二次 và cung theo sách.
//!
//! Bản Rust của `skills/khk-tam-thuc/scripts/khk_qizheng.py`. Bảng hằng ngày
//! `qizheng_daily_lon.csv.gz` (JPL DE440s, 1920-2080) và bảng 距星 `juxing_lon.csv` nhúng lúc build.
//! Mọi phép tính số thực giữ đúng thứ tự của bản Python để kết quả trùng từng bit.

use std::io::Read;
use std::sync::OnceLock;

use khk_lich::thoi_gian::{Moc, US_PER_DAY, so_ngay};
use serde::Serialize;

use crate::so::{py_floordiv, py_mod, py_round};

/// Bảng kinh độ hằng ngày 00:00 UT (nén gzip), nhúng lúc build.
const DAILY_GZ: &[u8] =
    include_bytes!("../../../../skills/khk-tam-thuc/data/qizheng_daily_lon.csv.gz");
/// Bảng kinh độ hoàng đạo của 距星 mỗi 10 năm.
const JUXING_CSV: &str = include_str!("../../../../skills/khk-tam-thuc/data/juxing_lon.csv");

const BODIES: [&str; 7] = [
    "SUN", "MOON", "MERCURY", "VENUS", "MARS", "JUPITER", "SATURN",
];
const CANON: [&str; 28] = [
    "角", "亢", "氐", "房", "心", "尾", "箕", "斗", "牛", "女", "虛", "危", "室", "壁", "奎", "婁",
    "胃", "昴", "畢", "觜", "參", "井", "鬼", "柳", "星", "張", "翼", "軫",
];
const NEAR_BOUNDARY_DEG: f64 = 0.8;
const CUNG_SACH_EPOCH: f64 = 1281.0;
/// (chi, tú, độ cổ trong tú, kinh độ hoàng đạo năm 1281).
const CUNG_SACH: [(&str, &str, f64, f64); 12] = [
    ("丑", "斗", 3.7685, 273.856),
    ("子", "女", 2.0638, 301.946),
    ("亥", "危", 12.6491, 332.201),
    ("戌", "奎", 1.7363, 4.390),
    ("酉", "胃", 3.7456, 36.438),
    ("申", "畢", 6.8805, 65.797),
    ("未", "井", 8.3494, 93.530),
    ("午", "柳", 3.8680, 121.557),
    ("巳", "張", 15.2606, 151.804),
    ("辰", "軫", 10.0797, 184.271),
    ("卯", "氐", 1.1452, 216.350),
    ("寅", "尾", 3.0115, 245.996),
];
/// 十二次: (thứ, chi, cung).
const CI: [(&str, &str, &str); 12] = [
    ("星紀", "丑", "摩羯"),
    ("玄枵", "子", "寶瓶"),
    ("娵訾", "亥", "雙魚"),
    ("降婁", "戌", "白羊"),
    ("大梁", "酉", "金牛"),
    ("實沈", "申", "雙子"),
    ("鶉首", "未", "巨蟹"),
    ("鶉火", "午", "獅子"),
    ("鶉尾", "巳", "室女"),
    ("壽星", "辰", "天秤"),
    ("大火", "卯", "天蠍"),
    ("析木", "寅", "人馬"),
];

/// Quy ước tên 羅睺 / 計都.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuojiProfile {
    /// Từ cuối Đường–Tống: 羅睺 = giao điểm giáng, 計都 = giao điểm thăng (mặc định).
    TangSongMing,
    /// Theo 湯若望 (Thanh): 羅睺 = giao điểm thăng, 計都 = giao điểm giáng.
    QingShixian,
}

impl LuojiProfile {
    /// Đọc từ tên profile.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "TANG_SONG_MING" => Some(Self::TangSongMing),
            "QING_SHIXIAN" => Some(Self::QingShixian),
            _ => None,
        }
    }

    /// Tên profile.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TangSongMing => "TANG_SONG_MING",
            Self::QingShixian => "QING_SHIXIAN",
        }
    }

    /// Ghi chú của profile.
    pub fn note(self) -> &'static str {
        match self {
            Self::TangSongMing => {
                "từ cuối Đường–Tống: 羅睺 = giao điểm giáng (交初), 計都 = giao điểm thăng (交中)"
            }
            Self::QingShixian => {
                "theo 湯若望 (Thanh): 羅睺 = giao điểm thăng, 計都 = giao điểm giáng"
            }
        }
    }
}

/// Lỗi có mã của Thất Chính.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QizhengError {
    /// Mã.
    pub code: &'static str,
    /// Lời báo.
    pub message: &'static str,
}

const DATE_OUT_OF_RANGE: QizhengError = QizhengError {
    code: "DATE_OUT_OF_RANGE",
    message: "Thất Chính chỉ có bảng 1920–2080 (bỏ ngày đầu/cuối)",
};

/// Các dòng của bảng hằng ngày (đã bỏ tiêu đề), giải nén một lần.
fn daily_lines() -> &'static [&'static str] {
    static LINES: OnceLock<Vec<&'static str>> = OnceLock::new();
    static TEXT: OnceLock<String> = OnceLock::new();
    LINES.get_or_init(|| {
        let text = TEXT.get_or_init(|| {
            let mut s = String::with_capacity(4_800_000);
            flate2::read::GzDecoder::new(DAILY_GZ)
                .read_to_string(&mut s)
                .expect("bảng Thất Chính nhúng giải nén được");
            s
        });
        let mut lines = text.lines();
        let head = lines.next().unwrap_or_default();
        assert_eq!(
            head.trim_end_matches('\r'),
            "date,SUN,MOON,MERCURY,VENUS,MARS,JUPITER,SATURN",
            "bảng thất chính sai cột"
        );
        lines
            .filter(|l| !l.trim_end_matches('\r').is_empty())
            .collect()
    })
}

fn daily_row(i: usize) -> [f64; 7] {
    let line = daily_lines()[i].trim_end_matches('\r');
    let mut out = [0.0; 7];
    for (slot, x) in out.iter_mut().zip(line.split(',').skip(1)) {
        *slot = x.parse().expect("bảng Thất Chính là số");
    }
    out
}

struct Juxing {
    years: Vec<f64>,
    names: Vec<&'static str>,
    rows: Vec<Vec<f64>>,
}

fn juxing() -> &'static Juxing {
    static J: OnceLock<Juxing> = OnceLock::new();
    J.get_or_init(|| {
        let mut lines = JUXING_CSV.lines().map(|l| l.trim_end_matches('\r'));
        let head = lines.next().unwrap_or_default();
        let names: Vec<&'static str> = head.split(',').skip(1).collect();
        let mut years = Vec::new();
        let mut rows = Vec::new();
        for l in lines.filter(|l| !l.is_empty()) {
            let v: Vec<f64> = l
                .split(',')
                .map(|x| x.parse().expect("bảng 距星 là số"))
                .collect();
            // int(float(x)) của cột năm.
            years.push(v[0].trunc());
            rows.push(v[1..].to_vec());
        }
        Juxing { years, names, rows }
    })
}

fn unwrap4(vals: [f64; 4]) -> [f64; 4] {
    let mut out = [vals[0], 0.0, 0.0, 0.0];
    for k in 1..4 {
        let d = py_mod(vals[k] - out[k - 1] + 180.0, 360.0) - 180.0;
        out[k] = out[k - 1] + d;
    }
    out
}

/// Kinh độ 7 sao tại mốc UTC `utc_us` (micro giây kể từ 1970-01-01), nội suy Lagrange 4 điểm.
fn body_longitudes(utc_us: i64) -> Result<[f64; 7], QizhengError> {
    let day0 = so_ngay(1920, 1, 1) * US_PER_DAY;
    #[expect(
        clippy::cast_precision_loss,
        reason = "như total_seconds() của Python: chia hai số nguyên rồi làm tròn"
    )]
    let ngay_x = ((utc_us - day0) as f64 / 1e6) / 86_400.0;
    let fl = ngay_x.floor();
    let so_dong = daily_lines().len();
    #[expect(clippy::cast_precision_loss, reason = "số dòng bảng nhỏ hơn 2^53")]
    let n_f = so_dong as f64;
    if fl < 1.0 || fl + 2.0 >= n_f {
        return Err(DATE_OUT_OF_RANGE);
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "đã kiểm nằm trong bảng"
    )]
    let i = fl as usize;
    let phan_le = ngay_x - fl;
    let rows = [
        daily_row(i - 1),
        daily_row(i),
        daily_row(i + 1),
        daily_row(i + 2),
    ];
    let mut out = [0.0; 7];
    for (k, slot) in out.iter_mut().enumerate() {
        let p = unwrap4([rows[0][k], rows[1][k], rows[2][k], rows[3][k]]);
        let t = phan_le;
        let gia_tri = p[0] * (-t * (t - 1.0) * (t - 2.0) / 6.0)
            + p[1] * ((t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0)
            + p[2] * (-(t + 1.0) * t * (t - 2.0) / 2.0)
            + p[3] * ((t + 1.0) * t * (t - 1.0) / 6.0);
        *slot = py_mod(gia_tri, 360.0);
    }
    Ok(out)
}

fn body_speeds(utc_us: i64) -> Result<[f64; 7], QizhengError> {
    let six = 6 * 3_600_000_000;
    let a = body_longitudes(utc_us - six)?;
    let b = body_longitudes(utc_us + six)?;
    let mut out = [0.0; 7];
    for k in 0..7 {
        out[k] = (py_mod(b[k] - a[k] + 180.0, 360.0) - 180.0) * 2.0;
    }
    Ok(out)
}

fn jc(utc_us: i64) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "như timestamp() của Python: số micro giây nhỏ hơn 2^53 trong phạm vi bảng"
    )]
    let ts = utc_us as f64 / 1e6;
    let jd = ts / 86_400.0 + 2_440_587.5;
    (jd + 69.0 / 86_400.0 - 2_451_545.0) / 36_525.0
}

fn mean_node(utc_us: i64) -> f64 {
    let t = jc(utc_us);
    py_mod(
        125.044_547_9 - 1_934.136_289_1 * t + 0.002_075_4 * t.powf(2.0) + t.powf(3.0) / 467_441.0
            - t.powf(4.0) / 60_616_000.0,
        360.0,
    )
}

fn mean_apogee(utc_us: i64) -> f64 {
    let t = jc(utc_us);
    let perigee =
        83.353_246_5 + 4_069.013_728_7 * t - 0.010_320_0 * t.powf(2.0) - t.powf(3.0) / 80_053.0
            + t.powf(4.0) / 18_999_000.0;
    py_mod(perigee + 180.0, 360.0)
}

fn juxing_of_year(year_f: f64) -> Result<Vec<(&'static str, f64)>, QizhengError> {
    let j = juxing();
    let first = j.years[0];
    let last = j.years[j.years.len() - 1];
    if !(first <= year_f && year_f <= last) {
        return Err(QizhengError {
            code: "DATE_OUT_OF_RANGE",
            message: "ngoài bảng 距星",
        });
    }
    let i = (j.years.partition_point(|&y| y <= year_f) - 1).min(j.years.len() - 2);
    let f = (year_f - j.years[i]) / (j.years[i + 1] - j.years[i]);
    Ok(j.names
        .iter()
        .zip(j.rows[i].iter().zip(&j.rows[i + 1]))
        .map(|(&n, (&a, &b))| {
            (
                n,
                py_mod(a + (py_mod(b - a + 180.0, 360.0) - 180.0) * f, 360.0),
            )
        })
        .collect())
}

/// Tú chứa một kinh độ.
#[derive(Debug, Clone, Serialize)]
pub struct Mansion {
    /// Tú.
    pub xiu: &'static str,
    /// Tên Việt.
    pub vi: &'static str,
    /// Độ trong tú.
    pub degree_in: f64,
    /// Bề rộng tú.
    pub width: f64,
}

/// Tên Việt của tú.
pub fn xiu_vi(x: &str) -> &'static str {
    match x {
        "角" => "Giác",
        "亢" => "Cang",
        "氐" => "Đê",
        "房" => "Phòng",
        "心" => "Tâm",
        "尾" => "Vĩ",
        "箕" => "Cơ",
        "斗" => "Đẩu",
        "牛" => "Ngưu",
        "女" => "Nữ",
        "虛" => "Hư",
        "危" => "Nguy",
        "室" => "Thất",
        "壁" => "Bích",
        "奎" => "Khuê",
        "婁" => "Lâu",
        "胃" => "Vị",
        "昴" => "Mão",
        "畢" => "Tất",
        "觜" => "Chủy",
        "參" => "Sâm",
        "井" => "Tỉnh",
        "鬼" => "Quỷ",
        "柳" => "Liễu",
        "星" => "Tinh",
        "張" => "Trương",
        "翼" => "Dực",
        _ => "Chẩn",
    }
}

fn branch_vi(b: &str) -> &'static str {
    match b {
        "子" => "Tý",
        "丑" => "Sửu",
        "寅" => "Dần",
        "卯" => "Mão",
        "辰" => "Thìn",
        "巳" => "Tỵ",
        "午" => "Ngọ",
        "未" => "Mùi",
        "申" => "Thân",
        "酉" => "Dậu",
        "戌" => "Tuất",
        _ => "Hợi",
    }
}

fn sorted_by_lon(jx: &[(&'static str, f64)]) -> Vec<(&'static str, f64)> {
    let mut order = jx.to_vec();
    // sorted() của Python: ổn định, so bằng `<`.
    order.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    order
}

fn mansion(lon: f64, order: &[(&'static str, f64)]) -> Mansion {
    let k = order.partition_point(|&(_, v)| v <= lon);
    let i = if k == 0 { order.len() - 1 } else { k - 1 };
    let (name, start) = order[i];
    let nxt = order[(i + 1) % order.len()].1;
    let width = py_mod(nxt - start, 360.0);
    Mansion {
        xiu: name,
        vi: xiu_vi(name),
        degree_in: py_round(py_mod(lon - start, 360.0), 2),
        width: py_round(width, 2),
    }
}

/// Thứ (十二次) chứa một kinh độ.
#[derive(Debug, Clone, Serialize)]
pub struct Ci {
    /// Tên thứ.
    pub ci: &'static str,
    /// Chi.
    pub branch: &'static str,
    /// Cung (kèm chữ 宮).
    pub sign: String,
    /// Độ trong thứ.
    pub degree_in: f64,
}

fn ci_of(lon: f64) -> Ci {
    let k = py_floordiv(py_mod(lon - 270.0, 360.0), 30.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0..12"
    )]
    let (c, br, sign) = CI[(k as usize).min(11)];
    Ci {
        ci: c,
        branch: br,
        sign: format!("{sign}宮"),
        degree_in: py_round(py_mod(lon - 270.0, 30.0), 2),
    }
}

/// Cung theo độ tú của sách.
#[derive(Debug, Clone, Serialize)]
pub struct CungSach {
    /// Chi.
    pub branch: &'static str,
    /// Tên Việt của chi.
    pub branch_vi: &'static str,
    /// Tú mở cung.
    pub from_xiu: &'static str,
    /// Tên Việt của tú.
    pub from_xiu_vi: &'static str,
    /// Độ cổ trong tú.
    pub from_degree_co: f64,
    /// Độ trong cung.
    pub degree_in: f64,
    /// Sát ranh dưới 0,8°.
    pub near_boundary: bool,
    /// Cơ sở.
    pub basis: &'static str,
}

fn precession_deg(year_f: f64) -> f64 {
    let t = (year_f - 2000.0) / 100.0;
    (5_028.796_195 * t + 1.105_434_8 * t * t) / 3600.0
}

fn cung_sach(lon: f64, year_f: f64) -> CungSach {
    let shift = precession_deg(year_f) - precession_deg(CUNG_SACH_EPOCH);
    let starts: Vec<f64> = CUNG_SACH
        .iter()
        .map(|&(_, _, _, l0)| py_mod(l0 + shift, 360.0))
        .collect();
    // max(range(12), key=-(lon - start) % 360): phần tử lớn nhất đầu tiên.
    let mut k = 0;
    let mut best = -py_mod(lon - starts[0], 360.0);
    for (i, &s) in starts.iter().enumerate().skip(1) {
        let v = -py_mod(lon - s, 360.0);
        if v > best {
            best = v;
            k = i;
        }
    }
    let (b, x, d, _) = CUNG_SACH[k];
    let into = py_mod(lon - starts[k], 360.0);
    let left = py_mod(starts[(k + 1) % 12] - lon, 360.0);
    CungSach {
        branch: b,
        branch_vi: branch_vi(b),
        from_xiu: x,
        from_xiu_vi: xiu_vi(x),
        from_degree_co: d,
        degree_in: py_round(into, 2),
        near_boundary: into.min(left) < NEAR_BOUNDARY_DEG,
        basis: "SIDEREAL_SHOUSHI_HUANGDAO_XIUDU_1281",
    }
}

/// Một hàng trong bảng vị trí.
#[derive(Debug, Clone, Serialize)]
pub struct BodyRow {
    /// Khóa (`SUN`, …, `ASC_NODE`, `DESC_NODE`, `APOGEE`).
    pub key: &'static str,
    /// Tên Hán theo profile.
    pub han: &'static str,
    /// Kinh độ hoàng đạo, 4 số lẻ.
    pub longitude: f64,
    /// Thứ.
    pub ci: Ci,
    /// Cung theo sách.
    pub cung_sach: CungSach,
    /// Tú.
    pub mansion: Mansion,
    /// Tên Việt (chỉ 7 sao).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vi: Option<&'static str>,
    /// Tốc độ độ/ngày (chỉ 7 sao).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_deg_per_day: Option<f64>,
    /// Nghịch hành (chỉ 7 sao).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retrograde: Option<bool>,
    /// Ghi chú thiên văn (chỉ 4 điểm ảo).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub astronomy: Option<String>,
}

/// Kết quả `chart()`.
#[derive(Debug, Clone, Serialize)]
pub struct Chart {
    /// Mười hàng.
    pub bodies: Vec<BodyRow>,
    /// Profile tên 羅 計.
    pub luoji_profile: &'static str,
    /// Ghi chú profile.
    pub luoji_note: &'static str,
    /// Thứ tự 28 tú theo kinh độ của ngày, khởi từ 角.
    pub mansion_order_of_date: Vec<&'static str>,
    /// Thứ tự đó trùng thứ tự kinh điển.
    pub mansion_order_matches_canon: bool,
}

fn body_han(key: &str) -> &'static str {
    match key {
        "SUN" => "太陽",
        "MOON" => "太陰",
        "MERCURY" => "水星",
        "VENUS" => "金星",
        "MARS" => "火星",
        "JUPITER" => "木星",
        "SATURN" => "土星",
        "ASC_NODE" => "升交點",
        "DESC_NODE" => "降交點",
        _ => "月孛",
    }
}

fn body_vi(key: &str) -> &'static str {
    match key {
        "SUN" => "Thái Dương",
        "MOON" => "Thái Âm",
        "MERCURY" => "Thủy tinh",
        "VENUS" => "Kim tinh",
        "MARS" => "Hỏa tinh",
        "JUPITER" => "Mộc tinh",
        _ => "Thổ tinh",
    }
}

/// Lá số Thất Chính tại mốc `local` (giờ địa phương) với múi giờ `offset_us` (micro giây).
///
/// # Errors
/// `DATE_OUT_OF_RANGE` ngoài bảng 1920-2080 (bỏ ngày đầu, cuối) hoặc ngoài bảng 距星.
pub fn chart(local: Moc, offset_us: i64, profile: LuojiProfile) -> Result<Chart, QizhengError> {
    let utc_us = local.micro() - offset_us;
    let lon = body_longitudes(utc_us)?;
    let spd = body_speeds(utc_us)?;
    let asc = mean_node(utc_us);
    let desc = py_mod(asc + 180.0, 360.0);
    let apogee = mean_apogee(utc_us);
    let ngay = local.ngay();
    let yday = so_ngay(ngay.nam, ngay.thang, ngay.ngay) - so_ngay(ngay.nam, 1, 1) + 1;
    #[expect(clippy::cast_precision_loss, reason = "số ngày trong năm nhỏ")]
    let year_f = f64::from(ngay.nam) + (yday - 1) as f64 / 365.25;
    let jx = juxing_of_year(year_f)?;
    let order = sorted_by_lon(&jx);
    let (la, ke) = match profile {
        LuojiProfile::TangSongMing => ("DESC_NODE", "ASC_NODE"),
        LuojiProfile::QingShixian => ("ASC_NODE", "DESC_NODE"),
    };
    let keys = BODIES
        .iter()
        .copied()
        .chain(["ASC_NODE", "DESC_NODE", "APOGEE"]);
    let mut rows = Vec::with_capacity(10);
    for (idx, key) in keys.enumerate() {
        let l = match key {
            "ASC_NODE" => asc,
            "DESC_NODE" => desc,
            "APOGEE" => apogee,
            _ => lon[idx],
        };
        let han = if key == la {
            "羅睺"
        } else if key == ke {
            "計都"
        } else {
            body_han(key)
        };
        let body = idx < 7;
        rows.push(BodyRow {
            key,
            han,
            longitude: py_round(l, 4),
            ci: ci_of(l),
            cung_sach: cung_sach(l, year_f),
            mansion: mansion(l, &order),
            vi: body.then(|| body_vi(key)),
            speed_deg_per_day: body.then(|| py_round(spd[idx], 4)),
            retrograde: body.then(|| spd[idx] < 0.0),
            astronomy: (!body).then(|| {
                let s = if key == "APOGEE" {
                    " (viễn điểm trung bình)"
                } else {
                    " trung bình"
                };
                format!("{}{s}", body_han(key))
            }),
        });
    }
    let names: Vec<&'static str> = order.iter().map(|&(n, _)| n).collect();
    let start = names.iter().position(|&n| n == "角").unwrap_or(0);
    let mut seq = names[start..].to_vec();
    seq.extend_from_slice(&names[..start]);
    let matches = seq == CANON;
    Ok(Chart {
        bodies: rows,
        luoji_profile: profile.as_str(),
        luoji_note: profile.note(),
        mansion_order_of_date: seq,
        mansion_order_matches_canon: matches,
    })
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::{DAILY_GZ, JUXING_CSV, LuojiProfile, chart, daily_lines};
    use khk_lich::thoi_gian::Moc;

    fn hex(b: &[u8]) -> String {
        Sha256::digest(b).iter().fold(String::new(), |mut acc, x| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{x:02x}");
            acc
        })
    }

    #[test]
    fn bang_nhung_dung() {
        assert_eq!(
            hex(DAILY_GZ),
            "be29ce795c7e5baa2502481b333bea0790b29932d21ccd740fa5f0204b945dc1"
        );
        assert_eq!(
            hex(JUXING_CSV.as_bytes()),
            "81f54e1523031417cac7820864898cdf3e1187781c98cc7faf05c929a5a6d2b5"
        );
        assert_eq!(daily_lines().len(), 58_806);
    }

    #[test]
    fn la_so_mau() {
        let local = Moc::tu_ngay_gio(2026, 11, 22, 9, 30, 0).expect("ngày hợp lệ");
        let c = chart(local, 7 * 3_600_000_000, LuojiProfile::TangSongMing).expect("trong bảng");
        assert_eq!(c.bodies.len(), 10);
        assert_eq!(c.bodies[0].key, "SUN");
        // Mặt Trời ngày 22/11 ở khoảng 240° (Tiểu Tuyết).
        assert!((c.bodies[0].longitude - 240.0).abs() < 1.0);
        assert_eq!(c.bodies[8].han, "羅睺");
    }

    #[test]
    fn ngoai_bang() {
        let local = Moc::tu_ngay_gio(1919, 6, 1, 0, 0, 0).expect("ngày hợp lệ");
        assert!(chart(local, 0, LuojiProfile::QingShixian).is_err());
    }
}
