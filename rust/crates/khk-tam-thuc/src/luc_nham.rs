//! Đại Lục Nhâm (大六壬): bốn khóa, ba truyền, mười hai thiên tướng, nguyệt tướng, ngày và đêm.
//!
//! Theo 六壬大全; các điểm sách chép lệch xem mục `ln_*` trong `du-lieu/so-nguon/doi_chieu.yaml`. Kết quả phải khớp
//! 720 khóa của `du-lieu/tri-thuc/luc_nham/bo_mau.json` và các lá số in trong sách (`la_so_sach.yaml`).
//!
//! Địa chi đánh số Tý = 0 … Hợi = 11. Thần đứng trên cung địa bàn `d` là `(d + lệch) % 12`, với lệch là
//! nguyệt tướng trừ giờ hỏi.

use khk_lich::all_terms;
use khk_lich::thoi_gian::{Moc, Ngay};

/// Mười can.
pub const CAN: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
/// Mười hai chi.
pub const CHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
/// Cung mà mười can gửi vào (寄宮): Giáp ở Dần, Ất ở Thìn, Bính Mậu ở Tỵ, Đinh Kỷ ở Mùi, Canh ở Thân, Tân
/// ở Tuất, Nhâm ở Hợi, Quý ở Sửu.
pub const KY_CUNG: [usize; 10] = [2, 4, 5, 7, 5, 7, 8, 10, 11, 1];
/// Hành của mười can (0 Mộc, 1 Hỏa, 2 Thổ, 3 Kim, 4 Thủy; hành trước sinh hành sau).
pub const HANH_CAN: [usize; 10] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 4];
/// Hành của mười hai chi, đánh số như [`HANH_CAN`].
pub const HANH_CHI: [usize; 12] = [4, 2, 0, 0, 2, 1, 1, 2, 3, 3, 2, 4];
/// Mười hai thiên tướng theo thứ tự xếp quanh bàn.
pub const TUONG: [&str; 12] = [
    "貴", "蛇", "雀", "合", "勾", "龍", "空", "虎", "常", "玄", "陰", "后",
];
/// Tam hình: chi mà mỗi chi hình; Thìn, Ngọ, Dậu, Hợi tự hình.
pub(crate) const HINH: [usize; 12] = [3, 10, 5, 0, 4, 8, 6, 1, 2, 9, 7, 11];
/// Quý nhân (ngày, đêm) của mười can.
const QUY: [(usize, usize); 10] = [
    (1, 7),
    (0, 8),
    (11, 9),
    (11, 9),
    (1, 7),
    (0, 8),
    (1, 7),
    (6, 2),
    (5, 3),
    (5, 3),
];

/// Hành `a` khắc hành `b`.
pub const fn khac(a: usize, b: usize) -> bool {
    (a + 2) % 5 == b
}

/// Hành `a` sinh hành `b`.
pub const fn sinh(a: usize, b: usize) -> bool {
    (a + 1) % 5 == b
}

/// Chữ dưới của một khóa: khóa một là can ngày, các khóa khác là địa chi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Duoi {
    /// Can ngày.
    Can(usize),
    /// Địa chi.
    Chi(usize),
}

impl Duoi {
    /// Hành của chữ dưới.
    pub const fn hanh(self) -> usize {
        match self {
            Self::Can(c) => HANH_CAN[c],
            Self::Chi(c) => HANH_CHI[c],
        }
    }
}

/// Một trong bốn khóa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Khoa {
    /// Thần ở trên.
    pub tren: usize,
    /// Chữ ở dưới.
    pub duoi: Duoi,
    /// Cung địa bàn mà thần đang đứng.
    pub cung: usize,
}

impl Khoa {
    /// Dưới khắc trên (賊).
    pub const fn duoi_khac_tren(&self) -> bool {
        khac(self.duoi.hanh(), HANH_CHI[self.tren])
    }

    /// Trên khắc dưới (克).
    pub const fn tren_khac_duoi(&self) -> bool {
        khac(HANH_CHI[self.tren], self.duoi.hanh())
    }
}

