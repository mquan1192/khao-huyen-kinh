//! Thái Ất 歲計 theo 太乙金鏡式經 (王希明, bản 四庫全書).
//!
//! Bản Rust của `skills/khk-tam-thuc/scripts/khk_taiyi.py` (phần lập lá số năm) và operator engine
//! `CURRENT_RUN16654/TAIYI/annual_palace_c33.py` mà CLI dùng để kiểm chéo cung Thái Ất và Kế thần.

use serde::Serialize;

/// Năm gốc: 唐開元十二年 甲子.
pub const EPOCH_YEAR: i128 = 724;
/// Tích niên tới năm gốc.
pub const EPOCH_ACCUMULATED: i128 = 1_937_281;
/// Profile của lá số.
pub const PROFILE: &str = "TAIYI_JINJING_SIKU_SUIJI_V1";
/// Profile của operator engine.
pub const ENGINE_PROFILE: &str = "TAIYI_JINJING_SIKU_ONE_BASED_V1";

/// 十六神 theo 卷二, vòng thuận 子→丑→艮→寅…→亥: (vị trí, thần).
const RING16: [(&str, &str); 16] = [
    ("子", "地主"),
    ("丑", "陽德"),
    ("艮", "和德"),
    ("寅", "呂申"),
    ("卯", "高叢"),
    ("辰", "太陽"),
    ("巽", "大炅"),
    ("巳", "大神"),
    ("午", "大威"),
    ("未", "天道"),
    ("坤", "大武"),
    ("申", "武德"),
    ("酉", "太蔟"),
    ("戌", "陰主"),
    ("乾", "陰德"),
    ("亥", "大義"),
];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const ROLES: [&str; 3] = ["治天", "治地", "治人"];
const DOORS: [&str; 8] = ["開", "休", "生", "傷", "杜", "景", "死", "驚"];
const YANG_PALACES: [u8; 8] = [1, 2, 3, 4, 6, 7, 8, 9];

/// Tên Việt của thần.
pub fn god_vi(god: &str) -> &'static str {
    match god {
        "地主" => "Địa Chủ",
        "陽德" => "Dương Đức",
        "和德" => "Hòa Đức",
        "呂申" => "Lã Thân",
        "高叢" => "Cao Tùng",
        "太陽" => "Thái Dương",
        "大炅" => "Đại Quýnh",
        "大神" => "Đại Thần",
        "大威" => "Đại Uy",
        "天道" => "Thiên Đạo",
        "大武" => "Đại Vũ",
        "武德" => "Vũ Đức",
        "太蔟" => "Thái Thốc",
        "陰主" => "Âm Chủ",
        "陰德" => "Âm Đức",
        _ => "Đại Nghĩa",
    }
}

/// Chữ Hán của cung (theo số cung Thái Ất).
pub fn palace_han(n: u8) -> &'static str {
    ["", "乾", "離", "艮", "震", "中", "兌", "坤", "坎", "巽"][usize::from(n)]
}

/// Tên Việt của cung.
pub fn palace_vi(n: u8) -> &'static str {
    [
        "", "Càn 1", "Ly 2", "Cấn 3", "Chấn 4", "Trung 5", "Đoài 6", "Khôn 7", "Khảm 8", "Tốn 9",
    ][usize::from(n)]
}

/// Lời Việt của vai trò năm.
pub fn role_vi(role: &str) -> &'static str {
    match role {
        "治天" => "trị thiên",
        "治地" => "trị địa",
        _ => "trị nhân",
    }
}

/// Tên Việt của cửa.
pub fn door_vi(door: &str) -> &'static str {
    match door {
        "開" => "Khai",
        "休" => "Hưu",
        "生" => "Sinh",
        "傷" => "Thương",
        "杜" => "Đỗ",
        "景" => "Cảnh",
        "死" => "Tử",
        _ => "Kinh",
    }
}

/// Số cung của vị trí chính cung trên vòng 16 (`PALACE_AT`); `None` với gian thần.
fn palace_at(pos: &str) -> Option<u8> {
    match pos {
        "乾" => Some(1),
        "午" => Some(2),
        "艮" => Some(3),
        "卯" => Some(4),
        "酉" => Some(6),
        "坤" => Some(7),
        "子" => Some(8),
        "巽" => Some(9),
        _ => None,
    }
}

fn pos_of(p: &str) -> usize {
    RING16
        .iter()
        .position(|&(x, _)| x == p)
        .expect("vị trí có trên vòng 16")
}

fn god_index(g: &str) -> usize {
    RING16
        .iter()
        .position(|&(_, x)| x == g)
        .expect("thần có trên vòng 16")
}

fn palace_pos(n: u8) -> usize {
    RING16
        .iter()
        .position(|&(x, _)| palace_at(x) == Some(n))
        .expect("cung Thái Ất có trên vòng 16")
}

