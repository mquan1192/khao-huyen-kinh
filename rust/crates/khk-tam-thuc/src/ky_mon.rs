//! Kỳ Môn Độn Giáp: địa bàn và bảng cục của engine, thiên bàn, cửu tinh, bát môn, bát thần (phép 轉盤).
//!
//! Bản Rust của `skills/khk-tam-thuc/scripts/khk_qimen.py` và ba operator engine mà CLI nạp:
//! `CURRENT_RUN9604/QIMEN/qimen_core.py` (địa bàn), `CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py`
//! (bảng cục theo tiết, nguyên theo chi phù đầu) và `CURRENT_RUN13304/QIMEN/qimen_boundary_gate_c22.py`.

use serde::Serialize;

/// Âm độn hay dương độn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dun {
    /// Dương độn.
    Yang,
    /// Âm độn.
    Yin,
}

impl Dun {
    /// `YANG` / `YIN`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Yang => "YANG",
            Self::Yin => "YIN",
        }
    }

    /// Tên tiếng Việt.
    pub fn vi(self) -> &'static str {
        match self {
            Self::Yang => "Dương độn",
            Self::Yin => "Âm độn",
        }
    }
}

/// Thượng, trung, hạ nguyên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Yuan {
    /// Thượng nguyên.
    Upper,
    /// Trung nguyên.
    Middle,
    /// Hạ nguyên.
    Lower,
}

impl Yuan {
    /// `UPPER` / `MIDDLE` / `LOWER`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upper => "UPPER",
            Self::Middle => "MIDDLE",
            Self::Lower => "LOWER",
        }
    }

    /// Tên tiếng Việt.
    pub fn vi(self) -> &'static str {
        match self {
            Self::Upper => "Thượng nguyên",
            Self::Middle => "Trung nguyên",
            Self::Lower => "Hạ nguyên",
        }
    }

    /// Nguyên theo thứ tự 0, 1, 2.
    pub fn from_index(i: i64) -> Self {
        match i {
            0 => Self::Upper,
            1 => Self::Middle,
            _ => Self::Lower,
        }
    }

    /// Nguyên theo chi của phù đầu (子午卯酉 thượng, 寅申巳亥 trung, 辰戌丑未 hạ).
    pub fn of_branch(branch: &str) -> Option<Self> {
        match branch {
            "子" | "午" | "卯" | "酉" => Some(Self::Upper),
            "寅" | "申" | "巳" | "亥" => Some(Self::Middle),
            "辰" | "戌" | "丑" | "未" => Some(Self::Lower),
            _ => None,
        }
    }
}

/// Cách phù đầu gặp tiết: 超, 正授, 接, hoặc khối đặt nhuận 閏.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    /// Siêu thần: phù đầu tới trước tiết.
    Chao,
    /// Chính thụ: cùng ngày.
    ZhengShou,
    /// Tiếp khí: tiết tới trước phù đầu.
    Jie,
    /// Đặt nhuận: lặp lại tiết.
    Run,
}

impl Relation {
    /// Chữ Hán như bản Python.
    pub fn han(self) -> &'static str {
        match self {
            Self::Chao => "超",
            Self::ZhengShou => "正授",
            Self::Jie => "接",
            Self::Run => "閏",
        }
    }

    /// Lời dài (`KIND_VI`).
    pub fn kind_vi(self) -> &'static str {
        match self {
            Self::Chao => "siêu thần (phù đầu tới trước tiết)",
            Self::ZhengShou => "chính thụ (phù đầu trùng ngày giao tiết)",
            Self::Jie => "tiếp khí (tiết tới trước phù đầu)",
            Self::Run => "đặt nhuận (lặp lại tiết)",
        }
    }

    /// Lời ngắn (`KIND_SHORT_VI`).
    pub fn short_vi(self) -> &'static str {
        match self {
            Self::Chao => "siêu thần",
            Self::ZhengShou => "chính thụ",
            Self::Jie => "tiếp khí",
            Self::Run => "đặt nhuận",
        }
    }
}

/// Profile của router engine.
pub const ROUTER_PROFILE: &str = "QIMEN_FAQIAO_CTEXT_V1";

