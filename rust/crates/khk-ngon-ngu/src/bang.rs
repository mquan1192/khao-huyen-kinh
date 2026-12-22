//! Bảng câu, đọc một lần từ các tệp `du-lieu/ngon-ngu/*.tsv` nhúng lúc build.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::Ngu;

/// Một dòng của bảng: câu gốc và hai bản dịch.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dong {
    pub(crate) vi: &'static str,
    en: &'static str,
    ja: &'static str,
}

impl Dong {
    pub(crate) fn theo(&self, ngu: Ngu) -> &'static str {
        match ngu {
            Ngu::En => self.en,
            Ngu::Ja => self.ja,
        }
    }
}

/// Loại chỗ trống trong câu mẫu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Loai {
    /// `{n}`: chỉ nhận số.
    So,
    /// `{x}`: một cụm chữ, dịch tiếp bằng bảng.
    Cum,
    /// `{t}`: chữ người dùng gõ (tên người, việc muốn hỏi), giữ nguyên; xem
    /// `Bo::chu_go`.
    Go,
}

/// Câu mẫu có chỗ trống.
#[derive(Debug)]
pub(crate) struct Mau {
    /// Các đoạn chữ cố định; giữa hai đoạn liền nhau là một chỗ trống.
    pub(crate) khuc: Vec<&'static str>,
    /// Loại của từng chỗ trống.
    pub(crate) o: Vec<Loai>,
    pub(crate) dong: Dong,
}

#[derive(Debug, Default)]
pub(crate) struct Bang {
    pub(crate) cau: HashMap<&'static str, Dong>,
    /// Tên riêng được ghép liền nhau (`Phụ Mẫu Hợi Thủy`): các dòng của `thuat-ngu.tsv`.
    pub(crate) ten: HashMap<&'static str, Dong>,
    pub(crate) mau: Vec<Mau>,
}

const THUAT_NGU: &str = include_str!("../../../../du-lieu/ngon-ngu/thuat-ngu.tsv");
const JS: &str = include_str!("../../../../du-lieu/ngon-ngu/js.tsv");
const CHU_HAN: &str = include_str!("../../../../du-lieu/ngon-ngu/chu-han.tsv");
/// Các bảng câu theo vùng nội dung; trùng câu gốc giữa các bảng thì test báo lỗi.
const CAU: &[&str] = &[
    include_str!("../../../../du-lieu/ngon-ngu/giao-dien.tsv"),
    include_str!("../../../../du-lieu/ngon-ngu/ket-qua.tsv"),
    include_str!("../../../../du-lieu/ngon-ngu/tu-dien.tsv"),
];

/// Một chữ (hoặc cụm) Hán: âm đọc và nghĩa theo từng ngôn ngữ.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ChuHan {
    en: (&'static str, &'static str),
    ja: (&'static str, &'static str),
}

impl ChuHan {
    /// (âm đọc, nghĩa): bính âm cho bản Anh, âm on cho bản Nhật.
    pub(crate) fn theo(&self, ngu: Ngu) -> (&'static str, &'static str) {
        match ngu {
            Ngu::En => self.en,
            Ngu::Ja => self.ja,
        }
    }
}

pub(crate) fn chu_han(chu: &str) -> Option<ChuHan> {
    static BANG: OnceLock<HashMap<&'static str, ChuHan>> = OnceLock::new();
    BANG.get_or_init(|| {
        CHU_HAN
            .lines()
            .filter(|d| !d.starts_with('#'))
            .filter_map(|d| {
                let mut cot = d.split('\t');
                let chu = cot.next()?;
                let en = (cot.next()?, cot.next()?);
                let ja = (cot.next()?, cot.next()?);
                Some((chu, ChuHan { en, ja }))
            })
            .collect()
    })
    .get(chu)
    .copied()
}

/// Các dòng của một tệp: bỏ dòng trống, dòng `#`; mỗi dòng ba cột cách nhau bằng tab.
fn doc(tep: &'static str) -> impl Iterator<Item = Dong> {
    tep.lines()
        .filter(|d| !d.is_empty() && !d.starts_with('#'))
        .filter_map(|d| {
            let mut cot = d.split('\t');
            let dong = Dong {
                vi: cot.next()?,
                en: cot.next()?,
                ja: cot.next()?,
            };
            debug_assert!(cot.next().is_none(), "thừa cột: {d}");
            Some(dong)
        })
}

