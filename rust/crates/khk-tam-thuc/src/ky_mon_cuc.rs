//! Kỳ Môn: định tiết cho từng khối 15 ngày theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏).
//!
//! Bản Rust của `skills/khk-tam-thuc/scripts/khk_qimen_ju.py`. Ngày tính bằng số ngày kể từ
//! 1970-01-01 (`khk_lich::thoi_gian::so_ngay`).

use khk_lich::SolarTerm;
use khk_lich::thoi_gian::{US_PER_DAY, ngay_cua, so_ngay};

use crate::ky_mon::{Relation, Yuan};

/// Ngưỡng đặt nhuận mặc định của KHK (cách 8 ngày lịch, theo ví dụ năm 丙戌 trong 遁甲演義).
pub const ZHIRUN_MIN_DAYS: i64 = 8;

/// Kinh độ của 芒種 và 大雪, hai tiết duy nhất được đặt nhuận.
const ZHIRUN_LONGITUDES: [u16; 2] = [75, 255];

/// Khối 15 ngày chứa một ngày.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    /// Chỉ số tiết dùng cho khối, trong bảng tiết khí.
    pub term: SolarTerm,
    /// Siêu, chính thụ, tiếp hay nhuận.
    pub kind: Relation,
    /// Số ngày phù đầu tới trước tiết (âm khi tiếp khí).
    pub lead_days: i64,
    /// Ngày mở khối (số ngày kể từ 1970-01-01).
    pub block_start: i64,
    /// Nguyên của ngày trong khối.
    pub yuan: Yuan,
}

/// Lỗi "ngoài phạm vi bảng khối siêu tiếp" (Python báo `ValueError`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfRange;

fn idx60(day: i64) -> i64 {
    // date.toordinal() + 1721425 + 49 == JDN + 49
    (day + 2_440_588 + 49).rem_euclid(60)
}

/// Danh sách (ngày mở khối, (chỉ số tiết, loại, số ngày lệch)) như `_blocks` của Python.
fn blocks(terms: &[SolarTerm], offset_us: i64, min_days: i64) -> Vec<(i64, usize, Relation, i64)> {
    let tdate: Vec<i64> = terms
        .iter()
        .map(|t| t.utc.cong_micro(offset_us).micro().div_euclid(US_PER_DAY))
        .collect();
    let Some(mut i) = terms
        .iter()
        .position(|t| ZHIRUN_LONGITUDES.contains(&t.longitude))
    else {
        return Vec::new();
    };
    let mut start = tdate[i] - idx60(tdate[i]) % 15;
    let mut out = Vec::with_capacity(terms.len() + 32);
    while i < terms.len() {
        let d = tdate[i] - start;
        let kind = match d.cmp(&0) {
            std::cmp::Ordering::Greater => Relation::Chao,
            std::cmp::Ordering::Equal => Relation::ZhengShou,
            std::cmp::Ordering::Less => Relation::Jie,
        };
        out.push((start, i, kind, d));
        start += 15;
        if ZHIRUN_LONGITUDES.contains(&terms[i].longitude) && d >= min_days {
            out.push((start, i, Relation::Run, d - 15));
            start += 15;
        }
        i += 1;
    }
    out
}

/// Khối 15 ngày chứa `day` (ngày của trụ ngày, giờ địa phương), `offset_us` là múi giờ bằng micro giây.
///
/// # Errors
/// [`OutOfRange`] khi ngày nằm ngoài chuỗi khối hoặc trong ba năm đầu bảng.
pub fn block_for(
    day: i64,
    terms: &[SolarTerm],
    offset_us: i64,
    min_days: i64,
) -> Result<Block, OutOfRange> {
    let b = blocks(terms, offset_us, min_days);
    let k = b.partition_point(|x| x.0 <= day);
    let first_year = terms.first().map_or(i32::MIN, |t| t.utc.ngay().nam);
    let last = b.last().ok_or(OutOfRange)?;
    if k == 0 || day >= last.0 + 15 || ngay_cua(day).nam < first_year.saturating_add(3) {
        return Err(OutOfRange);
    }
    let (start, ti, kind, lead) = b[k - 1];
    Ok(Block {
        term: terms[ti],
        kind,
        lead_days: lead,
        block_start: start,
        yuan: Yuan::from_index((day - start) / 5),
    })
}

/// Số ngày kể từ 1970-01-01 của một ngày dương lịch (tiện cho người gọi).
pub fn day_number(nam: i32, thang: u32, ngay: u32) -> i64 {
    so_ngay(nam, thang, ngay)
}

#[cfg(test)]
mod tests {
    use khk_lich::SolarTerm;
    use khk_lich::thoi_gian::{Moc, US_PER_DAY};

    use super::{ZHIRUN_MIN_DAYS, block_for, day_number, idx60};
    use crate::ky_mon::{Relation, Yuan};

    /// 芒種 tới 大雪, theo kinh độ.
    const TEN: [u16; 13] = [
        75, 90, 105, 120, 135, 150, 165, 180, 195, 210, 225, 240, 255,
    ];

