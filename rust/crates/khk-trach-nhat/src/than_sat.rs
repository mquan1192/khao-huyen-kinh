//! Thần sát của một ngày: bản Rust của `CURRENT_RUN21354/XJBF/unified_factor_engine_d1.py`
//! (`UnifiedXJBFFactorEngineD1.generate`) và `CURRENT_RUN21454/XJBF/special_context_engine_d1.py`
//! (伏日, 社日, 土王用事 theo các profile mặc định của planner J3).
//!
//! Thứ tự thần sát trong danh sách là thứ tự engine thêm vào (bảng tháng, 建除, can chi ngày, công thức
//! V3/V4, 不將, 厭對, 血忌, 八風, 土王用事後, 伏社日, tên gọi khác), bỏ trùng giữ lần đầu.

use std::collections::HashSet;

use crate::du_lieu::{Luat, TheoMua, du_lieu};
use crate::thien_van::TietNam;

/// 10 can.
pub const CAN: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
/// 12 chi.
pub const CHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
const CAN_NGAY: [&str; 10] = [
    "甲日", "乙日", "丙日", "丁日", "戊日", "己日", "庚日", "辛日", "壬日", "癸日",
];
const CHI_NGAY: [&str; 12] = [
    "子日", "丑日", "寅日", "卯日", "辰日", "巳日", "午日", "未日", "申日", "酉日", "戌日", "亥日",
];

/// Thần sát theo can/chi trong bảng tháng (`_legacy_base`).
const THANG_CAN_CHI: [&str; 5] = ["天徳", "天徳合", "月徳", "月徳合", "月空"];
const THANG_CHI: [&str; 7] = ["月破", "月厭", "月刑", "月害", "劫煞", "災煞", "月煞"];

/// Tên gọi khác cùng vị trí (`ALIASES`), theo thứ tự của engine.
const ALIASES: [(&str, &str); 18] = [
    ("兵福", "建"),
    ("土府", "建"),
    ("吉期", "除"),
    ("兵寶", "除"),
    ("福徳", "滿"),
    ("天巫", "滿"),
    ("天狗", "滿"),
    ("死神", "平"),
    ("死氣", "定"),
    ("小耗", "執"),
    ("大耗", "破"),
    ("天醫", "成"),
    ("天喜", "成"),
    ("生氣", "開"),
    ("血支", "閉"),
    ("地火", "月厭"),
    ("六儀", "厭對"),
    ("招搖", "厭對"),
];

/// 厭對 theo tháng (chỉ số chi), tháng 1..12.
const YANDUI: [usize; 12] = [4, 3, 2, 1, 0, 11, 10, 9, 8, 7, 6, 5];
/// 血忌 theo tháng.
const XUEJI: [usize; 12] = [1, 7, 2, 8, 3, 9, 4, 10, 5, 11, 6, 0];

/// 不將 theo tháng (卷四, tháng 8 theo bản đã sửa 癸巳).
const BUJIANG: [&[&str]; 12] = [
    &[
        "辛亥", "辛丑", "辛卯", "庚子", "庚寅", "己亥", "己丑", "己卯", "丁亥", "丁丑", "丁卯",
        "丙子", "丙寅",
    ],
    &[
        "庚戌", "庚子", "庚寅", "己亥", "己丑", "丁亥", "丁丑", "丙戌", "丙子", "丙寅", "乙亥",
        "乙丑",
    ],
    &[
        "己酉", "己亥", "己丑", "丁酉", "丁亥", "丁丑", "丙戌", "丙子", "乙酉", "乙亥", "乙丑",
        "甲戌", "甲子",
    ],
    &[
        "丁酉", "丁亥", "丙申", "丙戌", "丙子", "乙酉", "乙亥", "甲申", "甲戌", "甲子", "戊申",
        "戊戌", "戊子",
    ],
    &[
        "丙申", "丙戌", "乙未", "乙酉", "乙亥", "甲申", "甲戌", "戊申", "戊戌", "癸未", "癸酉",
        "癸亥",
    ],
    &[
        "乙未", "乙酉", "甲午", "甲申", "甲戌", "戊午", "戊申", "戊戌", "癸未", "癸酉", "壬午",
        "壬申", "壬戌",
    ],
    &[
        "乙巳", "乙未", "乙酉", "甲午", "甲申", "戊午", "戊申", "癸巳", "癸未", "癸酉", "壬午",
        "壬申",
    ],
    &[
        "甲辰", "甲午", "甲申", "戊辰", "戊午", "戊申", "癸巳", "癸未", "壬辰", "壬午", "壬申",
        "辛巳", "辛未",
    ],
    &[
        "戊辰", "戊午", "癸卯", "癸巳", "癸未", "壬辰", "壬午", "辛卯", "辛巳", "辛未", "庚辰",
        "庚午",
    ],
    &[
        "癸卯", "癸巳", "壬寅", "壬辰", "壬午", "辛卯", "辛巳", "庚寅", "庚辰", "庚午", "己卯",
        "己巳",
    ],
    &[
        "壬寅", "壬辰", "辛丑", "辛卯", "辛巳", "庚寅", "庚辰", "己丑", "己卯", "己巳", "丁丑",
        "丁卯", "丁巳",
    ],
    &[
        "辛丑", "辛卯", "庚子", "庚寅", "庚辰", "己丑", "己卯", "丁丑", "丁卯", "丙子", "丙寅",
        "丙辰",
    ],
];

