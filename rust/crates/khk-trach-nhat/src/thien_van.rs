//! Lịch của engine: kinh độ Mặt Trời từ bảng tiết khí JPL (shim thay `swisseph`), tháng tiết lúc trưa,
//! và thời điểm giao các tiết mốc trong năm.
//!
//! Bản Rust của `skills/khk-trach-nhat/scripts/swisseph_kh_shim.py`, `CURRENT_RUN4204/CALENDAR/
//! modern_solar_terms.py`, `modern_calendar_state.py` và `CURRENT_RUN21954/CALENDAR/future_term_context_d3.py`.
//! Mọi phép số thực đi đúng thứ tự của Python (kể cả đổi qua lại số ngày Julius, làm tròn micro giây
//! nửa về chẵn), để tháng tiết và ngày giao tiết trùng từng micro giây với bản Python.

use khk_lich::all_terms;
use khk_lich::thoi_gian::{US_PER_DAY, US_PER_SEC, so_ngay};

use crate::mui_gio::MuiGio;

/// Lỗi lịch: bản Python báo `ValueError` (ngoài bảng tiết khí, khoảng tìm không chứa mốc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiLich(pub String);

const JD_UNIX: f64 = 2_440_587.5;
const US_PER_HOUR: i64 = 3_600 * US_PER_SEC;

/// `x % y` của Python với số thực.
pub(crate) fn py_mod(x: f64, y: f64) -> f64 {
    let m = x % y;
    if m == 0.0 {
        0.0_f64.copysign(y)
    } else if (y < 0.0) != (m < 0.0) {
        m + y
    } else {
        m
    }
}

/// `x // y` của Python với số thực (`float_divmod` của `CPython`).
fn py_floordiv(x: f64, y: f64) -> f64 {
    let m = x % y;
    let mut div = (x - m) / y;
    if m != 0.0 && ((y < 0.0) != (m < 0.0)) {
        div -= 1.0;
    }
    if div == 0.0 {
        return 0.0_f64.copysign(x / y);
    }
    let mut f = div.floor();
    if div - f > 0.5 {
        f += 1.0;
    }
    f
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "giá trị đã là số nguyên, nằm trong i64 với mọi mốc 1900-2101"
)]
fn so_nguyen(x: f64) -> i64 {
    x as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "micro giây 1900-2101 nhỏ hơn 2^53, đổi sang f64 không mất"
)]
fn thuc(x: i64) -> f64 {
    x as f64
}

/// Micro giây của `timedelta(hours=h)` theo đúng `accum()` và `delta_new()` của `CPython`.
#[expect(
    clippy::float_cmp,
    clippy::manual_midpoint,
    reason = "chép đúng phép so và phép tính của CPython"
)]
fn timedelta_gio(h: f64) -> i64 {
    let phan_nguyen = h.trunc();
    let phan_le = h - phan_nguyen;
    let mut x = so_nguyen(phan_nguyen) * US_PER_HOUR;
    if phan_le == 0.0 {
        return x;
    }
    let dnum = thuc(US_PER_HOUR) * phan_le;
    let nguyen2 = dnum.trunc();
    let du = dnum - nguyen2;
    x += so_nguyen(nguyen2);
    if du != 0.0 {
        let mut tron = du.round();
        if (tron - du).abs() == 0.5 {
            let le = if x & 1 == 1 { 1.0 } else { 0.0 };
            tron = 2.0 * ((du + le) * 0.5).round() - le;
        }
        x += so_nguyen(tron);
    }
    x
}

/// `datetime.fromtimestamp(t, timezone.utc)`: micro giây UTC, làm tròn nửa về chẵn.
fn tu_timestamp(t: f64) -> i64 {
    let nguyen = t.trunc();
    let mut le = ((t - nguyen) * 1e6).round_ties_even();
    let mut nguyen = nguyen;
    if le >= 1e6 {
        le -= 1e6;
        nguyen += 1.0;
    } else if le < 0.0 {
        le += 1e6;
        nguyen -= 1.0;
    }
    so_nguyen(nguyen) * US_PER_SEC + so_nguyen(le)
}

