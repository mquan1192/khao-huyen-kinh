//! Độ sáng sao (廟旺) theo bảng 7 bậc của Toàn Thư quyển 2, bản Rust của `quanshu_brightness.py`.
//!
//! Bảng `skills/khk-tu-vi/data/quanshu_brightness_table.txt` được nhúng nguyên văn và phân tích
//! đúng như bản Python; test `bang_khop_sha256` giữ bảng không bị đổi lặng lẽ.

use std::sync::OnceLock;

use crate::can_chi::{CHI, chi_cua};

/// Mã profile, giống bản Python.
pub const PROFILE_ID: &str = "QUANSHU_WIKISOURCE_BRIGHTNESS_7LEVEL_V1";
/// SHA-256 của bảng (`TABLE_SHA256`).
pub const TABLE_SHA256: &str = "aec26a894adfc54b4b1243dadddd56de8b39b6f85b2b8ad00701be3cb16cf136";
/// Bảng nhúng.
pub const BANG: &str =
    include_str!("../../../../skills/khk-tu-vi/data/quanshu_brightness_table.txt");

const VIET_TAT: [(char, &str); 21] = [
    ('紫', "紫微"),
    ('机', "天機"),
    ('日', "太陽"),
    ('武', "武曲"),
    ('同', "天同"),
    ('廉', "廉貞"),
    ('府', "天府"),
    ('月', "太陰"),
    ('贪', "貪狼"),
    ('巨', "巨門"),
    ('相', "天相"),
    ('梁', "天梁"),
    ('杀', "七殺"),
    ('破', "破軍"),
    ('昌', "文昌"),
    ('曲', "文曲"),
    ('禄', "祿存"),
    ('羊', "擎羊"),
    ('陀', "陀羅"),
    ('火', "火星"),
    ('铃', "鈴星"),
];
/// Bậc theo thứ tự (chữ Hán phồn thể, tiếng Việt).
const BAC: [(&str, &str); 7] = [
    ("廟", "Miếu"),
    ("旺", "Vượng"),
    ("得地", "Đắc địa"),
    ("利益", "Lợi ích"),
    ("平和", "Bình hòa"),
    ("不得地", "Bất đắc địa"),
    ("落陷", "Hãm"),
];

/// Độ sáng một sao tại một chi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoSang {
    /// Chữ Hán của bậc.
    pub han: &'static str,
    /// Tên tiếng Việt.
    pub vi: &'static str,
    /// Hạng 1 (Miếu) .. 7 (Hãm).
    pub rank: u8,
}

type Bang = [Vec<(&'static str, usize)>; 12];

fn phan_tich(raw: &str) -> Result<Bang, String> {
    let mut rows: [Option<Vec<(&'static str, usize)>>; 12] = Default::default();
    let mut nhom: Vec<Vec<String>> = Vec::new();
    for line in raw.lines().chain([" ---"]) {
        if line.starts_with('|') && !line.contains("庙       |旺") {
            nhom.push(
                line.trim_matches('|')
                    .split('|')
                    .map(|c| c.trim().to_owned())
                    .collect(),
            );
            continue;
        }
        if nhom.is_empty() {
            continue;
        }
        let o = |i: usize| -> String { nhom.iter().filter_map(|g| g.get(i)).cloned().collect() };
        let chi = o(0);
        let mut sao: Vec<(&'static str, usize)> = Vec::new();
        for bac in 0..BAC.len() {
            for ch in o(bac + 1).chars() {
                let ten = VIET_TAT
                    .iter()
                    .find(|(c, _)| *c == ch)
                    .map(|(_, t)| *t)
                    .filter(|t| sao.iter().all(|(s, _)| s != t))
                    .ok_or_else(|| format!("ô lạ hoặc trùng ở chi {chi}: {ch}"))?;
                sao.push((ten, bac));
            }
        }
        let i = chi_cua(&chi).ok_or_else(|| "bảng không đủ 12 chi".to_owned())?;
        rows[i] = Some(sao);
        nhom.clear();
    }
    let mut out: Bang = Default::default();
    for (i, r) in rows.into_iter().enumerate() {
        out[i] = r.ok_or_else(|| format!("bảng thiếu chi {}", CHI[i]))?;
    }
    Ok(out)
}

fn bang() -> &'static Bang {
    static BANG_DA_DOC: OnceLock<Bang> = OnceLock::new();
    BANG_DA_DOC.get_or_init(|| phan_tich(BANG).expect("bảng nhúng đã được test kiểm"))
}

/// Độ sáng của sao `sao` (chữ Hán) tại chi `chi`; `None` nếu bảng không có sao đó.
pub fn do_sang(sao: &str, chi: usize) -> Option<DoSang> {
    let (_, bac) = bang()[chi].iter().find(|(s, _)| *s == sao)?;
    let (han, vi) = BAC[*bac];
    Some(DoSang {
        han,
        vi,
        rank: u8::try_from(*bac + 1).expect("7 bậc"),
    })
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::{BANG, TABLE_SHA256, do_sang, phan_tich};

    #[test]
    fn bang_khop_sha256() {
        let h = Sha256::digest(BANG.as_bytes());
        let hex: String = h.iter().fold(String::new(), |mut acc, b| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{b:02x}");
            acc
        });
        assert_eq!(hex, TABLE_SHA256);
        assert!(phan_tich(BANG).is_ok());
    }

    #[test]
    fn mau() {
        // Chi Tý: Thái Dương hãm, Thiên Cơ miếu.
        assert_eq!(do_sang("太陽", 0).map(|d| d.rank), Some(7));
        assert_eq!(do_sang("天機", 0).map(|d| d.vi), Some("Miếu"));
        assert_eq!(do_sang("左輔", 0), None);
    }
}
