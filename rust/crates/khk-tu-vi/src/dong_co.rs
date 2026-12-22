//! Các toán tử Tử Vi của engine niêm phong, chuyển nguyên logic sang Rust.
//!
//! Nguồn: `*.py` (`ziwei_core`, `ziwei_natal_core`,
//! `ziwei_auxiliary`, `ziwei_dynamic`, `natal_chart_engine`) và `CURRENT_RUN6404/ZIWEI/auxiliary_hardened.py`.
//! Chỉ giữ phần CLI `tuvi_cli.py` dùng tới; không kiểm checksum lúc chạy.

use khk_lich::am_lich::LunarDate;

use crate::GioiTinh;
use crate::can_chi::{dich, du, so};

/// Tên 12 cung theo thứ tự engine (`PALACE_LABELS`).
pub const TEN_CUNG: [&str; 12] = [
    "命", "兄弟", "妻妾", "子女", "財帛", "疾厄", "遷移", "奴僕", "官祿", "田宅", "福德", "父母",
];

/// 14 chính tinh, đúng thứ tự engine đặt (chuỗi bắc đẩu rồi nam đẩu).
pub const CHINH_TINH: [&str; 14] = [
    "紫微", "天機", "太陽", "武曲", "天同", "廉貞", "天府", "太陰", "貪狼", "巨門", "天相", "天梁",
    "七殺", "破軍",
];
const BAC_DAU: [i64; 6] = [0, -1, -3, -4, -5, -8];
const NAM_DAU: [i64; 8] = [0, 1, 2, 3, 4, 5, 6, 10];

/// Bảng an Tử Vi theo Cục và ngày (`ZIWEI_SEED_TABLE`), mỗi ô là chỉ số chi.
const BANG_TU_VI: [[usize; 30]; 5] = [
    [
        1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 0, 0, 1, 1, 2, 2, 3, 3,
        4,
    ],
    [
        4, 1, 2, 5, 2, 3, 6, 3, 4, 7, 4, 5, 8, 5, 6, 9, 6, 7, 10, 7, 8, 11, 8, 9, 0, 9, 10, 1, 10,
        11,
    ],
    [
        11, 4, 1, 2, 0, 5, 2, 3, 1, 6, 3, 4, 2, 7, 4, 5, 3, 8, 5, 6, 4, 9, 6, 7, 5, 10, 7, 8, 6, 11,
    ],
    [
        6, 11, 4, 1, 2, 7, 0, 5, 2, 3, 8, 1, 6, 3, 4, 9, 2, 7, 4, 5, 10, 3, 8, 5, 6, 11, 4, 9, 6, 7,
    ],
    [
        9, 6, 11, 4, 1, 2, 10, 7, 0, 5, 2, 3, 11, 8, 1, 6, 3, 4, 0, 9, 2, 7, 4, 5, 1, 10, 3, 8, 5,
        6,
    ],
];

/// Thiên Phủ theo Tử Vi (`TIANFU_FROM_ZIWEI`): đối xứng qua trục Dần - Thân.
const THIEN_PHU: [usize; 12] = [4, 3, 2, 1, 0, 11, 10, 9, 8, 7, 6, 5];

/// Nạp âm của 30 cặp lục thập hoa giáp (`NAYIN_PAIRS`).
const NAP_AM: [&str; 30] = [
    "金", "火", "木", "土", "金", "火", "水", "土", "金", "木", "水", "土", "火", "木", "水", "金",
    "火", "木", "土", "金", "火", "水", "土", "金", "木", "水", "土", "火", "木", "水",
];

/// Tứ hóa sinh niên Toàn Thư (Lộc, Quyền, Khoa, Kỵ) theo can.
pub const TU_HOA: [[&str; 4]; 10] = [
    ["廉貞", "破軍", "武曲", "太陽"],
    ["天機", "天梁", "紫微", "太陰"],
    ["天同", "天機", "文昌", "廉貞"],
    ["太陰", "天同", "天機", "巨門"],
    ["貪狼", "太陰", "右弼", "天機"],
    ["武曲", "貪狼", "天梁", "文曲"],
    ["太陽", "武曲", "太陰", "天同"],
    ["巨門", "太陽", "文曲", "文昌"],
    ["天梁", "紫微", "天府", "武曲"],
    ["破軍", "巨門", "太陰", "貪狼"],
];
/// Tên bốn hóa theo `ziwei_auxiliary.sihua`.
pub const LOAI_HOA: [&str; 4] = ["化祿", "化權", "化科", "化忌"];