/// 天目 18 bước dương cục: khởi 武德, thuận 16 thần, gặp 陰德, 大武 thì dừng thêm một bước.
fn tianmu_yang(i: usize) -> &'static str {
    let mut out = Vec::with_capacity(20);
    let mut k = god_index("武德");
    while out.len() < 18 {
        let g = RING16[k % 16].1;
        out.push(g);
        if g == "陰德" || g == "大武" {
            out.push(g);
        }
        k += 1;
    }
    out[i]
}

fn one_based(v: i128, m: i128) -> i128 {
    let r = v.rem_euclid(m);
    if r == 0 { m } else { r }
}

fn small(v: i128) -> usize {
    usize::try_from(v).expect("phần dư nhỏ")
}

/// Lỗi lập lá số năm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaiyiError {
    /// Mã lỗi.
    pub code: &'static str,
    /// Lời báo.
    pub message: &'static str,
}

/// Đại tướng và tham tướng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Generals {
    /// Đại tướng.
    pub big: u8,
    /// Tham tướng.
    pub deputy: u8,
}

/// Một quan hệ 掩 / 囚 / 關 / 格 / 對.
#[derive(Debug, Clone, Serialize)]
pub struct Relation {
    /// Khóa.
    pub key: &'static str,
    /// Lời.
    pub vi: String,
    /// Nguồn.
    pub source: &'static str,
}

/// Lá số Thái Ất của một năm (`year_chart`).
#[derive(Debug, Clone)]
pub struct YearChart {
    /// Năm.
    pub year: i128,
    /// Tích niên.
    pub accumulated_years: i128,
    /// Can chi năm.
    pub year_ganzhi: String,
    /// Hợp thần.
    pub hexin: &'static str,
    /// Kỷ.
    pub ji: i128,
    /// Năm thứ mấy trong cung.
    pub year_in_palace: i128,
    /// Vai trò năm.
    pub role: &'static str,
    /// Cửa.
    pub door: &'static str,
    /// Năm thứ mấy trong cửa.
    pub year_in_door: i128,
    /// Cục 1..72.
    pub ju: u8,
    /// Cung Thái Ất.
    pub taiyi_palace: u8,
    /// Thiên mục (Văn Xương).
    pub tianmu: &'static str,
    /// Kế thần.
    pub jishen: &'static str,
    /// Thủy kích.
    pub shiji: &'static str,
    /// Chủ toán.
    pub host_suan: u32,
    /// Khách toán.
    pub guest_suan: u32,
    /// Tướng chủ.
    pub host_generals: Generals,
    /// Tướng khách.
    pub guest_generals: Generals,
    /// Quan hệ.
    pub relations: Vec<Relation>,
}

/// 卷二 第八: chính cung tính số của nó, gian thần thêm một, đếm thuận tới cung Thái Ất thì dừng.
fn count_suan(start_pos: usize, taiyi_palace: u8) -> u32 {
    let target = palace_pos(taiyi_palace);
    let first = RING16[start_pos].0;
    let mut total = u32::from(palace_at(first).unwrap_or(1));
    if palace_at(first).is_some() && start_pos == target {
        return total;
    }
    let mut i = (start_pos + 1) % 16;
    while i != target {
        total += u32::from(palace_at(RING16[i].0).unwrap_or(0));
        i = (i + 1) % 16;
    }
    total
}

fn general_palace(suan: u32) -> Generals {
    let big = if suan.is_multiple_of(10) {
        suan / 10
    } else {
        suan % 10
    };
    let deputy = (big * 3) % 10;
    Generals {
        big: u8::try_from(big).expect("toán nhỏ hơn 100"),
        deputy: u8::try_from(deputy).expect("nhỏ hơn 10"),
    }
}

fn relations(tp: u8, tianmu: &str, shiji: &str, host: Generals, guest: Generals) -> Vec<Relation> {
    let pos_palace = |god: &str| palace_at(RING16[god_index(god)].0);
    let opposite = |p: u8| -> Option<u8> {
        match p {
            1 => Some(9),
            9 => Some(1),
            2 => Some(8),
            8 => Some(2),
            3 => Some(7),
            7 => Some(3),
            4 => Some(6),
            6 => Some(4),
            _ => None,
        }
    };
    let mut out = Vec::new();
    let wenchang_p = pos_palace(tianmu);
    let shiji_p = pos_palace(shiji);
    if shiji_p == Some(tp) {
        out.push(Relation {
            key: "掩",
            vi: "Yểm: Thủy Kích lâm cung Thái Ất".into(),
            source: "卷三 推掩法",
        });
    }
    let gens = [
        ("主大將", host.big),
        ("主參將", host.deputy),
        ("客大將", guest.big),
        ("客參將", guest.deputy),
    ];
    let mut inmates: Vec<&str> = gens
        .iter()
        .filter(|&&(_, v)| v == tp)
        .map(|&(k, _)| k)
        .collect();
    if wenchang_p == Some(tp) {
        inmates.insert(0, "文昌");
    }
    if !inmates.is_empty() {
        out.push(Relation {
            key: "囚",
            vi: format!("Tù: {} cùng cung Thái Ất", inmates.join(", ")),
            source: "卷三 推囚法",
        });
    }
    if host.big == guest.big || host.deputy == guest.deputy {
        out.push(Relation {
            key: "關",
            vi: "Quan: tướng chủ và tướng khách cùng cung".into(),
            source: "卷三 推闗法",
        });
    }
    let opp = opposite(tp);
    if (shiji_p.is_some() && opp == shiji_p)
        || opp.is_some_and(|o| o == guest.big || o == guest.deputy)
    {
        out.push(Relation {
            key: "格",
            vi: "Cách: Thủy Kích hoặc tướng khách ở cung đối Thái Ất".into(),
            source: "卷三 推格法",
        });
    }
    if wenchang_p.is_some() && opp == wenchang_p {
        out.push(Relation {
            key: "對",
            vi: "Đối: Văn Xương ở cung đối Thái Ất".into(),
            source: "卷三 推對法",
        });
    }
    out
}