/// Cách chọn khi nhiều khắc ngang nhau (điểm `ln_thiep_hai`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThiepHai {
    /// Đếm độ sâu trước, bằng nhau mới xét mạnh rồi trọng (cách KHK chọn).
    DoSau,
    /// Xét mạnh, trọng, quý trước (dị bản).
    ManhTruoc,
}

/// Bốn khóa, ba truyền và tên phép lấy sơ truyền.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanKhoa {
    /// Bốn khóa, từ khóa một tới khóa bốn.
    pub tu_khoa: [Khoa; 4],
    /// Mã phép (`tac_khac`, `ty_dung`, `thiep_hai`, `dao_khac`, `mao_tinh`, `biet_trach`, `bat_chuyen`,
    /// `phuc_ngam`, `phan_ngam`).
    pub phep: &'static str,
    /// Tên cách nhỏ, chữ Hán.
    pub cach: &'static str,
    /// Sơ, trung, mạt truyền.
    pub truyen: [usize; 3],
}

/// Chiều khắc đang dùng để lấy sơ truyền.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chieu {
    /// Dưới khắc trên (賊), luôn xét trước.
    DuoiKhacTren,
    /// Trên khắc dưới (克).
    TrenKhacDuoi,
}

/// Độ sâu thiệp hại: đi từ cung đang đứng về cung gốc của thần, đếm số lần gặp hành khắc nó hoặc bị nó
/// khắc, kể cả các can gửi ở mỗi cung.
fn do_sau(k: &Khoa, chieu: Chieu) -> usize {
    let than = HANH_CHI[k.tren];
    let trung = |h: usize| {
        usize::from(if chieu == Chieu::DuoiKhacTren {
            khac(h, than)
        } else {
            khac(than, h)
        })
    };
    let mut n = 0;
    let mut i = (k.cung + 1) % 12;
    while i != k.tren {
        n += trung(HANH_CHI[i]);
        for (can, ky) in KY_CUNG.into_iter().enumerate() {
            if ky == i {
                n += trung(HANH_CAN[can]);
            }
        }
        i = (i + 1) % 12;
    }
    n
}

/// Chọn một khóa trong các khóa có khắc: tên cách, mã phép, thần làm sơ truyền.
fn chon_khac(
    ung: &[Khoa],
    chieu: Chieu,
    can: usize,
    [tren_can, tren_chi]: [usize; 2],
    thiep_hai: ThiepHai,
) -> (&'static str, &'static str, usize) {
    let duong = can.is_multiple_of(2);
    // Thần trùng nhau tính một.
    let mut chon: Vec<Khoa> = Vec::new();
    for k in ung {
        if !chon.iter().any(|c| c.tren == k.tren) {
            chon.push(*k);
        }
    }
    let mut cach = if chieu == Chieu::DuoiKhacTren {
        "重審"
    } else {
        "元首"
    };
    let mut phep = "tac_khac";
    if chon.len() > 1 {
        (cach, phep) = ("知一", "ty_dung");
        if chon.iter().any(|k| k.tren.is_multiple_of(2) == duong) {
            chon.retain(|k| k.tren.is_multiple_of(2) == duong);
        }
    }
    if chon.len() > 1 {
        (cach, phep) = ("涉害", "thiep_hai");
        if thiep_hai == ThiepHai::DoSau {
            let sau = chon.iter().map(|k| do_sau(k, chieu)).max().unwrap_or(0);
            chon.retain(|k| do_sau(k, chieu) == sau);
        }
        // Đứng trên Dần Thân Tỵ Hợi, rồi Tý Ngọ Mão Dậu.
        for (du, ten) in [(2, "見機"), (0, "察微")] {
            if chon.len() > 1 && chon.iter().any(|k| k.cung % 3 == du) {
                chon.retain(|k| k.cung % 3 == du);
                cach = ten;
            }
        }
        if chon.len() > 1 {
            cach = "綴瑕";
            let uu_tien = if duong { tren_can } else { tren_chi };
            if chon.iter().any(|k| k.tren == uu_tien) {
                chon.retain(|k| k.tren == uu_tien);
            }
        }
    }
    (cach, phep, chon[0].tren)
}