/// Bảng cục `JU_TABLE` của router theo kinh độ tiết: (kinh độ, độn, cục thượng, trung, hạ nguyên).
const JU_TABLE: [(u16, Dun, [u8; 3]); 24] = [
    (270, Dun::Yang, [1, 7, 4]),
    (285, Dun::Yang, [2, 8, 5]),
    (300, Dun::Yang, [3, 9, 6]),
    (315, Dun::Yang, [8, 5, 2]),
    (330, Dun::Yang, [9, 6, 3]),
    (345, Dun::Yang, [1, 7, 4]),
    (0, Dun::Yang, [3, 9, 6]),
    (15, Dun::Yang, [4, 1, 7]),
    (30, Dun::Yang, [5, 2, 8]),
    (45, Dun::Yang, [4, 1, 7]),
    (60, Dun::Yang, [5, 2, 8]),
    (75, Dun::Yang, [6, 3, 9]),
    (90, Dun::Yin, [9, 3, 6]),
    (105, Dun::Yin, [8, 2, 5]),
    (120, Dun::Yin, [7, 1, 4]),
    (135, Dun::Yin, [2, 5, 8]),
    (150, Dun::Yin, [1, 4, 7]),
    (165, Dun::Yin, [9, 3, 6]),
    (180, Dun::Yin, [7, 1, 4]),
    (195, Dun::Yin, [6, 9, 3]),
    (210, Dun::Yin, [5, 8, 2]),
    (225, Dun::Yin, [6, 9, 3]),
    (240, Dun::Yin, [5, 8, 2]),
    (255, Dun::Yin, [4, 7, 1]),
];

fn ju_row(longitude: u16) -> Option<(Dun, [u8; 3])> {
    JU_TABLE
        .iter()
        .find(|r| r.0 == longitude)
        .map(|&(_, d, c)| (d, c))
}

/// Kết quả `route()` của engine (chỉ trạng thái `EXECUTABLE_NAMED_PROFILE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    /// Phù đầu so với tiết.
    pub relation: Relation,
    /// Nguyên.
    pub yuan: Yuan,
    /// Độn.
    pub dun: Dun,
    /// Cục 1..9.
    pub ju: u8,
}

/// `route()` của engine: cục theo tiết (kinh độ), nguyên theo chi phù đầu; so mốc phù đầu với mốc tiết
/// (cùng là micro giây UTC). `None` khi engine chặn (tiết hoặc chi không có trong bảng).
pub fn route(
    term_longitude: u16,
    term_utc_us: i64,
    futou_utc_us: i64,
    futou_branch: &str,
) -> Option<Route> {
    let (dun, cuc) = ju_row(term_longitude)?;
    let yuan = Yuan::of_branch(futou_branch)?;
    let relation = match futou_utc_us.cmp(&term_utc_us) {
        std::cmp::Ordering::Equal => Relation::ZhengShou,
        std::cmp::Ordering::Less => Relation::Chao,
        std::cmp::Ordering::Greater => Relation::Jie,
    };
    let ju = cuc[match yuan {
        Yuan::Upper => 0,
        Yuan::Middle => 1,
        Yuan::Lower => 2,
    }];
    Some(Route {
        relation,
        yuan,
        dun,
        ju,
    })
}

const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
/// Lục nghi rồi tam kỳ, thứ tự xếp địa bàn của engine.
const YI_QI: [&str; 9] = ["戊", "己", "庚", "辛", "壬", "癸", "丁", "丙", "乙"];
/// Vòng 8 cung 坎 艮 震 巽 離 坤 兌 乾, thuận chiều kim đồng hồ.
const RING: [u8; 8] = [1, 8, 3, 4, 9, 2, 7, 6];

/// Cửu tinh theo cung gốc (`STARS` của engine).
pub fn star_of(palace: u8) -> &'static str {
    match palace {
        1 => "天蓬",
        2 => "天芮",
        3 => "天沖",
        4 => "天輔",
        5 => "天禽",
        6 => "天心",
        7 => "天柱",
        8 => "天任",
        _ => "天英",
    }
}

