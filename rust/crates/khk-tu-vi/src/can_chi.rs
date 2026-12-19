//! Can, chi và phép đếm cung. Chi là chỉ số 0 (Tý) .. 11 (Hợi); can là 0 (Giáp) .. 9 (Quý).

/// 12 chi, chữ Hán.
pub const CHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
/// 12 chi, tiếng Việt.
pub const CHI_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
/// 10 can, chữ Hán.
pub const CAN: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
/// 10 can, tiếng Việt.
pub const CAN_VI: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];

/// `v % m` của Python (luôn không âm), làm chỉ số.
pub(crate) fn du(v: i128, m: i128) -> usize {
    usize::try_from(v.rem_euclid(m)).expect("phần dư nhỏ hơn m")
}

/// Chi cách chi `b` `n` cung (thuận khi `n` dương).
pub(crate) fn dich(b: usize, n: i64) -> usize {
    du(so(b) + i128::from(n), 12)
}

/// Chỉ số sang số nguyên có dấu để cộng trừ.
pub(crate) fn so(i: usize) -> i128 {
    i128::try_from(i).expect("chỉ số nhỏ")
}

/// Chỉ số của chi theo chữ Hán.
pub(crate) fn chi_cua(han: &str) -> Option<usize> {
    CHI.iter().position(|c| *c == han)
}