/// Lập bốn khóa, ba truyền cho ngày thứ `ngay` của vòng 60 (Giáp Tý = 0) và độ lệch thiên bàn.
#[expect(
    clippy::many_single_char_names,
    reason = "a, b, c, d là thần trên của bốn khóa, như bản đối chiếu"
)]
pub fn lap_khoa(ngay: usize, lech: usize, thiep_hai: ThiepHai) -> BanKhoa {
    let (can, chi, lech) = (ngay % 10, ngay % 12, lech % 12);
    let duong = can.is_multiple_of(2);
    let t = |cung: usize| (cung + lech) % 12;
    let a = t(KY_CUNG[can]);
    let (b, c) = (t(a), t(chi));
    let d = t(c);
    let khoa = |tren, duoi, cung| Khoa { tren, duoi, cung };
    let tu_khoa = [
        khoa(a, Duoi::Can(can), KY_CUNG[can]),
        khoa(b, Duoi::Chi(a), a),
        khoa(c, Duoi::Chi(chi), chi),
        khoa(d, Duoi::Chi(c), c),
    ];
    let ra = |phep, cach, truyen| BanKhoa {
        tu_khoa,
        phep,
        cach,
        truyen,
    };
    let chuyen = |x: usize| [x, t(x), t(t(x))];
    let tac: Vec<Khoa> = tu_khoa.into_iter().filter(Khoa::duoi_khac_tren).collect();
    let (chieu, ung) = if tac.is_empty() {
        let tren = tu_khoa.into_iter().filter(Khoa::tren_khac_duoi).collect();
        (Chieu::TrenKhacDuoi, tren)
    } else {
        (Chieu::DuoiKhacTren, tac)
    };

    if lech == 0 {
        let so = match ung.first() {
            Some(k) => k.tren,
            None if duong => a,
            None => c,
        };
        let mut trung = HINH[so];
        if trung == so {
            trung = if so == a && (duong || !ung.is_empty()) {
                c
            } else {
                a
            };
        }
        let mut mat = HINH[trung];
        if mat == trung || mat == so {
            mat = (trung + 6) % 12;
        }
        let cach = match (ung.is_empty(), duong) {
            (false, _) => "有克",
            (true, true) => "自任",
            (true, false) => "自信",
        };
        return ra("phuc_ngam", cach, [so, trung, mat]);
    }
    if !ung.is_empty() {
        let (cach, phep, so) = chon_khac(&ung, chieu, can, [a, c], thiep_hai);
        return ra(if lech == 6 { "phan_ngam" } else { phep }, cach, chuyen(so));
    }
    if lech == 6 {
        return ra("phan_ngam", "井欄射", [if chi == 1 { 11 } else { 5 }, c, a]);
    }
    khong_khac(ngay, lech, tu_khoa, ra)
}

/// Các phép dùng khi bốn khóa không có khắc trên dưới (và không phải phục ngâm, phản ngâm).
fn khong_khac(
    ngay: usize,
    lech: usize,
    tu_khoa: [Khoa; 4],
    ra: impl Fn(&'static str, &'static str, [usize; 3]) -> BanKhoa,
) -> BanKhoa {
    let (can, chi) = (ngay % 10, ngay % 12);
    let duong = can.is_multiple_of(2);
    let t = |cung: usize| (cung + lech) % 12;
    let [a, _, c, d] = tu_khoa.map(|k| k.tren);
    let mut khac_nhau: Vec<(usize, usize)> = tu_khoa.iter().map(|k| (k.tren, k.cung)).collect();
    khac_nhau.sort_unstable();
    khac_nhau.dedup();
    if khac_nhau.len() == 2 {
        if duong {
            return ra("bat_chuyen", "八專", [(a + 2) % 12, a, a]);
        }
        let so = (d + 10) % 12;
        return ra(
            "bat_chuyen",
            if so == a { "獨足" } else { "八專" },
            [so, a, a],
        );
    }
    for (cach, than_khac_can) in [("蒿矢", true), ("彈射", false)] {
        let xa: Vec<usize> = tu_khoa[1..]
            .iter()
            .map(|k| k.tren)
            .filter(|x| {
                if than_khac_can {
                    khac(HANH_CHI[*x], HANH_CAN[can])
                } else {
                    khac(HANH_CAN[can], HANH_CHI[*x])
                }
            })
            .collect();
        let hop = xa.iter().find(|x| x.is_multiple_of(2) == duong);
        if let Some(x) = hop.or(xa.first()) {
            return ra("dao_khac", cach, [*x, t(*x), t(t(*x))]);
        }
    }
    if khac_nhau.len() == 3 {
        let so = if duong {
            t(KY_CUNG[(can + 5) % 10])
        } else {
            (chi + 4) % 12
        };
        return ra("biet_trach", "別責", [so, a, a]);
    }
    if duong {
        ra("mao_tinh", "虎視", [t(9), c, a])
    } else {
        ra("mao_tinh", "冬蛇掩目", [(21 - lech) % 12, a, c])
    }
}