/// Kinh độ Mặt Trời (độ) lúc `utc_us`, qua đúng chuỗi `_jd_utc` → `julday` → `calc_ut` của engine và shim.
fn kinh_do(utc_us: i64) -> Result<f64, LoiLich> {
    let ngay = utc_us.div_euclid(US_PER_DAY);
    let trong_ngay = utc_us.rem_euclid(US_PER_DAY);
    let gio = trong_ngay / US_PER_HOUR;
    let phut = trong_ngay / (60 * US_PER_SEC) % 60;
    let giay = trong_ngay / US_PER_SEC % 60;
    let micro = trong_ngay % US_PER_SEC;
    let h = thuc(gio) + thuc(phut) / 60.0 + thuc(giay) / 3600.0 + thuc(micro) / 3_600_000_000.0;
    // julday: datetime(y, m, d, tzinfo=utc) + timedelta(hours=h), rồi .timestamp().
    let goc = ngay * US_PER_DAY + timedelta_gio(h);
    let jd = thuc(goc) / 1e6 / 86_400.0 + JD_UNIX;
    // calc_ut: datetime.fromtimestamp((jd - JD_UNIX) * 86400, utc).
    let utc = tu_timestamp((jd - JD_UNIX) * 86_400.0);
    let bang = all_terms();
    let i = bang.partition_point(|t| t.utc.micro() <= utc);
    if i == 0 || i >= bang.len() {
        return Err(LoiLich(
            "YEAR_OUT_OF_RANGE: ngoài bảng tiết khí 1900-2101".into(),
        ));
    }
    let (a, b) = (bang[i - 1], bang[i]);
    let frac = (thuc(utc - a.utc.micro()) / 1e6) / (thuc(b.utc.micro() - a.utc.micro()) / 1e6);
    let lon = py_mod(f64::from(a.longitude) + 15.0 * frac, 360.0);
    Ok(py_mod(lon, 360.0))
}

/// Tháng tiết 協紀 (1 = tháng 寅 từ 立春) lúc `utc_us` (`resolve_xjbf_solar_month`).
///
/// # Errors
/// Ngoài bảng tiết khí 1900-2101.
pub fn thang_tiet(utc_us: i64) -> Result<u8, LoiLich> {
    let lon = kinh_do(utc_us)?;
    let i = py_floordiv(py_mod(lon - 315.0, 360.0), 30.0);
    u8::try_from(so_nguyen(i) + 1).map_err(|_| LoiLich(format!("kinh độ lạ {lon}")))
}

fn sai_goc(lon: f64, dich: f64) -> f64 {
    py_mod(lon - dich + 180.0, 360.0) - 180.0
}

/// `find_longitude_crossing`: chia đôi 60 lần, micro giây UTC.
fn moc_qua(dau: i64, cuoi: i64, dich: f64) -> Result<i64, LoiLich> {
    let (mut a, mut b) = (dau, cuoi);
    let mut fa = sai_goc(kinh_do(a)?, dich);
    let fb = sai_goc(kinh_do(b)?, dich);
    if fa == 0.0 {
        return Ok(a);
    }
    if fb == 0.0 {
        return Ok(b);
    }
    if fa * fb > 0.0 {
        return Err(LoiLich(
            "interval does not bracket target longitude crossing".into(),
        ));
    }
    for _ in 0..60 {
        let m = a + nua(b - a);
        let fm = sai_goc(kinh_do(m)?, dich);
        if fa * fm <= 0.0 {
            b = m;
        } else {
            a = m;
            fa = fm;
        }
    }
    Ok(a + nua(b - a))
}

/// `timedelta / 2`: làm tròn nửa về chẵn.
fn nua(us: i64) -> i64 {
    let q = us.div_euclid(2);
    if us.rem_euclid(2) == 1 && q.rem_euclid(2) == 1 {
        q + 1
    } else {
        q
    }
}

/// Đổi giờ địa phương (micro giây dân sự kể từ 1970) sang UTC theo múi giờ (`fold=0`).
pub fn sang_utc(dia_phuong_us: i64, tz: &MuiGio) -> i64 {
    dia_phuong_us - tz.lech_dia_phuong(dia_phuong_us.div_euclid(US_PER_SEC)) * US_PER_SEC
}

/// Đổi UTC sang giờ địa phương (`datetime.astimezone`).
pub fn sang_dia_phuong(utc_us: i64, tz: &MuiGio) -> i64 {
    utc_us + tz.lech_utc(utc_us.div_euclid(US_PER_SEC)) * US_PER_SEC
}