/// Bát môn theo cung gốc (`DOORS` của engine; cung 5 không có cửa).
fn door_of(palace: u8) -> &'static str {
    match palace {
        1 => "休",
        8 => "生",
        3 => "傷",
        4 => "杜",
        9 => "景",
        2 => "死",
        7 => "驚",
        _ => "開",
    }
}

/// Tên tiếng Việt của sao.
pub fn star_vi(star: &str) -> &'static str {
    match star {
        "天蓬" => "Thiên Bồng",
        "天芮" => "Thiên Nhuế",
        "天沖" => "Thiên Xung",
        "天輔" => "Thiên Phụ",
        "天禽" => "Thiên Cầm",
        "天心" => "Thiên Tâm",
        "天柱" => "Thiên Trụ",
        "天任" => "Thiên Nhậm",
        _ => "Thiên Anh",
    }
}

/// Tên tiếng Việt của cửa.
pub fn door_vi(door: &str) -> &'static str {
    match door {
        "休" => "Hưu",
        "生" => "Sinh",
        "傷" => "Thương",
        "杜" => "Đỗ",
        "景" => "Cảnh",
        "死" => "Tử",
        "驚" => "Kinh",
        _ => "Khai",
    }
}

/// Tên tiếng Việt của thần.
pub fn spirit_vi(spirit: &str) -> &'static str {
    match spirit {
        "直符" => "Trực Phù",
        "螣蛇" => "Đằng Xà",
        "太陰" => "Thái Âm",
        "六合" => "Lục Hợp",
        "白虎" => "Bạch Hổ",
        "玄武" => "Huyền Vũ",
        "九地" => "Cửu Địa",
        _ => "Cửu Thiên",
    }
}

const SRC_GE: &str = "歌";
const SRC_SACH: &str = "協紀辨方書 卷35, 遁甲演義 卷3";
/// (độ lệch theo chiều độn, tên, nguồn).
const SPIRITS: [(i32, &str, &str); 8] = [
    (0, "直符", SRC_GE),
    (1, "螣蛇", SRC_SACH),
    (2, "太陰", SRC_GE),
    (3, "六合", SRC_GE),
    (4, "白虎", SRC_SACH),
    (5, "玄武", SRC_SACH),
    (6, "九地", SRC_GE),
    (7, "九天", SRC_GE),
];

fn song_pattern(heaven: &str, earth: &str) -> Option<(&'static str, &'static str)> {
    Some(match (heaven, earth) {
        ("戊", "丙") => ("龍返首", "Thanh Long phản thủ (甲加丙)"),
        ("丙", "戊") => ("鳥跌穴", "Phi điểu điệt huyệt (丙加甲)"),
        ("乙", "辛") => ("龍逃走", "Thanh Long đào tẩu (乙加辛)"),
        ("辛", "乙") => ("虎猖狂", "Bạch Hổ xương cuồng (辛加乙)"),
        ("癸", "丁") => ("蛇夭矯", "Đằng Xà yêu kiểu (癸加丁)"),
        ("丁", "癸") => ("雀投江", "Chu Tước đầu giang (丁加癸)"),
        ("庚", "丙") => ("白入熒", "Thái Bạch nhập Huỳnh (庚加丙)"),
        ("丙", "庚") => ("熒入白", "Huỳnh nhập Thái Bạch (丙加庚)"),
        ("庚", "癸") => ("大格", "Đại cách (庚加癸)"),
        ("庚", "己") => ("刑格", "Hình cách (庚加己)"),
        ("庚", "壬") => ("上格", "Thượng cách (庚加壬)"),
        _ => return None,
    })
}

/// Lục nghi kích hình: can nghi → (tên Việt của tuần, cung kích hình).
fn liuyi_jixing(stem: &str) -> Option<(&'static str, u8)> {
    Some(match stem {
        "戊" => ("Giáp Tý", 3),
        "己" => ("Giáp Tuất", 2),
        "庚" => ("Giáp Thân", 8),
        "辛" => ("Giáp Ngọ", 9),
        "壬" => ("Giáp Thìn", 4),
        "癸" => ("Giáp Dần", 4),
        _ => return None,
    })
}