/// Quý nhân ban ngày hay ban đêm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buoi {
    /// Từ lúc mặt trời mọc tới lúc lặn.
    Ngay,
    /// Từ lúc mặt trời lặn tới lúc mọc.
    Dem,
}

/// Thiên tướng của mười hai thần: phần tử `i` là vị trí trong [`TUONG`] của tướng cưỡi thần `i`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThienTuong {
    /// Tướng cưỡi từng thần, xếp theo thần từ Tý đến Hợi.
    pub cuoi: [usize; 12],
    /// Xếp thuận (quý nhân đứng trên cung Hợi đến Thìn).
    pub thuan: bool,
    /// Cung địa bàn mà quý nhân đứng.
    pub cung_quy: usize,
}

/// Xếp mười hai thiên tướng cho can ngày.
pub fn thien_tuong(can: usize, lech: usize, buoi: Buoi) -> ThienTuong {
    let quy = match buoi {
        Buoi::Ngay => QUY[can].0,
        Buoi::Dem => QUY[can].1,
    };
    let cung_quy = (quy + 12 - lech % 12) % 12;
    let thuan = matches!(cung_quy, 11 | 0..=4);
    ThienTuong {
        cuoi: std::array::from_fn(|i| {
            if thuan {
                (i + 12 - quy) % 12
            } else {
                (quy + 12 - i) % 12
            }
        }),
        thuan,
        cung_quy,
    }
}