/// Vòng Tràng Sinh (`CHANGSHENG_STAGES`).
pub const TRANG_SINH: [&str; 12] = [
    "長生", "沐浴", "冠帶", "臨官", "帝旺", "衰", "病", "死", "墓", "絕", "胎", "養",
];

const LOC_TON: [usize; 10] = [2, 3, 5, 6, 5, 6, 8, 9, 11, 0];
/// Thiên Mã theo chi năm % 4 (tam hợp).
const THIEN_MA: [usize; 4] = [2, 11, 8, 5];
/// Ô khởi tiểu hạn theo chi năm % 4.
const TIEU_HAN_KHOI: [usize; 4] = [10, 7, 4, 1];
/// Cặp ô (Khôi, Việt) theo can năm, theo bản khắc Toàn Thư: 「六辛逢馬虎…丙丁猪鷄位」 (`tv_khoi_viet` ở
/// `doi_chieu.yaml`).
const KHOI_VIET: [(usize, usize); 10] = [
    (1, 7),
    (0, 8),
    (11, 9),
    (11, 9),
    (1, 7),
    (0, 8),
    (1, 7),
    (6, 2),
    (3, 5),
    (3, 5),
];
/// Cặp ô khởi Hỏa Linh theo chi năm % 4 (`FIRE_BELL_START`).
const HOA_LINH: [(usize, usize); 4] = [(2, 10), (3, 10), (1, 3), (9, 10)];

/// Can là dương (Giáp, Bính, Mậu, Canh, Nhâm).
pub(crate) fn can_duong(can: usize) -> bool {
    can.is_multiple_of(2)
}

/// Ô Mệnh và ô Thân (`ming_shen_palaces`); tháng nhuận tính như tháng sau.
pub(crate) fn menh_than(am: LunarDate, gio: usize) -> (usize, usize) {
    let m = if am.is_leap {
        am.month % 12 + 1
    } else {
        am.month
    };
    let moc = dich(2, m - 1);
    let h = i64::try_from(gio).expect("chi nhỏ");
    (dich(moc, -h), dich(moc, h))
}

/// Chi của từng cung theo thứ tự [`TEN_CUNG`] (đi nghịch từ Mệnh).
pub(crate) fn muoi_hai_cung(menh: usize) -> [usize; 12] {
    std::array::from_fn(|i| dich(menh, -i64::try_from(i).expect("chỉ số nhỏ")))
}

/// Can của cung (`palace_ganzhi`, ngũ hổ độn).
pub(crate) fn can_cung(can_nam: usize, chi_cung: usize) -> usize {
    let dan = [2, 4, 6, 8, 0][can_nam % 5];
    // Đếm từ Dần theo chi (mod 12) trước, rồi mới cộng vào can (mod 10).
    du(so(dan) + so(du(so(chi_cung) - 2, 12)), 10)
}

/// Nạp âm của một can chi (can, chi cùng âm dương).
pub(crate) fn nap_am(can: usize, chi: usize) -> &'static str {
    let n = (0..60)
        .find(|n| n % 10 == can && n % 12 == chi)
        .expect("can chi cùng âm dương");
    NAP_AM[n / 2]
}

/// Số Cục theo hành nạp âm (`BUREAU_NUMBER`).
pub(crate) fn so_cuc(hanh: &str) -> i64 {
    match hanh {
        "水" => 2,
        "木" => 3,
        "金" => 4,
        "土" => 5,
        _ => 6,
    }
}

/// Ô của Tử Vi theo Cục và ngày âm lịch (1..=30).
pub(crate) fn tu_vi(cuc: i64, ngay: i64) -> usize {
    let hang = usize::try_from(cuc - 2).expect("Cục 2..6");
    let cot = usize::try_from(ngay - 1).expect("ngày 1..30");
    BANG_TU_VI[hang][cot]
}

/// Ô Thiên Phủ theo Tử Vi.
pub(crate) fn thien_phu(tu_vi: usize) -> usize {
    THIEN_PHU[tu_vi]
}

/// Ô của 14 chính tinh, theo thứ tự [`CHINH_TINH`].
pub(crate) fn chinh_tinh(tu_vi: usize) -> [usize; 14] {
    let tp = thien_phu(tu_vi);
    std::array::from_fn(|i| {
        if i < BAC_DAU.len() {
            dich(tu_vi, BAC_DAU[i])
        } else {
            dich(tp, NAM_DAU[i - BAC_DAU.len()])
        }
    })
}