/// 八風 theo profile mặc định `XJBF_SIKU_BAFENG_EDITORIAL_V1`, theo mùa (xuân, hạ, thu, đông).
const BAFENG: [[&str; 2]; 4] = [
    ["丁丑", "丁巳"],
    ["甲申", "甲辰"],
    ["丁未", "丁亥"],
    ["甲戌", "甲寅"],
];

/// Mùa của tháng tiết: 0 xuân, 1 hạ, 2 thu, 3 đông.
fn mua(thang: u8) -> usize {
    usize::from((thang - 1) / 3)
}

fn theo_mua(t: &TheoMua, m: usize) -> Option<&Vec<String>> {
    match m {
        0 => t.spring.as_ref(),
        1 => t.summer.as_ref(),
        2 => t.autumn.as_ref(),
        _ => t.winter.as_ref(),
    }
}

/// Bối cảnh đặc biệt của ngày (`build_special_context` với các profile mặc định).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoiCanh {
    /// Ngày thuộc 18 ngày 土王 trước một tiết 四立.
    pub tho_vuong: bool,
    /// Ngày là 伏 hay 社.
    pub phuc_xa: bool,
}

const CANH: i64 = 6;
const MAU: i64 = 4;

fn thu_n_sau(ngay: i64, can_chi: i64, can: i64, n: i64) -> i64 {
    ngay + (can - can_chi % 10).rem_euclid(10) + 10 * (n - 1)
}

fn gan_nhat(ngay: i64, can_chi: i64, can: i64) -> Vec<i64> {
    let ung: Vec<i64> = (-9..10)
        .filter(|d| (can_chi + d).rem_euclid(10) == can)
        .map(|d| ngay + d)
        .collect();
    let xa = ung.iter().map(|d| (d - ngay).abs()).min().unwrap_or(0);
    let mut v: Vec<i64> = ung.into_iter().filter(|d| (d - ngay).abs() == xa).collect();
    v.sort_unstable();
    v
}

/// `build_special_context(day_ordinal, sanfu=TBJL_DAOGUANG_FIXED_LIQIU_GENG_V1,
/// ershe=TBJL_NEAREST_WU_EQUINOX_V1, tuwang=XLKR_SIKU_TUWANG_18D_BEFORE_SILI_V1)`.
pub fn boi_canh(ordinal: i64, t: &TietNam) -> BoiCanh {
    let phuc = [
        thu_n_sau(t.ha_chi.ordinal, t.ha_chi.can_chi, CANH, 3),
        thu_n_sau(t.ha_chi.ordinal, t.ha_chi.can_chi, CANH, 4),
        thu_n_sau(t.lap_thu.ordinal, t.lap_thu.can_chi, CANH, 1),
    ];
    let xa = gan_nhat(t.xuan_phan.ordinal, t.xuan_phan.can_chi, MAU)
        .into_iter()
        .chain(gan_nhat(t.thu_phan.ordinal, t.thu_phan.can_chi, MAU));
    let phuc_xa = phuc.contains(&ordinal) || xa.into_iter().any(|d| d == ordinal);
    let tho_vuong = [t.lap_xuan, t.lap_ha, t.lap_thu, t.lap_dong]
        .iter()
        .any(|m| m.ordinal - 18 <= ordinal && ordinal < m.ordinal);
    BoiCanh { tho_vuong, phuc_xa }
}

fn khop_bo_chon(chon: Option<&String>, can: &str, chi: &str) -> bool {
    let Some(c) = chon else { return false };
    let c = match c.as_str() {
        "坤" => "申",
        "乾" => "亥",
        "艮" => "寅",
        "巽" => "巳",
        x => x,
    };
    c == can || c == chi
}

