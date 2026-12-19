//! Can, chi, ngũ hành và cặp can chi, dùng chỉ số (can 0..10, chi 0..12).

/// Mười can chữ Hán.
pub const CAN: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
/// Mười hai chi chữ Hán.
pub const CHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
/// Tên Việt của mười can.
pub const CAN_VI: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];
/// Tên Việt của mười hai chi.
pub const CHI_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];

/// Ngũ hành.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hanh {
    /// Mộc.
    Moc,
    /// Hỏa.
    Hoa,
    /// Thổ.
    Tho,
    /// Kim.
    Kim,
    /// Thủy.
    Thuy,
}

impl Hanh {
    /// Thứ tự tương sinh: Mộc, Hỏa, Thổ, Kim, Thủy.
    pub const TAT_CA: [Hanh; 5] = [Hanh::Moc, Hanh::Hoa, Hanh::Tho, Hanh::Kim, Hanh::Thuy];

    /// Tên tiếng Anh in hoa của engine (`WOOD`, ...).
    pub fn en(self) -> &'static str {
        match self {
            Hanh::Moc => "WOOD",
            Hanh::Hoa => "FIRE",
            Hanh::Tho => "EARTH",
            Hanh::Kim => "METAL",
            Hanh::Thuy => "WATER",
        }
    }

    /// Tên Việt (`Mộc`, ...).
    pub fn vi(self) -> &'static str {
        match self {
            Hanh::Moc => "Mộc",
            Hanh::Hoa => "Hỏa",
            Hanh::Tho => "Thổ",
            Hanh::Kim => "Kim",
            Hanh::Thuy => "Thủy",
        }
    }

    /// Hành được hành này sinh ra.
    #[must_use]
    pub fn sinh(self) -> Hanh {
        Self::TAT_CA[(self.thu_tu() + 1) % 5]
    }

    /// Hành bị hành này khắc.
    #[must_use]
    pub fn khac(self) -> Hanh {
        Self::TAT_CA[(self.thu_tu() + 2) % 5]
    }

    fn thu_tu(self) -> usize {
        self as usize
    }
}

/// Hành của can (Giáp Ất Mộc, Bính Đinh Hỏa, ...).
pub fn hanh_can(can: usize) -> Hanh {
    Hanh::TAT_CA[can / 2 % 5]
}

/// Hành của chi (bản khí).
pub fn hanh_chi(chi: usize) -> Hanh {
    const BANG: [Hanh; 12] = [
        Hanh::Thuy,
        Hanh::Tho,
        Hanh::Moc,
        Hanh::Moc,
        Hanh::Tho,
        Hanh::Hoa,
        Hanh::Hoa,
        Hanh::Tho,
        Hanh::Kim,
        Hanh::Kim,
        Hanh::Tho,
        Hanh::Thuy,
    ];
    BANG[chi % 12]
}

/// Can dương (Giáp, Bính, Mậu, Canh, Nhâm).
pub fn can_duong(can: usize) -> bool {
    can.is_multiple_of(2)
}

/// Chỉ số của can chữ Hán.
pub fn tim_can(s: &str) -> Option<usize> {
    CAN.iter().position(|c| *c == s)
}

/// Chỉ số của chi chữ Hán.
pub fn tim_chi(s: &str) -> Option<usize> {
    CHI.iter().position(|c| *c == s)
}

/// Chi cách `n` bước (âm là lùi).
pub fn chi_cach(chi: usize, n: i64) -> usize {
    let i = i64::try_from(chi).unwrap_or(0) + n;
    usize::try_from(i.rem_euclid(12)).expect("phần dư không âm")
}

/// Một cặp can chi; can và chi cùng tính chẵn lẻ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanChi {
    /// Can 0..10.
    pub can: usize,
    /// Chi 0..12.
    pub chi: usize,
}

impl CanChi {
    /// Cặp ở vị trí `i` của vòng 60.
    pub fn tu_vi_tri(i: usize) -> CanChi {
        CanChi {
            can: i % 10,
            chi: i % 12,
        }
    }

    /// Đọc từ trụ của `khk-lich`.
    pub fn tu_lich(g: &khk_lich::GanZhi) -> CanChi {
        CanChi::tu_vi_tri(g.index60)
    }

    /// Vị trí 0..60 trong lục thập hoa giáp.
    pub fn vi_tri(self) -> usize {
        let s = i64::try_from(self.can).unwrap_or(0);
        let b = i64::try_from(self.chi).unwrap_or(0);
        usize::try_from((6 * s - 5 * b).rem_euclid(60)).expect("phần dư không âm")
    }

    /// Chữ Hán, ví dụ `庚午`.
    pub fn han(self) -> String {
        format!("{}{}", CAN[self.can], CHI[self.chi])
    }

    /// Tên Việt, ví dụ `Canh Ngọ`.
    pub fn vi(self) -> String {
        format!("{} {}", CAN_VI[self.can], CHI_VI[self.chi])
    }
}

#[cfg(test)]
mod tests {
    use super::{CanChi, Hanh, hanh_can};

    #[test]
    fn vong_sau_muoi() {
        for i in 0..60 {
            assert_eq!(CanChi::tu_vi_tri(i).vi_tri(), i);
        }
        assert_eq!(CanChi::tu_vi_tri(6).han(), "庚午");
    }

    #[test]
    fn sinh_khac() {
        assert_eq!(Hanh::Moc.sinh(), Hanh::Hoa);
        assert_eq!(Hanh::Thuy.sinh(), Hanh::Moc);
        assert_eq!(Hanh::Moc.khac(), Hanh::Tho);
        assert_eq!(Hanh::Kim.khac(), Hanh::Moc);
        assert_eq!(hanh_can(9), Hanh::Thuy);
    }
}