/// Lộc Tồn theo can năm.
pub(crate) fn loc_ton(can: usize) -> usize {
    LOC_TON[can]
}

/// Sao phụ của engine theo thứ tự `auxiliary_snapshot`; `thang = None` khi sinh tháng nhuận
/// (bỏ Tả Phù, Hữu Bật, Thiên Hình, Thiên Diêu như `natal_chart_engine`).
pub(crate) fn phu_tinh(
    can: usize,
    chi: usize,
    thang: Option<i64>,
    gio: usize,
) -> Vec<(&'static str, usize)> {
    let h = i64::try_from(gio).expect("chi nhỏ");
    let y = i64::try_from(chi).expect("chi nhỏ");
    let lu = loc_ton(can);
    let mut v = vec![("文昌", dich(10, -h)), ("文曲", dich(4, h))];
    if let Some(m) = thang {
        v.push(("左輔", dich(4, m - 1)));
        v.push(("右弼", dich(10, -(m - 1))));
    }
    v.extend([
        ("天馬", THIEN_MA[chi % 4]),
        ("祿存", lu),
        ("擎羊", dich(lu, 1)),
        ("陀羅", dich(lu, -1)),
        ("地劫", dich(11, h)),
        ("天空", dich(11, -h)),
    ]);
    if let Some(m) = thang {
        v.push(("天刑", dich(9, m - 1)));
        v.push(("天姚", dich(1, m - 1)));
    }
    let hong = dich(3, -y);
    v.extend([
        ("龍池", dich(4, y)),
        ("鳳閣", dich(10, -y)),
        ("台輔", dich(6, h)),
        ("封誥", dich(2, h)),
        ("紅鸞", hong),
        ("天喜", dich(hong, 6)),
    ]);
    v
}

/// Vòng Tràng Sinh: chi của từng giai đoạn theo thứ tự [`TRANG_SINH`].
pub(crate) fn trang_sinh(cuc: i64, gt: GioiTinh) -> [usize; 12] {
    let khoi = match cuc {
        3 => 11,
        4 => 5,
        6 => 2,
        _ => 8,
    };
    let buoc = if gt == GioiTinh::Nam { 1 } else { -1 };
    std::array::from_fn(|i| dich(khoi, buoc * i64::try_from(i).expect("chỉ số nhỏ")))
}

/// Đại hạn đi thuận (`quanshu_major_limit_direction`).
pub(crate) fn dai_han_thuan(gt: GioiTinh, can: usize) -> bool {
    (gt == GioiTinh::Nam) == can_duong(can)
}

/// Một đại hạn của profile `COMMON_BUREAU_AGE_DECADAL_PROFILE_V1`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DaiHan {
    pub(crate) index: i64,
    pub(crate) age_start: i64,
    pub(crate) age_end: i64,
    pub(crate) palace: usize,
}

/// 12 đại hạn khởi từ tuổi bằng số Cục, tại cung Mệnh.
pub(crate) fn dai_han(menh: usize, cuc: i64, gt: GioiTinh, can: usize) -> Vec<DaiHan> {
    let buoc = if dai_han_thuan(gt, can) { 1 } else { -1 };
    (0..12)
        .map(|k| DaiHan {
            index: k,
            age_start: cuc + 10 * k,
            age_end: cuc + 10 * k + 9,
            palace: dich(menh, buoc * k),
        })
        .collect()
}

/// Ô tiểu hạn ở tuổi mụ `tuoi` (≥ 1).
pub(crate) fn tieu_han(chi_nam: usize, gt: GioiTinh, tuoi: i128) -> usize {
    let khoi = TIEU_HAN_KHOI[chi_nam % 4];
    let buoc: i128 = if gt == GioiTinh::Nam { 1 } else { -1 };
    du(so(khoi) + buoc * (tuoi - 1), 12)
}

/// Đẩu Quân của năm xem (`annual_doujun`).
pub(crate) fn dau_quan(chi_nam_xem: usize, thang_sinh: i64, gio: usize) -> usize {
    let moc = dich(chi_nam_xem, -(thang_sinh - 1));
    dich(moc, i64::try_from(gio).expect("chi nhỏ"))
}

/// Cặp ô Khôi Việt theo can năm.
pub(crate) fn khoi_viet(can: usize) -> (usize, usize) {
    KHOI_VIET[can]
}

/// Cặp ô khởi Hỏa Linh theo chi năm.
pub(crate) fn hoa_linh(chi: usize) -> (usize, usize) {
    HOA_LINH[chi % 4]
}