fn co(v: &[String], x: &str) -> bool {
    v.iter().any(|s| s == x)
}

fn theo_thang<T>(v: &[Option<T>], thang: u8) -> Option<&T> {
    v.get(usize::from(thang) - 1).and_then(Option::as_ref)
}

/// Thần sát của ngày có can `can`, chi `chi` (chỉ số) trong tháng tiết `thang` (1..12).
pub fn than_sat(thang: u8, can: usize, chi: usize, bc: BoiCanh) -> Vec<&'static str> {
    let dl = du_lieu();
    let bang_thang = &dl.thang[usize::from(thang) - 1];
    let (can_s, chi_s) = (CAN[can], CHI[chi]);
    let gz = format!("{can_s}{chi_s}");
    let mut ds: Vec<&'static str> = Vec::with_capacity(40);
    for k in THANG_CAN_CHI {
        if khop_bo_chon(bang_thang.muc.get(k).and_then(Option::as_ref), can_s, chi_s) {
            ds.push(k);
        }
    }
    if chi_s == bang_thang.month_branch {
        ds.push("月建");
    }
    for k in THANG_CHI {
        if bang_thang.muc.get(k).and_then(Option::as_deref) == Some(chi_s) {
            ds.push(k);
        }
    }
    let chi_thang = CHI
        .iter()
        .position(|c| *c == bang_thang.month_branch)
        .expect("chi tháng là một trong 12 chi");
    ds.push(&dl.kien_tru[(chi + 12 - chi_thang) % 12]);
    ds.push(CAN_NGAY[can]);
    ds.push(CHI_NGAY[chi]);

    let mu = mua(thang);
    for r in &dl.cong_thuc {
        let trung = match &r.luat {
            Luat::ThangCanChi(q) => theo_thang(q, thang).is_some_and(|x| *x == gz),
            Luat::ThangCan(q) => theo_thang(q, thang).is_some_and(|x| x == can_s),
            Luat::ThangChi(q) => theo_thang(q, thang).is_some_and(|x| x == chi_s),
            Luat::ThangTapCanChi(q) => theo_thang(q, thang).is_some_and(|x| co(x, &gz)),
            Luat::ThangTapCan(q) => theo_thang(q, thang).is_some_and(|x| co(x, can_s)),
            Luat::ThangTapChi(q) => theo_thang(q, thang).is_some_and(|x| co(x, chi_s)),
            Luat::MuaCan(q) => theo_mua(q, mu).is_some_and(|x| co(x, can_s)),
            Luat::MuaChi(q) => {
                (r.factor == "母倉" && bc.tho_vuong && (chi_s == "巳" || chi_s == "午"))
                    || theo_mua(q, mu).is_some_and(|x| co(x, chi_s))
            }
            Luat::MuaCanChi(q) => theo_mua(q, mu).is_some_and(|x| co(x, &gz)),
            Luat::TapCanChi(q) => co(q, &gz),
            Luat::TapChi(q) => co(q, chi_s),
            Luat::TamHop(q) => q
                .iter()
                .find(|t| co(t, &bang_thang.month_branch))
                .is_some_and(|t| {
                    t.iter()
                        .any(|x| x == chi_s && *x != bang_thang.month_branch)
                }),
        };
        if trung {
            ds.push(&r.factor);
        }
    }

    let i = usize::from(thang) - 1;
    if BUJIANG[i].contains(&gz.as_str()) {
        ds.push("不將");
    }
    if chi == YANDUI[i] {
        ds.push("厭對");
    }
    if chi == XUEJI[i] {
        ds.push("血忌");
    }
    if BAFENG[mu].contains(&gz.as_str()) {
        ds.push("八風");
    }
    if bc.tho_vuong {
        ds.push("土王用事後");
    }
    if bc.phuc_xa {
        ds.push("伏社日");
    }
    let snap: HashSet<&str> = ds.iter().copied().collect();
    for (ten, goc) in ALIASES {
        if snap.contains(goc) || snap.contains(format!("{goc}日").as_str()) {
            ds.push(ten);
        }
    }
    let mut da = HashSet::with_capacity(ds.len());
    ds.retain(|x| da.insert(*x));
    ds
}

#[cfg(test)]
mod tests {
    use super::{BoiCanh, than_sat};
    use std::collections::{HashMap, HashSet};