/// Địa bàn: can của mỗi cung 1..9 (chỉ số 0 bỏ trống). `earth_plate()` của engine.
pub fn earth_plate(dun: Dun, ju: u8) -> [&'static str; 10] {
    let d: i64 = if dun == Dun::Yang { 1 } else { -1 };
    let mut out = [""; 10];
    for (i, stem) in (0_i64..).zip(YI_QI) {
        let p = (i64::from(ju) - 1 + d * i).rem_euclid(9) + 1;
        out[usize::try_from(p).expect("cung 1..9")] = stem;
    }
    out
}

fn lodge(p: u8) -> u8 {
    if p == 5 { 2 } else { p }
}

fn ring_index(p: u8) -> i64 {
    let i = RING.iter().position(|&x| x == p).expect("cung trên vòng 8");
    i64::try_from(i).expect("nhỏ hơn 8")
}

fn ring_shift(src: u8, dst: u8) -> i64 {
    (ring_index(lodge(dst)) - ring_index(lodge(src))).rem_euclid(8)
}

fn rot(p: u8, k: i64) -> u8 {
    RING[usize::try_from((ring_index(p) + k).rem_euclid(8)).expect("0..8")]
}

/// Cách gọi tên trên một cung.
#[derive(Debug, Clone, Serialize)]
pub struct Pattern {
    /// Khóa (tên Hán).
    pub key: &'static str,
    /// Lời tiếng Việt.
    pub vi: String,
    /// Can thiên bàn.
    pub heaven: &'static str,
    /// Can địa bàn (không có ở lục nghi kích hình).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earth: Option<&'static str>,
}

/// Một cung của bàn. Cung 5 chỉ có `earth_stem` và `lodged_in`.
#[derive(Debug, Clone, Serialize)]
pub struct Palace {
    /// Số cung.
    pub palace: u8,
    /// Can địa bàn.
    pub earth_stem: &'static str,
    /// Cung gửi (chỉ cung 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lodged_in: Option<u8>,
    /// Phần của tám cung ngoài.
    #[serde(flatten)]
    pub outer: Option<OuterPalace>,
}

/// Phần thiên bàn, cửa, thần của một cung ngoài.
#[derive(Debug, Clone, Serialize)]
pub struct OuterPalace {
    /// Can địa bàn (cung 2 gồm cả can cung 5).
    pub earth_stems: Vec<&'static str>,
    /// Can thiên bàn.
    pub heaven_stems: Vec<&'static str>,
    /// Sao.
    pub stars: Vec<&'static str>,
    /// Cửa.
    pub door: &'static str,
    /// Thần.
    pub spirit: &'static str,
    /// Nguồn tên thần.
    pub spirit_source: &'static str,
    /// Cách gọi tên.
    pub patterns: Vec<Pattern>,
}

/// Trực phù.
#[derive(Debug, Clone, Serialize)]
pub struct Zhifu {
    /// Sao trực phù.
    pub star: &'static str,
    /// Tên Việt.
    pub vi: &'static str,
    /// Cung tới.
    pub to_palace: u8,
    /// Can giờ dùng để dời.
    pub hour_stem_used: &'static str,
}

/// Trực sử.
#[derive(Debug, Clone, Serialize)]
pub struct Zhishi {
    /// Cửa trực sử (kèm chữ 門).
    pub door: String,
    /// Tên Việt.
    pub vi: &'static str,
    /// Cung tới (cung 5 gửi 2).
    pub to_palace: u8,
    /// Cung đếm được.
    pub counted_palace: u8,
}

/// Tam độn ở một cung.
#[derive(Debug, Clone, Serialize)]
pub struct ThreeDun {
    /// Cung.
    pub palace: u8,
    /// Khóa.
    pub key: &'static str,
    /// Lời.
    pub vi: &'static str,
}

/// Kết quả `plates()`.
#[derive(Debug, Clone)]
pub struct Plates {
    /// Tuần thủ (甲子…).
    pub xun: &'static str,
    /// Can nghi của tuần.
    pub xun_yi: &'static str,
    /// Trực phù.
    pub zhifu: Zhifu,
    /// Trực sử.
    pub zhishi: Zhishi,
    /// Chín cung.
    pub palaces: Vec<Palace>,
    /// Tam độn.
    pub three_dun: Vec<ThreeDun>,
    /// Tinh phục ngâm.
    pub star_fuyin: bool,
    /// Tinh phản ngâm.
    pub star_fanyin: bool,
}