#[cfg(test)]
mod tests {
    use super::LunarDate;
    use super::{
        CHINH_TINH, can_cung, chinh_tinh, khoi_viet, menh_than, nap_am, phu_tinh, so_cuc,
        thien_phu, tu_vi,
    };
    use serde_json::Value;

    /// 114 lá số in ở 紫微斗數全書 (bản khắc 南陽堂). Khóa `lech` của tệp liệt kê đúng những chỗ sách in
    /// khác phép an sao; lá nào không có khóa đó thì mọi sao phải khớp.
    #[test]
    fn khop_la_so_toan_thu() {
        let chu = |bo: &str, c: &str| bo.chars().position(|x| c.starts_with(x)).unwrap();
        let (cans, chis) = ("甲乙丙丁戊己庚辛壬癸", "子丑寅卯辰巳午未申酉戌亥");
        let mau: Vec<Value> = serde_json::from_str(include_str!(
            "../../../../du-lieu/tri-thuc/tu_vi/la_so_mau.json"
        ))
        .unwrap();
        assert_eq!(mau.len(), 114);
        let mut khop = 0;
        for m in &mau {
            let nam = m["nam"].as_str().unwrap();
            let (can, chi) = (chu(cans, nam), chu(chis, &nam[3..]));
            let gio = chu(chis, m["gio"].as_str().unwrap());
            let am = LunarDate {
                year: 0,
                month: m["thang"].as_i64().unwrap(),
                day: m["ngay"].as_i64().unwrap(),
                is_leap: false,
            };
            let (menh, _) = menh_than(am, gio);
            let cuc = so_cuc(nap_am(can_cung(can, menh), menh));
            // Sao nào ở những cung nào theo sách.
            let cung = m["cung"].as_object().unwrap();
            let o_sach = |sao: &str| -> Vec<usize> {
                cung.iter()
                    .filter(|(_, v)| {
                        ["sao", "khac"]
                            .iter()
                            .any(|k| v[*k].as_array().is_some_and(|a| a.iter().any(|x| x == sao)))
                    })
                    .map(|(c, _)| chu(chis, c))
                    .collect()
            };
            let mut lech = Vec::new();
            let menh_sach: Vec<usize> = cung
                .iter()
                .filter(|(_, v)| v["cung"].as_str().unwrap().starts_with('命'))
                .map(|(c, _)| chu(chis, c))
                .collect();
            if menh_sach != [menh] {
                lech.push("命");
            }
            if so_cuc(&m["cuc"].as_str().unwrap()[..3]) != cuc {
                lech.push("局");
            }
            let chinh = CHINH_TINH.into_iter().zip(chinh_tinh(tu_vi(cuc, am.day)));
            let o_kv = khoi_viet(can);
            let khoi_viet = [("天魁", o_kv.0), ("天鉞", o_kv.1)];
            for (sao, o) in chinh
                .chain(phu_tinh(can, chi, Some(am.month), gio))
                .chain(khoi_viet)
            {
                let s = o_sach(sao);
                if !s.is_empty() && !s.contains(&o) {
                    lech.push(sao);
                }
            }
            let mut ghi: Vec<&str> = m["lech"].as_array().map_or_else(Vec::new, |a| {
                a.iter().map(|x| x.as_str().unwrap()).collect()
            });
            khop += usize::from(ghi.is_empty());
            lech.sort_unstable();
            ghi.sort_unstable();
            assert_eq!(lech, ghi, "{} {}", m["to"], m["ten"]);
        }
        assert_eq!(khop, 101);
    }

    #[test]
    fn truc_dan_than() {
        for tv in 0..12 {
            assert_eq!((tv + thien_phu(tv)) % 12, 4);
        }
    }

    #[test]
    fn nap_am_mau() {
        assert_eq!(nap_am(0, 0), "金");
        assert_eq!(nap_am(2, 10), "土");
        assert_eq!(nap_am(9, 11), "水");
        assert_eq!(so_cuc("土"), 5);
    }

    #[test]
    fn mau_1990() {
        // 1990-05-15 14:30: Cục Thổ 5, ngày 21 -> Tử Vi ở Tuất.
        let tv = tu_vi(5, 21);
        assert_eq!(tv, 10);
        let ct = chinh_tinh(tv);
        assert_eq!(ct.len(), CHINH_TINH.len());
        assert_eq!(ct[6], thien_phu(tv));
    }
}