/// Tên (chữ Hán, như `du-lieu/tri-thuc/luc_nham/khoa_the.yaml`) các khóa thể mà bàn trúng, chỉ xét những khóa
/// nhìn bàn là biết: khóa của phép lấy sơ truyền đứng đầu, rồi các khóa khác theo thứ tự trong sách. Khóa cần
/// mùa, năm, tháng, tuổi hoặc xét thêm quan hệ sinh khắc ở [`crate::luc_nham_hoan_canh`].
pub fn khoa_the(
    ban: &BanKhoa,
    ngay: usize,
    gio: usize,
    lech: usize,
    tt: &ThienTuong,
) -> Vec<&'static str> {
    let (can, chi) = (ngay % 10, ngay % 12);
    let dau_tuan = (ngay - ngay % 10) % 12;
    let [so, trung, mat] = ban.truyen;
    let tren = ban.tu_khoa.map(|k| k.tren);
    let tren_cung = |cung: usize| (cung + lech) % 12;
    let la_trong = |x: usize| x.is_multiple_of(3);
    let tuong = |x: usize| TUONG[tt.cuoi[x]];
    let khac_can = |x: usize| khac(HANH_CHI[x], HANH_CAN[can]);
    let xuoi = |f: fn(&Khoa) -> bool| ban.tu_khoa.iter().filter(|k| f(k)).count();
    let (len, xuong) = (xuoi(Khoa::duoi_khac_tren), xuoi(Khoa::tren_khac_duoi));
    let ky = match dau_tuan {
        0 | 10 => 1,
        8 | 6 => 0,
        _ => 11,
    };
    let tren_dau_tuan = tren_cung(dau_tuan);
    let huyen_vu = tuong(so) == "玄";
    let buoc = |n: usize| {
        let deu = |d: usize| (so + d) % 12 == trung && (trung + d) % 12 == mat;
        deu(n) || deu(12 - n)
    };
    let mut bo = ban.truyen.map(|x| x % 4);
    bo.sort_unstable();
    let ba_khac_nhau = so != trung && trung != mat && so != mat;
    let cung_tinh = |x: &usize| x % 2 == chi % 2;

    let goc = match ban.phep {
        "phuc_ngam" => "伏吟",
        "phan_ngam" => "返吟",
        "dao_khac" => "遙剋",
        "mao_tinh" => "昴星",
        "biet_trach" => "別責",
        "bat_chuyen" => "八專",
        "thiep_hai" => "涉害",
        _ => ban.cach,
    };
    let xet = [
        ("三奇", ban.truyen.contains(&ky)),
        ("六儀", ban.truyen.contains(&dau_tuan)),
        ("軒蓋", ban.truyen == [6, 3, 0]),
        ("鑄印", trung == 10 && tren_cung(5) == 10),
        (
            "斫輪",
            so == 3 && [8, 9, 10].into_iter().any(|cung| tren_cung(cung) == 3),
        ),
        (
            "斬關",
            matches!(so, 4 | 10) && (tren[0] == so || tren[2] == so),
        ),
        (
            "閉口",
            (so == tren_dau_tuan && (so == (dau_tuan + 9) % 12 || huyen_vu))
                || (so == dau_tuan && huyen_vu),
        ),
        (
            "三交",
            la_trong(chi)
                && la_trong(tren[2])
                && ban.truyen.into_iter().all(la_trong)
                && ban
                    .truyen
                    .into_iter()
                    .any(|x| matches!(tuong(x), "合" | "陰")),
        ),
        (
            "贅婿",
            khac(HANH_CAN[can], HANH_CHI[chi])
                && ((tren[0] == chi && so == chi)
                    || (tren[2] == KY_CUNG[can] && so == KY_CUNG[can])),
        ),
        (
            "淫泆",
            matches!(so, 3 | 9) && matches!(tuong(so), "合" | "后"),
        ),
        ("度厄", len == 3 || xuong == 3),
        ("無祿絕嗣", len == 4 || xuong == 4),
        ("天網", khac_can(gio) && khac_can(so)),
        ("死奇", so == 4 && tren.contains(&4)),
        (
            "九醜",
            matches!((can, chi), (4 | 8, 0 | 6) | (1 | 5 | 7, 3 | 9))
                && la_trong(gio)
                && tren[2] == 1
                && so == 1,
        ),
        ("勵德", matches!(tt.cung_quy, 3 | 9)),
        ("全局", ba_khac_nhau && bo[0] == bo[2]),
        ("元胎", ban.truyen.into_iter().all(|x| x % 3 == 2)),
        ("連珠", buoc(1)),
        ("間傳", buoc(2)),
        (
            "六純",
            tren.iter().all(cung_tinh) && ban.truyen.iter().all(cung_tinh),
        ),
    ];
    std::iter::once(goc)
        .chain(xet.into_iter().filter(|x| x.1).map(|x| x.0))
        .collect()
}

/// Nguyệt tướng ở một thời điểm UTC: đổi ngay ở trung khí, theo tiết khí tính từ vị trí mặt trời
/// (điểm `ln_nguyet_tuong`). Trả thêm thời điểm của trung khí ấy. `None` khi ngoài bảng tiết khí.
pub fn nguyet_tuong(utc: Moc) -> Option<(usize, Moc)> {
    let khi = all_terms()
        .iter()
        .rev()
        .find(|t| t.longitude.is_multiple_of(30) && t.utc <= utc)?;
    // Vũ Thủy (330°) dùng Hợi tướng, mỗi trung khí sau lùi một chi.
    Some(((22 - usize::from(khi.longitude / 30)) % 12, khi.utc))
}