    fn jimao() -> i64 {
        day_number(2026, 12, 31)
    }

    /// Bảng tiết giả như `_fake` của test Python: tiết đầu sau ngày mở khối `lead` ngày, cách đều `step` ngày.
    fn fake(lead: i64, step: i64) -> Vec<SolarTerm> {
        let t0 = (jimao() + lead) * US_PER_DAY + 10 * 3_600_000_000;
        let mut out = vec![SolarTerm {
            longitude: 60,
            utc: Moc::tu_micro(t0 - 1500 * US_PER_DAY),
        }];
        for (i, lon) in (0_i64..).zip(TEN) {
            out.push(SolarTerm {
                longitude: lon,
                utc: Moc::tu_micro(t0 + step * i * US_PER_DAY),
            });
        }
        out
    }

    fn seq(terms: &[SolarTerm], n: i64, min_days: i64) -> Vec<(u16, Relation, i64)> {
        (0..n)
            .map(|k| {
                let b = block_for(jimao() + 15 * k, terms, 0, min_days).expect("trong bảng");
                (b.term.longitude, b.kind, b.lead_days)
            })
            .collect()
    }

    #[test]
    fn ngay_mo_khoi_la_ky_mao() {
        assert_eq!(idx60(jimao()), 15);
    }

    /// `test_vi_du_binh_tuat_sieu_chin_ngay_thi_dat_nhuan` (遁甲演義 卷一 超接引例).
    #[test]
    fn vi_du_binh_tuat() {
        let mut t = fake(8, 15);
        t[2].utc = t[1].utc.cong_micro(15 * US_PER_DAY);
        assert_eq!(
            seq(&t, 3, ZHIRUN_MIN_DAYS),
            [
                (75, Relation::Chao, 8),
                (75, Relation::Run, -7),
                (90, Relation::Jie, -7)
            ]
        );
        let b = block_for(jimao() + 20, &t, 0, ZHIRUN_MIN_DAYS).expect("trong bảng");
        assert_eq!(
            (b.kind, b.yuan, b.block_start),
            (Relation::Run, Yuan::Middle, jimao() + 15)
        );
    }

    /// `test_sieu_duoi_nguong_thi_khong_dat_nhuan_va_ba_nguyen_nam_ngay`.
    #[test]
    fn duoi_nguong_khong_dat_nhuan() {
        let t = fake(7, 15);
        assert_eq!(
            seq(&t, 3, ZHIRUN_MIN_DAYS),
            [
                (75, Relation::Chao, 7),
                (90, Relation::Chao, 7),
                (105, Relation::Chao, 7)
            ]
        );
        let nguyen: Vec<Yuan> = [0, 4, 5, 9, 10, 14]
            .iter()
            .map(|d| {
                block_for(jimao() + d, &t, 0, ZHIRUN_MIN_DAYS)
                    .expect("trong bảng")
                    .yuan
            })
            .collect();
        assert_eq!(
            nguyen,
            [
                Yuan::Upper,
                Yuan::Upper,
                Yuan::Middle,
                Yuan::Middle,
                Yuan::Lower,
                Yuan::Lower
            ]
        );
    }

    /// `test_chi_dat_nhuan_o_mang_chung_va_dai_tuyet`: 小雪 siêu 11 ngày vẫn không đặt nhuận.
    #[test]
    fn chi_dat_nhuan_o_mang_chung_dai_tuyet() {
        let s = seq(&fake(0, 16), 14, ZHIRUN_MIN_DAYS);
        assert_eq!(s[11], (240, Relation::Chao, 11));
        assert_eq!(s[12], (255, Relation::Chao, 12));
        assert_eq!(s[13], (255, Relation::Run, -3));
        assert!(s[..12].iter().all(|x| x.1 != Relation::Run));
    }

    /// `test_nguong_di_ban_chin_muoi_ngay`.
    #[test]
    fn nguong_di_ban() {
        assert_eq!(
            seq(&fake(8, 15), 2, 9),
            [(75, Relation::Chao, 8), (90, Relation::Chao, 8)]
        );
        assert_eq!(seq(&fake(9, 15), 2, 9)[1], (75, Relation::Run, -6));
        assert_eq!(seq(&fake(9, 15), 2, 10)[1].0, 90);
    }

    #[test]
    fn khoi_dat_nhuan_chi_o_mang_chung_dai_tuyet() {
        let terms = khk_lich::all_terms();
        let off = 7 * 3_600_000_000;
        let mut d = day_number(1950, 1, 1);
        while d < day_number(2050, 1, 1) {
            let b = block_for(d, terms, off, ZHIRUN_MIN_DAYS).expect("trong bảng");
            if b.kind == Relation::Run {
                assert!(matches!(b.term.longitude, 75 | 255));
            }
            assert!((-9..=12).contains(&b.lead_days) || b.kind == Relation::Run);
            d += 15;
        }
    }

    #[test]
    fn ngoai_bang() {
        let terms = khk_lich::all_terms();
        assert!(block_for(day_number(1901, 6, 1), terms, 0, ZHIRUN_MIN_DAYS).is_err());
    }
}