/// Một tiết mốc trong năm: số thứ tự ngày (`date.toordinal()`) và chỉ số can chi của ngày giao tiết.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MocTiet {
    /// `date.toordinal()` của ngày giao tiết (giờ địa phương).
    pub ordinal: i64,
    /// Chỉ số can chi 0..60 của ngày đó.
    pub can_chi: i64,
}

/// Bảy tiết mốc mà engine dùng (立春, 春分, 立夏, 夏至, 立秋, 秋分, 立冬).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TietNam {
    /// 立春.
    pub lap_xuan: MocTiet,
    /// 春分.
    pub xuan_phan: MocTiet,
    /// 立夏.
    pub lap_ha: MocTiet,
    /// 夏至.
    pub ha_chi: MocTiet,
    /// 立秋.
    pub lap_thu: MocTiet,
    /// 秋分.
    pub thu_phan: MocTiet,
    /// 立冬.
    pub lap_dong: MocTiet,
}

/// Số ngày kể từ 1970-01-01 đổi sang `date.toordinal()`.
pub const ORDINAL_1970: i64 = 719_163;

/// Chỉ số can chi (0 = 甲子) của ngày dân sự (`(gregorian_jdn + 49) % 60`).
pub fn can_chi_ngay(so_ngay_1970: i64) -> i64 {
    (so_ngay_1970 + 2_440_588 + 49).rem_euclid(60)
}

/// `term_anchors(year, tz)`.
///
/// # Errors
/// Ngoài bảng tiết khí, hoặc khoảng ±5 ngày không chứa mốc (Python báo `ValueError`).
pub fn tiet_nam(nam: i32, tz: &MuiGio) -> Result<TietNam, LoiLich> {
    let mot = |thang: u32, ngay: u32, dich: f64| -> Result<MocTiet, LoiLich> {
        let trua = so_ngay(nam, thang, ngay) * US_PER_DAY + 12 * US_PER_HOUR;
        let dau = sang_utc(trua - 5 * US_PER_DAY, tz);
        let cuoi = sang_utc(trua + 5 * US_PER_DAY, tz);
        let qua = moc_qua(dau, cuoi, dich)?;
        let ngay_dp = sang_dia_phuong(qua, tz).div_euclid(US_PER_DAY);
        Ok(MocTiet {
            ordinal: ngay_dp + ORDINAL_1970,
            can_chi: can_chi_ngay(ngay_dp),
        })
    };
    Ok(TietNam {
        lap_xuan: mot(2, 4, 315.0)?,
        xuan_phan: mot(3, 20, 0.0)?,
        lap_ha: mot(5, 5, 45.0)?,
        ha_chi: mot(6, 21, 90.0)?,
        lap_thu: mot(8, 7, 135.0)?,
        thu_phan: mot(9, 23, 180.0)?,
        lap_dong: mot(11, 7, 225.0)?,
    })
}

#[cfg(test)]
mod tests {
    use khk_lich::thoi_gian::{US_PER_DAY, so_ngay};

    use super::{ORDINAL_1970, py_floordiv, py_mod, sang_utc, thang_tiet, tiet_nam, timedelta_gio};
    use crate::mui_gio::MuiGio;

    #[test]
    fn phep_so_nhu_python() {
        assert_eq!(py_mod(-15.0, 360.0), 345.0);
        assert_eq!(py_floordiv(345.0, 30.0), 11.0);
        assert_eq!(timedelta_gio(1.5), 5_400_000_000);
        assert_eq!(timedelta_gio(0.0), 0);
    }

    #[test]
    fn thang_theo_tiet_lap_xuan_2024() {
        // Lập Xuân 2024 = 2024-02-04 16:27 giờ Hà Nội: trưa hôm đó vẫn tháng 12, hôm sau tháng 1.
        let z = MuiGio::ho_chi_minh();
        let trua = |d: u32| sang_utc(so_ngay(2024, 2, d) * US_PER_DAY + 12 * 3_600_000_000, &z);
        assert_eq!(thang_tiet(trua(4)), Ok(12));
        assert_eq!(thang_tiet(trua(5)), Ok(1));
    }

    #[test]
    fn lap_xuan_2024_la_ngay_4_thang_2() {
        let z = MuiGio::ho_chi_minh();
        let t = tiet_nam(2024, &z).expect("trong bảng");
        assert_eq!(t.lap_xuan.ordinal, so_ngay(2024, 2, 4) + ORDINAL_1970);
    }
}