/// Giờ mặt trời mọc và lặn, tính bằng phút từ 0 giờ địa phương (công thức gần đúng của NOAA, sai số một
/// tới hai phút ở vĩ độ thấp và trung bình).
pub fn mat_troi(ngay: Ngay, vi_do: f64, kinh_do: f64, mui_gio: f64) -> (f64, f64) {
    let dau_nam = Ngay {
        nam: ngay.nam,
        thang: 1,
        ngay: 1,
    };
    let thu_tu = i32::try_from(ngay.jdn() - dau_nam.jdn()).unwrap_or(0);
    let g = std::f64::consts::TAU / 365.0 * f64::from(thu_tu);
    let lech_gio = 229.18
        * (0.000_075 + 0.001_868 * g.cos()
            - 0.032_077 * g.sin()
            - 0.014_615 * (2.0 * g).cos()
            - 0.040_849 * (2.0 * g).sin());
    let xich_vi = 0.006_918 - 0.399_912 * g.cos() + 0.070_257 * g.sin()
        - 0.006_758 * (2.0 * g).cos()
        + 0.000_907 * (2.0 * g).sin()
        - 0.002_697 * (3.0 * g).cos()
        + 0.001_48 * (3.0 * g).sin();
    let vi = vi_do.to_radians();
    let cos_goc =
        90.833_f64.to_radians().cos() / (vi.cos() * xich_vi.cos()) - vi.tan() * xich_vi.tan();
    let nua_ngay = 4.0 * cos_goc.clamp(-1.0, 1.0).acos().to_degrees();
    let trua = 720.0 - 4.0 * kinh_do - lech_gio + 60.0 * mui_gio;
    (trua - nua_ngay, trua + nua_ngay)
}

#[cfg(test)]
mod tests {
    use khk_lich::thoi_gian::{Moc, Ngay};
    use serde_json::Value;

    use super::{
        Buoi, CAN, CHI, Duoi, TUONG, ThiepHai, khoa_the, lap_khoa, mat_troi, nguyet_tuong,
        thien_tuong,
    };

    fn chi(c: char) -> usize {
        CHI.iter()
            .position(|b| b.starts_with(c))
            .unwrap_or_else(|| panic!("chi lạ {c}"))
    }

    fn vong(ngay: &str) -> usize {
        (0..60)
            .find(|i| format!("{}{}", CAN[i % 10], CHI[i % 12]) == ngay)
            .unwrap_or_else(|| panic!("ngày lạ {ngay}"))
    }

    fn truyen(t: [usize; 3]) -> String {
        t.iter().map(|i| CHI[*i]).collect()
    }

    fn tuong(can: usize, lech: usize, buoi: Buoi) -> String {
        thien_tuong(can, lech, buoi)
            .cuoi
            .iter()
            .map(|i| TUONG[*i])
            .collect()
    }

    /// 720 khóa của bộ mẫu đối chiếu (bộ mẫu đã so với các lá số in trong sách).
    #[test]
    fn khop_bo_mau() {
        let mau: Vec<Value> = serde_json::from_str(include_str!(
            "../../../../du-lieu/tri-thuc/luc_nham/bo_mau.json"
        ))
        .unwrap();
        assert_eq!(mau.len(), 720);
        let mut di_ban = 0;
        for m in &mau {
            let ngay = vong(m["ngay"].as_str().unwrap());
            let lech = usize::try_from(m["lech"].as_u64().unwrap()).unwrap();
            let k = lap_khoa(ngay, lech, ThiepHai::DoSau);
            for (a, b) in k.tu_khoa.iter().zip(m["tu_khoa"].as_array().unwrap()) {
                let duoi = match a.duoi {
                    Duoi::Can(c) => CAN[c],
                    Duoi::Chi(c) => CHI[c],
                };
                assert_eq!(format!("{}{duoi}", CHI[a.tren]), *b, "{m}");
            }
            assert_eq!(k.phep, m["phep"], "{m}");
            if m["cach"] != "có khắc" {
                assert_eq!(k.cach, m["cach"], "{m}");
            }
            assert_eq!(truyen(k.truyen), m["tam_truyen"], "{m}");
            assert_eq!(tuong(ngay % 10, lech, Buoi::Ngay), m["tuong_ngay"], "{m}");
            assert_eq!(tuong(ngay % 10, lech, Buoi::Dem), m["tuong_dem"], "{m}");
            let khac = lap_khoa(ngay, lech, ThiepHai::ManhTruoc);
            if khac.truyen == k.truyen {
                assert!(m.get("di_ban").is_none(), "{m}");
            } else {
                di_ban += 1;
                assert_eq!(truyen(khac.truyen), m["di_ban"]["tam_truyen"], "{m}");
            }
        }
        assert_eq!(di_ban, 17);
    }