fn mau(dong: Dong) -> Mau {
    let mut khuc = Vec::new();
    let mut o = Vec::new();
    let mut con = dong.vi;
    while let Some(i) = con.find('{') {
        khuc.push(&con[..i]);
        o.push(match con.get(i..i + 3) {
            Some("{n}") => Loai::So,
            Some("{t}") => Loai::Go,
            _ => Loai::Cum,
        });
        con = &con[(i + 3).min(con.len())..];
    }
    khuc.push(con);
    Mau { khuc, o, dong }
}

pub(crate) fn bang() -> &'static Bang {
    static BANG: OnceLock<Bang> = OnceLock::new();
    BANG.get_or_init(|| {
        let mut b = Bang::default();
        for d in doc(THUAT_NGU) {
            b.ten.insert(d.vi, d);
            b.cau.insert(d.vi, d);
        }
        for d in CAU.iter().flat_map(|t| doc(t)) {
            if d.vi.contains('{') {
                b.mau.push(mau(d));
            } else {
                b.cau.insert(d.vi, d);
            }
        }
        // Mẫu có nhiều chữ cố định hơn được thử trước.
        b.mau
            .sort_by_key(|m| std::cmp::Reverse(m.khuc.iter().map(|k| k.len()).sum::<usize>()));
        b
    })
}

pub(crate) fn js() -> &'static [Dong] {
    static BANG: OnceLock<Vec<Dong>> = OnceLock::new();
    BANG.get_or_init(|| doc(JS).collect())
}

/// FNV-1a 64 bit của mọi bảng, dạng hex.
pub(crate) fn dau() -> &'static str {
    static DAU: OnceLock<String> = OnceLock::new();
    DAU.get_or_init(|| {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for b in [THUAT_NGU, JS, CHU_HAN]
            .iter()
            .chain(CAU)
            .flat_map(|t| t.bytes())
        {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        format!("{h:016x}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_dung_dang() {
        let mut thay = std::collections::HashSet::new();
        for tep in [THUAT_NGU, JS].iter().chain(CAU) {
            for (i, d) in tep.lines().enumerate() {
                if d.is_empty() || d.starts_with('#') {
                    continue;
                }
                let cot: Vec<_> = d.split('\t').collect();
                assert_eq!(cot.len(), 3, "dòng {}: {d}", i + 1);
                assert!(cot.iter().all(|c| !c.trim().is_empty()), "cột trống: {d}");
            }
        }
        for d in doc(THUAT_NGU).chain(CAU.iter().flat_map(|t| doc(t))) {
            assert!(thay.insert(d.vi), "trùng câu gốc: {}", d.vi);
        }
    }

    #[test]
    fn mau_du_cho_trong() {
        for m in &bang().mau {
            assert!(!m.o.is_empty(), "mẫu lạ: {}", m.dong.vi);
            let o = ["{n}", "{x}", "{t}"].map(|k| m.dong.vi.matches(k).count());
            assert_eq!(
                o.iter().sum::<usize>(),
                m.dong.vi.matches('{').count(),
                "chỗ trống lạ: {}",
                m.dong.vi
            );
            for ngu in [Ngu::En, Ngu::Ja] {
                let thua = format!("{{{}}}", m.o.len() + 1);
                assert!(
                    !m.dong.theo(ngu).contains(&thua),
                    "bản dịch thừa {thua}: {}",
                    m.dong.vi
                );
                for i in 1..=m.o.len() {
                    assert!(
                        m.dong.theo(ngu).contains(&format!("{{{i}}}")),
                        "bản dịch thiếu {{{i}}}: {}",
                        m.dong.theo(ngu)
                    );
                }
            }
        }
    }
    #[test]
    fn chu_han_du_cot() {
        for d in CHU_HAN
            .lines()
            .filter(|d| !d.is_empty() && !d.starts_with('#'))
        {
            let cot: Vec<_> = d.split('\t').collect();
            assert_eq!(cot.len(), 5, "{d}");
            assert!(cot.iter().all(|c| !c.trim().is_empty()), "cột trống: {d}");
        }
    }
}