/// Lá số Thái Ất của năm can chi `year` (năm dương lịch, tính từ Lập Xuân).
///
/// # Errors
/// `YEAR_OUT_OF_RANGE` khi năm trước thượng nguyên (tích niên không dương).
pub fn year_chart(year: i128) -> Result<YearChart, TaiyiError> {
    let acc = EPOCH_ACCUMULATED + (year - EPOCH_YEAR);
    if acc <= 0 {
        return Err(TaiyiError {
            code: "YEAR_OUT_OF_RANGE",
            message: "trước thượng nguyên",
        });
    }
    let ju_i = one_based(one_based(acc, 360), 72);
    let ju = small(ju_i);
    let taiyi_palace = YANG_PALACES[(ju - 1) / 3 % 8];
    let tianmu = tianmu_yang((ju - 1) % 18);
    let jishen = BRANCHES[(2 + 12 * 6 - (ju - 1)) % 12];
    let tm_pos = god_index(tianmu);
    let shiji_pos = (tm_pos + pos_of("艮") + 16 - pos_of(jishen)) % 16;
    let shiji = RING16[shiji_pos].1;
    let host_suan = count_suan(tm_pos, taiyi_palace);
    let guest_suan = count_suan(shiji_pos, taiyi_palace);
    let host_generals = general_palace(host_suan);
    let guest_generals = general_palace(guest_suan);

    let r24 = one_based(acc, 24);
    let gz = small(one_based(acc, 60) - 1);
    let yb = BRANCHES[gz % 12];
    let hexin = match yb {
        "子" => "丑",
        "丑" => "子",
        "寅" => "亥",
        "亥" => "寅",
        "卯" => "戌",
        "戌" => "卯",
        "辰" => "酉",
        "酉" => "辰",
        "巳" => "申",
        "申" => "巳",
        "午" => "未",
        _ => "午",
    };
    let r240 = one_based(acc, 240);
    Ok(YearChart {
        year,
        accumulated_years: acc,
        year_ganzhi: format!("{}{}", STEMS[gz % 10], BRANCHES[gz % 12]),
        hexin,
        ji: (one_based(acc, 360) - 1) / 60 + 1,
        year_in_palace: (r24 - 1) % 3 + 1,
        role: ROLES[small((r24 - 1) % 3)],
        door: DOORS[small((r240 - 1) / 30)],
        year_in_door: (r240 - 1) % 30 + 1,
        ju: u8::try_from(ju).expect("cục 1..72"),
        taiyi_palace,
        tianmu,
        jishen,
        shiji,
        host_suan,
        guest_suan,
        host_generals,
        guest_generals,
        relations: relations(taiyi_palace, tianmu, shiji, host_generals, guest_generals),
    })
}

/// `annual_taiyi()` và `jishen()` của operator engine: (cung Thái Ất, Kế thần) theo tích niên dương.
pub fn engine_annual(acc: i128) -> Option<(u8, &'static str)> {
    const FROM_YIN: [&str; 12] = [
        "寅", "丑", "子", "亥", "戌", "酉", "申", "未", "午", "巳", "辰", "卯",
    ];
    if acc <= 0 {
        return None;
    }
    let c = one_based(acc, 24);
    let palace = YANG_PALACES[small((c - 1) / 3)];
    let j = one_based(acc, 60);
    Some((palace, FROM_YIN[small((j - 1) % 12)]))
}

#[cfg(test)]
mod tests {
    use super::{engine_annual, year_chart};

    #[test]
    fn nam_goc_724() {
        let c = year_chart(724).expect("năm hợp lệ");
        assert_eq!(c.accumulated_years, 1_937_281);
        assert_eq!(c.year_ganzhi, "甲子");
    }

    #[test]
    fn khop_engine_moi_cuc() {
        for y in 1900..2100 {
            let c = year_chart(y).expect("năm hợp lệ");
            assert_eq!(
                engine_annual(c.accumulated_years),
                Some((c.taiyi_palace, c.jishen))
            );
        }
    }

    #[test]
    fn truoc_thuong_nguyen() {
        assert!(year_chart(724 - 1_937_281).is_err());
        assert!(year_chart(724 - 1_937_280).is_ok());
    }
}