    /// Tam truyền của 720 khóa in ở 御定六壬直指 (`truc_chi.json`). Khóa `khk` ghi tam truyền KHK ở chỗ sách khác:
    /// 15 khóa theo phép mạnh trọng quý, 6 khóa lẻ.
    #[test]
    fn khop_truc_chi() {
        let mau: Vec<Value> = serde_json::from_str(include_str!(
            "../../../../du-lieu/tri-thuc/luc_nham/truc_chi.json"
        ))
        .unwrap();
        assert_eq!(mau.len(), 720);
        let (mut lech_sach, mut manh) = (0, 0);
        for m in &mau {
            let ngay = vong(m["ngay"].as_str().unwrap());
            let lech = usize::try_from((13 - m["khoa"].as_u64().unwrap()) % 12).unwrap();
            let k = truyen(lap_khoa(ngay, lech, ThiepHai::DoSau).truyen);
            let sach = m["tam_truyen"].as_str().unwrap();
            if let Some(ghi) = m.get("khk") {
                assert_eq!(k, *ghi, "{} {}", m["ngay"], m["khoa"]);
                assert_ne!(k, sach);
                lech_sach += 1;
                manh += u32::from(truyen(lap_khoa(ngay, lech, ThiepHai::ManhTruoc).truyen) == sach);
            } else {
                assert_eq!(k, sach, "{} {}", m["ngay"], m["khoa"]);
            }
        }
        assert_eq!((lech_sach, manh), (21, 15));
    }

    /// Các lá số in trong sách (`du-lieu/tri-thuc/luc_nham/la_so_sach.yaml`), đọc thẳng từng dòng của tệp.
    #[test]
    fn khop_la_so_sach() {
        let tep = include_str!("../../../../du-lieu/tri-thuc/luc_nham/la_so_sach.yaml");
        let (dung, _) = tep.split_once("in_sai:").unwrap();
        let o = |dong: &str, khoa: &str| -> Option<String> {
            let (_, sau) = dong.split_once(&format!(" {khoa}: "))?;
            Some(sau.split([',', '}']).next()?.trim().to_owned())
        };
        let mut so = 0;
        for dong in dung.lines().filter(|d| d.starts_with("  - {")) {
            let mot = |k: &str| o(dong, k).unwrap().chars().next().unwrap();
            let ngay = vong(&o(dong, "ngay").unwrap());
            let lech = (chi(mot("tuong")) + 12 - chi(mot("gio"))) % 12;
            let cach = if o(dong, "thiep_hai").is_some() {
                ThiepHai::ManhTruoc
            } else {
                ThiepHai::DoSau
            };
            let k = lap_khoa(ngay, lech, cach);
            assert_eq!(truyen(k.truyen), o(dong, "tam_truyen").unwrap(), "{dong}");
            if let Some(t) = o(dong, "thien_tuong") {
                let buoi = if o(dong, "buoi").unwrap() == "dem" {
                    Buoi::Dem
                } else {
                    Buoi::Ngay
                };
                let cuoi = thien_tuong(ngay % 10, lech, buoi).cuoi;
                let co: String = k.truyen.iter().map(|x| TUONG[cuoi[*x]]).collect();
                assert_eq!(co, t, "{dong}");
            }
            so += 1;
        }
        assert_eq!(so, 75);
    }

    #[test]
    fn doi_nguyet_tuong_o_trung_khi() {
        // Đông Chí 2026: 21/12 20:50 UTC. Trước đó Dần tướng, sau đó Sửu tướng.
        let luc = |ngay, gio| Moc::tu_ngay_gio(2026, 12, ngay, gio, 0, 0).unwrap();
        assert_eq!(nguyet_tuong(luc(21, 19)).unwrap().0, 2);
        assert_eq!(nguyet_tuong(luc(21, 22)).unwrap().0, 1);
    }