#[expect(
    clippy::too_many_lines,
    reason = "đi theo đúng thứ tự của plates() bản Python"
)]
/// Thiên bàn, sao, cửa, thần (phép chuyển bàn). `hour_gz60`: can chi giờ 0..59 (0 = 甲子).
pub fn plates(dun: Dun, hour_gz60: usize, earth: &[&'static str; 10]) -> Plates {
    let xun = hour_gz60 - hour_gz60 % 10;
    let (xun_name, lead_yi) = match xun {
        0 => ("甲子", "戊"),
        10 => ("甲戌", "己"),
        20 => ("甲申", "庚"),
        30 => ("甲午", "辛"),
        40 => ("甲辰", "壬"),
        _ => ("甲寅", "癸"),
    };
    let where_ = |stem: &str| -> u8 {
        (1..=9_u8)
            .find(|&p| earth[usize::from(p)] == stem)
            .expect("địa bàn có đủ 9 can")
    };
    let lead_palace = where_(lead_yi);
    let zhifu_star = star_of(lead_palace);
    let zhishi_door = door_of(lodge(lead_palace));
    let hour_stem = STEMS[hour_gz60 % 10];
    let target_stem = if hour_stem == "甲" {
        lead_yi
    } else {
        hour_stem
    };
    let target = where_(target_stem);

    let k = ring_shift(lead_palace, target);
    let mut heaven: [Vec<(&'static str, &'static str)>; 10] = Default::default();
    for p in RING {
        let q = rot(p, k);
        let mut moved = vec![(star_of(p), earth[usize::from(p)])];
        if p == 2 {
            moved.push((star_of(5), earth[5]));
        }
        heaven[usize::from(q)] = moved;
    }

    let steps = i64::try_from(hour_gz60 % 10).expect("nhỏ hơn 10");
    let d: i64 = if dun == Dun::Yang { 1 } else { -1 };
    let su_cung =
        u8::try_from((i64::from(lead_palace) - 1 + d * steps).rem_euclid(9) + 1).expect("1..9");
    let kd = ring_shift(lead_palace, su_cung);
    let mut door_at = [""; 10];
    for p in RING {
        door_at[usize::from(rot(p, kd))] = door_of(p);
    }

    let phu_cung = lodge(target);
    let mut spirit_at = [("", ""); 10];
    for (off, name, src) in SPIRITS {
        let o = if dun == Dun::Yang { off } else { -off };
        spirit_at[usize::from(rot(phu_cung, i64::from(o)))] = (name, src);
    }

    let mut palaces = Vec::with_capacity(9);
    for p in 1..=9_u8 {
        let pi = usize::from(p);
        if p == 5 {
            palaces.push(Palace {
                palace: 5,
                earth_stem: earth[5],
                lodged_in: Some(2),
                outer: None,
            });
            continue;
        }
        let h = &heaven[pi];
        let mut earth_all = vec![earth[pi]];
        if p == 2 {
            earth_all.push(earth[5]);
        }
        let mut patterns = Vec::new();
        for &(_, s) in h {
            for &e in &earth_all {
                if let Some((key, vi)) = song_pattern(s, e) {
                    patterns.push(Pattern {
                        key,
                        vi: vi.to_owned(),
                        heaven: s,
                        earth: Some(e),
                    });
                }
            }
        }
        for &(_, s) in h {
            if s != lead_yi {
                continue;
            }
            if let Some((ten, cung)) = liuyi_jixing(s)
                && cung == p
            {
                patterns.push(Pattern {
                    key: "六儀擊刑",
                    vi: format!("Lục nghi kích hình (六儀擊刑): {s} ({ten}) tới cung {p}"),
                    heaven: s,
                    earth: None,
                });
            }
        }
        palaces.push(Palace {
            palace: p,
            earth_stem: earth[pi],
            lodged_in: None,
            outer: Some(OuterPalace {
                earth_stems: earth_all,
                heaven_stems: h.iter().map(|&(_, s)| s).collect(),
                stars: h.iter().map(|&(st, _)| st).collect(),
                door: door_at[pi],
                spirit: spirit_at[pi].0,
                spirit_source: spirit_at[pi].1,
                patterns,
            }),
        });
    }

    let mut three_dun = Vec::new();
    for x in &palaces {
        let Some(o) = &x.outer else { continue };
        let hs = &o.heaven_stems;
        if hs.contains(&"丙") && o.door == "生" && o.earth_stems.contains(&"丁") {
            three_dun.push(ThreeDun {
                palace: x.palace,
                key: "天遁",
                vi: "Thiên độn: 生門 + thiên 丙 + địa 丁",
            });
        }
        if hs.contains(&"乙") && o.door == "開" && o.earth_stems.contains(&"己") {
            three_dun.push(ThreeDun {
                palace: x.palace,
                key: "地遁",
                vi: "Địa độn: 開門 + thiên 乙 + địa 己",
            });
        }
        if hs.contains(&"丁") && o.door == "休" && o.spirit == "太陰" {
            three_dun.push(ThreeDun {
                palace: x.palace,
                key: "人遁",
                vi: "Nhân độn: 休門 + thiên 丁 + 太陰",
            });
        }
    }

    Plates {
        xun: xun_name,
        xun_yi: lead_yi,
        zhifu: Zhifu {
            star: zhifu_star,
            vi: star_vi(zhifu_star),
            to_palace: lodge(target),
            hour_stem_used: target_stem,
        },
        zhishi: Zhishi {
            door: format!("{zhishi_door}門"),
            vi: door_vi(zhishi_door),
            to_palace: lodge(su_cung),
            counted_palace: su_cung,
        },
        palaces,
        three_dun,
        star_fuyin: k == 0,
        star_fanyin: k == 4,
    }
}

#[cfg(test)]
mod tests {
    use super::{Dun, STEMS, earth_plate, plates};

    const BRANCHES: [&str; 12] = [
        "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
    ];

    fn gz60(s: &str) -> usize {
        (0..60)
            .find(|i| format!("{}{}", STEMS[i % 10], BRANCHES[i % 12]) == s)
            .expect("can chi hợp lệ")
    }

    #[test]
    fn dia_ban_duong_1_cuc() {
        // Dương 1 cục: 戊 ở 1, 己 ở 2, … 乙 ở 9.
        let e = earth_plate(Dun::Yang, 1);
        assert_eq!(
            &e[1..],
            ["戊", "己", "庚", "辛", "壬", "癸", "丁", "丙", "乙"]
        );
        let e = earth_plate(Dun::Yin, 9);
        assert_eq!(e[9], "戊");
        assert_eq!(e[8], "己");
    }

    /// (độn, cục, giờ, sao trực phù, cung tới, (can thiên bàn, cung), can địa bàn ở cung đó).
    type Ca = (
        Dun,
        u8,
        &'static str,
        Option<&'static str>,
        Option<u8>,
        Option<(&'static str, u8)>,
        Option<&'static str>,
    );

    /// Các ví dụ 假如… trong 遁甲演義 卷二 (bảng `STEM_EXAMPLES` của test Python).
    const CA_SACH: [Ca; 20] = [
        (
            Dun::Yang,
            9,
            "辛未",
            Some("天英"),
            Some(3),
            Some(("丙", 9)),
            Some("戊"),
        ),
        (
            Dun::Yang,
            3,
            "丁卯",
            Some("天沖"),
            Some(9),
            Some(("丙", 3)),
            Some("戊"),
        ),
        (
            Dun::Yang,
            1,
            "丙寅",
            Some("天蓬"),
            Some(8),
            Some(("戊", 8)),
            Some("丙"),
        ),
        (
            Dun::Yin,
            2,
            "己亥",
            Some("天任"),
            Some(1),
            Some(("乙", 8)),
            Some("辛"),
        ),
        (
            Dun::Yin,
            2,
            "壬申",
            Some("天芮"),
            None,
            Some(("辛", 3)),
            Some("乙"),
        ),
        (
            Dun::Yin,
            3,
            "壬申",
            Some("天沖"),
            Some(8),
            Some(("丁", 7)),
            Some("癸"),
        ),
        (
            Dun::Yang,
            4,
            "戊子",
            Some("天心"),
            Some(4),
            Some(("癸", 1)),
            Some("丁"),
        ),
        (
            Dun::Yin,
            4,
            "丙寅",
            Some("天輔"),
            Some(6),
            Some(("庚", 8)),
            Some("癸"),
        ),
        (
            Dun::Yang,
            8,
            "丁卯",
            Some("天任"),
            Some(2),
            Some(("庚", 9)),
            Some("己"),
        ),
        (
            Dun::Yin,
            5,
            "丙寅",
            Some("天禽"),
            Some(7),
            Some(("庚", 4)),
            Some("己"),
        ),
        (Dun::Yang, 2, "己丑", Some("天輔"), Some(3), None, None),
        (
            Dun::Yang,
            3,
            "丙寅",
            Some("天沖"),
            Some(1),
            Some(("庚", 4)),
            Some("己"),
        ),
        (
            Dun::Yang,
            5,
            "戊戌",
            Some("天任"),
            Some(2),
            Some(("丙", 7)),
            Some("庚"),
        ),
        (
            Dun::Yin,
            6,
            "丙寅",
            Some("天心"),
            None,
            Some(("丙", 4)),
            Some("庚"),
        ),
        (
            Dun::Yang,
            4,
            "壬申",
            Some("天輔"),
            Some(8),
            Some(("庚", 2)),
            Some("丙"),
        ),
        (
            Dun::Yin,
            3,
            "戊寅",
            Some("天芮"),
            Some(3),
            Some(("庚", 2)),
            Some("丙"),
        ),
        (
            Dun::Yang,
            5,
            "庚午",
            Some("天禽"),
            Some(7),
            Some(("戊", 7)),
            Some("庚"),
        ),
        (
            Dun::Yang,
            2,
            "壬申",
            Some("天芮"),
            Some(6),
            Some(("庚", 2)),
            None,
        ),
        (Dun::Yang, 9, "庚午", Some("天英"), Some(2), None, None),
        (Dun::Yin, 4, "庚寅", None, None, Some(("丙", 6)), None),
    ];

    /// `test_book_stem_examples`.
    #[test]
    fn vi_du_can_trong_sach() {
        for (dun, ju, gio, sao, toi, can, dia) in CA_SACH {
            let r = plates(dun, gz60(gio), &earth_plate(dun, ju));
            if let Some(sao) = sao {
                assert_eq!(r.zhifu.star, sao, "{gio}");
            }
            if let Some(toi) = toi {
                assert_eq!(r.zhifu.to_palace, toi, "{gio}");
            }
            let cung = |p: u8| {
                r.palaces
                    .iter()
                    .find(|x| x.palace == p)
                    .and_then(|x| x.outer.as_ref())
                    .expect("cung ngoài")
            };
            if let Some((can, p)) = can {
                assert!(cung(p).heaven_stems.contains(&can), "{gio}");
                if let Some(dia) = dia {
                    assert!(cung(p).earth_stems.contains(&dia), "{gio}");
                }
            }
        }
    }

    /// `test_book_door_and_three_dun_examples`: 天遁 ở cung 1.
    #[test]
    fn vi_du_thien_don() {
        let r = plates(Dun::Yang, gz60("乙酉"), &earth_plate(Dun::Yang, 4));
        assert_eq!((r.zhifu.star, r.zhifu.to_palace), ("天心", 3));
        assert_eq!((r.zhishi.door.as_str(), r.zhishi.to_palace), ("開門", 7));
        assert!(r.three_dun.iter().any(|d| d.key == "天遁" && d.palace == 1));
    }

    #[test]
    fn gio_giap_ty_la_phuc_ngam() {
        let e = earth_plate(Dun::Yang, 1);
        let p = plates(Dun::Yang, 0, &e);
        assert!(p.star_fuyin);
        assert_eq!(p.zhifu.star, "天蓬");
        assert_eq!(p.zhishi.door, "休門");
    }
}