    /// 60 ngày × 12 tháng của 諏吉寶鏡圖 (1797). Sách in tay nên mỗi sao lệch vài ô; những sao lệch
    /// nhiều hơn liệt kê ở `KHAC`, lý do ở `du-lieu/tri-thuc/trach_nhat/README.md`.
    #[test]
    fn khop_bao_kinh_do() {
        const KHAC: [&str; 5] = ["復日", "天狗", "天德", "王日", "月德"];
        const CAN: &str = "甲乙丙丁戊己庚辛壬癸";
        const CHI: &str = "子丑寅卯辰巳午未申酉戌亥";
        let mau: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../../du-lieu/tri-thuc/trach_nhat/bao_kinh_do.json"
        ))
        .unwrap();
        assert_eq!(mau.len(), 60);
        let bc = BoiCanh {
            tho_vuong: false,
            phuc_xa: false,
        };
        let chuan = |s: &str| s.replace('徳', "德").replace('隂', "陰");
        // Tên sao -> (số ô cả hai cùng có, số ô chỉ một bên có).
        let mut dem: HashMap<String, (u32, u32)> = HashMap::new();
        let mut truc_lech = 0;
        for d in &mau {
            let mut gz = d["ngay"].as_str().unwrap().chars();
            let can = CAN.find(gz.next().unwrap()).unwrap() / 3;
            let chi = CHI.find(gz.next().unwrap()).unwrap() / 3;
            for (thang, o) in (1..).zip(d["thang"].as_array().unwrap()) {
                let khk: HashSet<String> = than_sat(thang, can, chi, bc)
                    .into_iter()
                    .map(chuan)
                    .collect();
                let sach: HashSet<String> = ["tot", "xau"]
                    .iter()
                    .flat_map(|k| o[*k].as_array().unwrap())
                    .map(|x| chuan(x.as_str().unwrap()))
                    .collect();
                truc_lech +=
                    u32::from(!khk.contains(&format!("{}日", o["truc"].as_str().unwrap())));
                for x in khk.union(&sach) {
                    let e = dem.entry(x.clone()).or_default();
                    if khk.contains(x) && sach.contains(x) {
                        e.0 += 1;
                    } else {
                        e.1 += 1;
                    }
                }
            }
        }
        assert_eq!(truc_lech, 1);
        let chung: Vec<_> = dem.iter().filter(|(_, n)| n.0 > 0).collect();
        assert!(chung.len() > 70, "{}", chung.len());
        for (ten, (khop, lech)) in chung {
            assert!(
                *lech <= 12 || KHAC.contains(&ten.as_str()),
                "{ten}: khớp {khop}, lệch {lech}"
            );
        }
    }

    #[test]
    fn ngay_at_dau_thang_12() {
        // 2026-01-11 乙酉, tháng 丑 (12). Khác bản Python ở 天火, nay tháng này ở 卯.
        let f = than_sat(
            12,
            1,
            9,
            BoiCanh {
                tho_vuong: false,
                phuc_xa: false,
            },
        );
        assert_eq!(
            f,
            [
                "天徳合",
                "月徳合",
                "成日",
                "乙日",
                "酉日",
                "四相",
                "母倉",
                "五離",
                "臨日",
                "三合",
                "伐日",
                "鳴吠",
                "除神",
                "大煞",
                "天醫",
                "天喜"
            ]
        );
    }

    /// Ba bảng đã sửa theo sách ngày 22/12/2026 (`doi_chieu.yaml`: `tn_cuu_kham`, `tn_thien_hoa`).
    #[test]
    fn cuu_kham_thien_hoa_theo_sach() {
        const CHI: &str = "子丑寅卯辰巳午未申酉戌亥";
        let bc = BoiCanh {
            tho_vuong: false,
            phuc_xa: false,
        };
        // Chi của `sao` trong từng tháng, từ tháng Giêng.
        let bang = |sao: &str| -> String {
            (1..=12)
                .flat_map(|thang| {
                    CHI.chars().enumerate().filter_map(move |(chi, c)| {
                        // Can cùng chẵn lẻ với chi thì mới thành một ngày.
                        than_sat(thang, chi % 2, chi, bc)
                            .contains(&sao)
                            .then_some(c)
                    })
                })
                .collect()
        };
        for sao in ["九坎", "九焦"] {
            assert_eq!(bang(sao), "辰丑戌未卯子酉午寅亥申巳", "{sao}");
        }
        assert_eq!(bang("天火"), "子酉午卯子酉午卯子酉午卯");
        assert_eq!(bang("天火"), bang("災煞"));
    }
}