    #[test]
    fn mat_troi_gan_dung() {
        let ngay = |thang, ngay| Ngay {
            nam: 2026,
            thang,
            ngay,
        };
        let gan = |x: f64, gio: f64, phut: f64| {
            assert!((x - gio * 60.0 - phut).abs() < 3.0, "{x} {gio}:{phut}");
        };
        // Hà Nội ngày Hạ Chí, TP.HCM ngày Đông Chí.
        let (moc, lan) = mat_troi(ngay(6, 21), 21.03, 105.85, 7.0);
        gan(moc, 5.0, 16.0);
        gan(lan, 18.0, 41.0);
        let (moc, lan) = mat_troi(ngay(12, 22), 10.78, 106.70, 7.0);
        gan(moc, 6.0, 7.0);
        gan(lan, 17.0, 35.0);
    }

    /// Ví dụ in ngay dưới định nghĩa từng khóa ở 六壬大全 quyển 7 đến 10: ngày, giờ, nguyệt tướng, buổi. Các ví dụ
    /// thiệp hại chỉ khớp dị bản (庚辰 giờ Ngọ tướng Thìn) không ghi ở đây.
    #[test]
    fn khoa_the_nhu_vi_du_trong_sach() {
        for (ten, bang) in [
            ("元首", "甲子 卯 子 ngay"),
            ("元首", "丁丑 子 申 dem"),
            ("重審", "丙戌 巳 申 ngay"),
            ("重審", "乙亥 辰 酉 ngay"),
            ("知一", "壬辰 巳 辰 ngay"),
            ("涉害", "丁卯 丑 亥 dem"),
            ("涉害", "庚子 戌 申 dem"),
            ("涉害", "庚戌 辰 申 ngay"),
            ("涉害", "甲午 辰 午 ngay"),
            ("涉害", "乙卯 寅 子 ngay"),
            ("遙剋", "壬辰 巳 申 ngay"),
            ("遙剋", "壬申 申 亥 ngay"),
            ("昴星", "戊申 卯 辰 ngay"),
            ("昴星", "丁丑 辰 丑 ngay"),
            ("別責", "丙辰 卯 辰 ngay"),
            ("八專", "甲寅 辰 丑 ngay"),
            ("八專", "丁未 丑 辰 dem"),
            ("八專", "己未 未 酉 ngay"),
            ("伏吟", "癸丑 午 午 ngay"),
            ("伏吟", "丙辰 申 申 ngay"),
            ("伏吟", "丁丑 未 未 ngay"),
            ("伏吟", "壬辰 酉 酉 ngay"),
            ("返吟", "庚戌 寅 申 dem"),
            ("返吟", "辛丑 巳 亥 ngay"),
            ("六儀", "丙辰 寅 未 dem"),
            ("鑄印", "丙子 未 子 ngay"),
            ("斫輪", "辛丑 辰 亥 ngay"),
            ("斬關", "甲寅 亥 未 dem"),
            ("閉口", "甲申 卯 子 ngay"),
            ("三交", "戊子 午 酉 ngay"),
            ("贅婿", "甲戌 卯 亥 ngay"),
            ("贅婿", "丙申 辰 丑 ngay"),
            ("淫泆", "辛未 申 辰 ngay"),
            ("度厄", "甲子 丑 申 dem"),
            ("度厄", "壬申 子 未 dem"),
            ("無祿絕嗣", "己巳 寅 酉 dem"),
            ("無祿絕嗣", "庚辰 辰 亥 ngay"),
            ("死奇", "甲子 丑 巳 ngay"),
            ("勵德", "戊子 申 午 ngay"),
            ("勵德", "辛丑 寅 丑 dem"),
        ] {
            let o: Vec<&str> = bang.split(' ').collect();
            let [gio, tuong] = [o[1], o[2]].map(|x| chi(x.chars().next().unwrap()));
            let (ngay, lech) = (vong(o[0]), (tuong + 12 - gio) % 12);
            let buoi = if o[3] == "dem" { Buoi::Dem } else { Buoi::Ngay };
            let ban = lap_khoa(ngay, lech, ThiepHai::DoSau);
            let co = khoa_the(&ban, ngay, gio, lech, &thien_tuong(ngay % 10, lech, buoi));
            assert!(co.contains(&ten), "{ten} {bang}: {co:?}");
        }
    }
}
