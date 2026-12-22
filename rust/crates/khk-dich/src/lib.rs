//! Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa (KHK).
//!
//! Bản Rust của `skills/khk-luc-hao/scripts/khk_dich.py` và các operator engine nó gọi
//! (`najia_six_spirits_k3`, `shi_ying_dynamic_k3`, `six_kin_e3`, `fushen_k3`, `useful_god_e3`,
//! `temporal_strength_e3`, `meihua_profiles_v2`, `meihua_body_use_e3`).
//!
//! - 8 quái, 64 quẻ theo 京房八宮: 八純 → biến hào 1..5 → 返變四爻 (遊魂) → 內卦再變八純 (歸魂).
//! - Tên quẻ lấy từ bảng sinh sẵn [`ten_que`], không đọc lại bảng Wikisource lúc chạy.
//! - Vạch quẻ luôn từ dưới lên (hào 1 = hào sơ). 1 = dương, 0 = âm.

pub mod luc_hao_sau;
mod ten_que;

use serde_json::{Map, Value, json};

/// Số hiệu engine (`ENGINE_RUN`) và profile mà CLI Python báo trong kết quả.
pub const PROFILE_NAJIA: &str = "ZENSHAN_BUYI_WIKISOURCE_AUGMENTED_NAJIA_K3";
/// Profile thế ứng, phục thần.
pub const PROFILE_MAIN: &str = "ZENSHAN_BUYI_MAIN_K3";
/// Profile của phép tính số quẻ theo thời gian.
pub const TIME_PROFILE: &str = "MEIHUA_TIME_NUMBER_DIGITAL_WITNESS_V1";

/// Mười thiên can.
pub const STEMS: &str = "甲乙丙丁戊己庚辛壬癸";
/// Mười hai địa chi.
pub const BRANCHES: &str = "子丑寅卯辰巳午未申酉戌亥";
const BRANCH_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
const SPIRIT_HAN: [&str; 6] = ["青龍", "朱雀", "勾陳", "螣蛇", "白虎", "玄武"];
const SPIRIT_VI: [&str; 6] = [
    "Thanh Long",
    "Chu Tước",
    "Câu Trần",
    "Đằng Xà",
    "Bạch Hổ",
    "Huyền Vũ",
];
const STAGE_VI: [&str; 8] = [
    "Bát thuần",
    "Nhất thế",
    "Nhị thế",
    "Tam thế",
    "Tứ thế",
    "Ngũ thế",
    "Du hồn",
    "Quy hồn",
];
const STAGE_HAN: [&str; 8] = [
    "八純", "一世", "二世", "三世", "四世", "五世", "遊魂", "歸魂",
];

/// Địa chi theo chỉ số 0..12.
pub fn branch_han(i: usize) -> &'static str {
    BRANCHES
        .char_indices()
        .nth(i)
        .map_or("", |(p, c)| &BRANCHES[p..p + c.len_utf8()])
}

/// Địa chi theo chữ Hán; `None` nếu không phải một chi.
pub fn branch_index(s: &str) -> Option<usize> {
    let mut it = s.chars();
    let c = it.next()?;
    if it.next().is_some() {
        return None;
    }
    BRANCHES.chars().position(|b| b == c)
}

/// Tên Việt của địa chi.
pub fn branch_vi(i: usize) -> &'static str {
    BRANCH_VI[i]
}

/// Thiên can theo chỉ số 0..10.
pub fn stem_han(i: usize) -> &'static str {
    STEMS
        .char_indices()
        .nth(i)
        .map_or("", |(p, c)| &STEMS[p..p + c.len_utf8()])
}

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
    /// Tên mã trong JSON (`WOOD`, `FIRE`, ...).
    pub fn ma(self) -> &'static str {
        match self {
            Self::Moc => "WOOD",
            Self::Hoa => "FIRE",
            Self::Tho => "EARTH",
            Self::Kim => "METAL",
            Self::Thuy => "WATER",
        }
    }

    /// Tên tiếng Việt.
    pub fn vi(self) -> &'static str {
        match self {
            Self::Moc => "Mộc",
            Self::Hoa => "Hỏa",
            Self::Tho => "Thổ",
            Self::Kim => "Kim",
            Self::Thuy => "Thủy",
        }
    }

    /// Hành mà `self` sinh ra (`GEN`).
    #[must_use]
    pub fn sinh(self) -> Self {
        match self {
            Self::Moc => Self::Hoa,
            Self::Hoa => Self::Tho,
            Self::Tho => Self::Kim,
            Self::Kim => Self::Thuy,
            Self::Thuy => Self::Moc,
        }
    }

    /// Hành mà `self` khắc (`CTRL`).
    #[must_use]
    pub fn khac(self) -> Self {
        match self {
            Self::Moc => Self::Tho,
            Self::Tho => Self::Thuy,
            Self::Thuy => Self::Hoa,
            Self::Hoa => Self::Kim,
            Self::Kim => Self::Moc,
        }
    }
}

/// Hành của địa chi (chỉ số 0..12).
pub fn branch_hanh(i: usize) -> Hanh {
    [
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
    ][i]
}

/// Quan hệ của `b` đối với `a`: `SAME`, `B_GENERATES_A`, `A_GENERATES_B`, `B_CONTROLS_A`, `A_CONTROLS_B`.
pub fn element_relation(a: Hanh, b: Hanh) -> &'static str {
    if a == b {
        "SAME"
    } else if b.sinh() == a {
        "B_GENERATES_A"
    } else if a.sinh() == b {
        "A_GENERATES_B"
    } else if b.khac() == a {
        "B_CONTROLS_A"
    } else {
        "A_CONTROLS_B"
    }
}

/// Địa chi xung với chi `i` (`CLASH`).
pub fn clash(i: usize) -> usize {
    (i + 6) % 12
}

/// Địa chi hợp với chi `i` (`COMBINE`).
pub fn combine(i: usize) -> usize {
    (13 - i) % 12
}

/// Lục thân.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LucThan {
    /// 父母.
    PhuMau,
    /// 兄弟.
    HuynhDe,
    /// 官鬼.
    QuanQuy,
    /// 妻財.
    TheTai,
    /// 子孫.
    TuTon,
}

impl LucThan {
    /// Chữ Hán.
    pub fn han(self) -> &'static str {
        match self {
            Self::PhuMau => "父母",
            Self::HuynhDe => "兄弟",
            Self::QuanQuy => "官鬼",
            Self::TheTai => "妻財",
            Self::TuTon => "子孫",
        }
    }

    /// Tên Việt.
    pub fn vi(self) -> &'static str {
        match self {
            Self::PhuMau => "Phụ Mẫu",
            Self::HuynhDe => "Huynh Đệ",
            Self::QuanQuy => "Quan Quỷ",
            Self::TheTai => "Thê Tài",
            Self::TuTon => "Tử Tôn",
        }
    }

    /// Đọc từ chữ Hán.
    pub fn tu_han(s: &str) -> Option<Self> {
        [
            Self::PhuMau,
            Self::HuynhDe,
            Self::QuanQuy,
            Self::TheTai,
            Self::TuTon,
        ]
        .into_iter()
        .find(|k| k.han() == s)
    }
}

/// `six_kin_e3.kin`: lục thân của hào theo hành của cung.
pub fn kin(cung: Hanh, hao: Hanh) -> LucThan {
    if cung == hao {
        LucThan::HuynhDe
    } else if hao.sinh() == cung {
        LucThan::PhuMau
    } else if cung.sinh() == hao {
        LucThan::TuTon
    } else if hao.khac() == cung {
        LucThan::QuanQuy
    } else {
        LucThan::TheTai
    }
}

/// Nhãn Việt của hào: `Phụ Mẫu Tý Thủy`.
pub fn label_vi(kin: LucThan, branch: usize, hanh: Hanh) -> String {
    format!("{} {} {}", kin.vi(), branch_vi(branch), hanh.vi())
}

/// Một quái trong bát quái.
#[derive(Debug, Clone, Copy)]
pub struct Quai {
    /// Chữ Hán.
    pub han: &'static str,
    /// Vạch từ dưới lên.
    pub bits: [u8; 3],
    /// Số Tiên Thiên (乾一 ... 坤八).
    pub xiantian: u8,
    /// Ngũ hành.
    pub hanh: Hanh,
    /// Tên Việt.
    pub vi: &'static str,
    /// Tượng (Hán).
    pub image: &'static str,
    /// Tượng (Việt).
    pub image_vi: &'static str,
}

/// Bát quái theo thứ tự cung 乾兌離震巽坎艮坤 (cũng là thứ tự số Tiên Thiên 1..8).
pub const QUAI: [Quai; 8] = [
    Quai {
        han: "乾",
        bits: [1, 1, 1],
        xiantian: 1,
        hanh: Hanh::Kim,
        vi: "Càn",
        image: "天",
        image_vi: "Thiên",
    },
    Quai {
        han: "兌",
        bits: [1, 1, 0],
        xiantian: 2,
        hanh: Hanh::Kim,
        vi: "Đoài",
        image: "澤",
        image_vi: "Trạch",
    },
    Quai {
        han: "離",
        bits: [1, 0, 1],
        xiantian: 3,
        hanh: Hanh::Hoa,
        vi: "Ly",
        image: "火",
        image_vi: "Hỏa",
    },
    Quai {
        han: "震",
        bits: [1, 0, 0],
        xiantian: 4,
        hanh: Hanh::Moc,
        vi: "Chấn",
        image: "雷",
        image_vi: "Lôi",
    },
    Quai {
        han: "巽",
        bits: [0, 1, 1],
        xiantian: 5,
        hanh: Hanh::Moc,
        vi: "Tốn",
        image: "風",
        image_vi: "Phong",
    },
    Quai {
        han: "坎",
        bits: [0, 1, 0],
        xiantian: 6,
        hanh: Hanh::Thuy,
        vi: "Khảm",
        image: "水",
        image_vi: "Thủy",
    },
    Quai {
        han: "艮",
        bits: [0, 0, 1],
        xiantian: 7,
        hanh: Hanh::Tho,
        vi: "Cấn",
        image: "山",
        image_vi: "Sơn",
    },
    Quai {
        han: "坤",
        bits: [0, 0, 0],
        xiantian: 8,
        hanh: Hanh::Tho,
        vi: "Khôn",
        image: "地",
        image_vi: "Địa",
    },
];

/// Quái theo ba vạch từ dưới lên.
pub fn quai_theo_vach(bits: [u8; 3]) -> &'static Quai {
    QUAI.iter()
        .find(|q| q.bits == bits)
        .expect("ba vạch 0/1 luôn là một trong tám quái")
}

/// Quái theo số Tiên Thiên 1..=8.
pub fn quai_theo_so(so: i128) -> Option<&'static Quai> {
    usize::try_from(so)
        .ok()
        .and_then(|s| s.checked_sub(1))
        .and_then(|i| QUAI.get(i))
}

/// Vạch của quẻ, từ dưới lên.
pub type Vach = [u8; 6];

/// `palace_sequence`: tám quẻ của một cung (八純, 一世 ... 歸魂).
pub fn palace_sequence(cung: usize) -> [Vach; 8] {
    let b = QUAI[cung].bits;
    let pure: Vach = [b[0], b[1], b[2], b[0], b[1], b[2]];
    let mut out = [pure; 8];
    let mut cur = pure;
    for (i, slot) in out.iter_mut().enumerate().skip(1).take(5) {
        cur[i - 1] = 1 - cur[i - 1];
        *slot = cur;
    }
    cur[3] = 1 - cur[3];
    out[6] = cur;
    cur[..3].copy_from_slice(&pure[..3]);
    out[7] = cur;
    out
}

/// (cung, tầng) của quẻ có vạch `b`.
fn vi_tri(b: Vach) -> (usize, usize) {
    for cung in 0..8 {
        if let Some(st) = palace_sequence(cung).iter().position(|&x| x == b) {
            return (cung, st);
        }
    }
    unreachable!("64 quẻ phủ kín mọi tổ hợp 6 vạch")
}

/// `shi_ying_dynamic_k3.shi_ying`: (hào thế, hào ứng) theo tầng của cung.
pub fn shi_ying(stage: usize) -> (u8, u8) {
    let w = [6u8, 1, 2, 3, 4, 5, 4, 3][stage];
    let ung = match w {
        1 => 4,
        2 => 5,
        3 => 6,
        4 => 1,
        5 => 2,
        _ => 3,
    };
    (w, ung)
}

/// Một hào của quẻ đã nạp giáp.
#[derive(Debug, Clone, Copy)]
pub struct Hao {
    /// Số hào 1..=6.
    pub line: u8,
    /// Vạch dương.
    pub yang: bool,
    /// Can (chỉ số).
    pub stem: usize,
    /// Chi (chỉ số).
    pub branch: usize,
    /// Hành của chi.
    pub hanh: Hanh,
    /// Lục thân theo hành của cung quẻ.
    pub kin: LucThan,
    /// Hào thế.
    pub shi: bool,
    /// Hào ứng.
    pub ying: bool,
}

impl Hao {
    /// Nhãn Việt.
    pub fn label_vi(&self) -> String {
        label_vi(self.kin, self.branch, self.hanh)
    }
}

/// Quẻ đầy đủ.
#[derive(Debug, Clone)]
pub struct Que {
    /// Vạch từ dưới lên.
    pub bits: Vach,
    /// Tên Hán.
    pub name: &'static str,
    /// Tên Việt.
    pub name_vi: &'static str,
    /// Quái dưới.
    pub lower: &'static Quai,
    /// Quái trên.
    pub upper: &'static Quai,
    /// Chỉ số cung (0..8).
    pub palace: usize,
    /// Tầng trong cung (0..8).
    pub stage: usize,
    /// Hào thế.
    pub world_line: u8,
    /// Hào ứng.
    pub responding_line: u8,
    /// Lục xung.
    pub liu_chong: bool,
    /// Lục hợp.
    pub liu_he: bool,
    /// Sáu hào, từ dưới lên.
    pub lines: Vec<Hao>,
}

impl Que {
    /// Quái của cung.
    pub fn cung(&self) -> &'static Quai {
        &QUAI[self.palace]
    }

    /// Dạng JSON như `khk_dich.hexagram` (chưa có các trường CLI thêm vào từng hào).
    pub fn json(&self) -> Map<String, Value> {
        let lines: Vec<Value> = self
            .lines
            .iter()
            .map(|l| {
                json!({
                    "line": l.line, "yang": l.yang, "stem": stem_han(l.stem), "branch": branch_han(l.branch),
                    "element": l.hanh.ma(), "kin": l.kin.han(), "kin_vi": l.kin.vi(),
                    "label_vi": l.label_vi(), "shi": l.shi, "ying": l.ying,
                })
            })
            .collect();
        let Value::Object(m) = json!({
            "bits": self.bits, "name": self.name, "name_vi": self.name_vi,
            "lower": self.lower.han, "upper": self.upper.han,
            "palace": self.cung().han, "palace_vi": self.cung().vi,
            "palace_element": self.cung().hanh.ma(), "stage": self.stage,
            "stage_han": STAGE_HAN[self.stage], "stage_vi": STAGE_VI[self.stage],
            "world_line": self.world_line, "responding_line": self.responding_line,
            "liu_chong": self.liu_chong, "liu_he": self.liu_he, "lines": lines,
            "profiles": {"najia": PROFILE_NAJIA, "najia_witness": "LATER_EDITORIAL_ADDITION",
                         "shi_ying": PROFILE_MAIN},
        }) else {
            unreachable!("json! object literal")
        };
        m
    }
}

/// Can và chi nạp giáp của sáu hào (`najia_six_spirits_k3.construct`).
fn najia(lower: usize, upper: usize) -> [(usize, usize); 6] {
    // (can trong, can ngoài, chi trong, chi ngoài) theo thứ tự cung 乾兌離震巽坎艮坤.
    const NAJIA: [(usize, usize, [usize; 3], [usize; 3]); 8] = [
        (0, 8, [0, 2, 4], [6, 8, 10]),
        (3, 3, [5, 3, 1], [11, 9, 7]),
        (5, 5, [3, 1, 11], [9, 7, 5]),
        (6, 6, [0, 2, 4], [6, 8, 10]),
        (7, 7, [1, 11, 9], [7, 5, 3]),
        (4, 4, [2, 4, 6], [8, 10, 0]),
        (2, 2, [4, 6, 8], [10, 0, 2]),
        (1, 9, [7, 5, 3], [1, 11, 9]),
    ];
    let lo = NAJIA[lower];
    let up = NAJIA[upper];
    [
        (lo.0, lo.2[0]),
        (lo.0, lo.2[1]),
        (lo.0, lo.2[2]),
        (up.1, up.3[0]),
        (up.1, up.3[1]),
        (up.1, up.3[2]),
    ]
}

fn chi_so_quai(q: &Quai) -> usize {
    usize::from(q.xiantian) - 1
}

/// `khk_dich.hexagram`: quẻ đầy đủ (tên, cung, thế ứng, nạp giáp, lục thân theo hành cung quẻ).
pub fn hexagram(bits: Vach) -> Que {
    let (palace, stage) = vi_tri(bits);
    let lower = quai_theo_vach([bits[0], bits[1], bits[2]]);
    let upper = quai_theo_vach([bits[3], bits[4], bits[5]]);
    let nj = najia(chi_so_quai(lower), chi_so_quai(upper));
    let (world, ung) = shi_ying(stage);
    let cung_hanh = QUAI[palace].hanh;
    let lines: Vec<Hao> = nj
        .iter()
        .zip(bits)
        .enumerate()
        .map(|(i, (&(stem, branch), b))| {
            let line = u8::try_from(i + 1).expect("hào 1..=6");
            let hanh = branch_hanh(branch);
            Hao {
                line,
                yang: b == 1,
                stem,
                branch,
                hanh,
                kin: kin(cung_hanh, hanh),
                shi: line == world,
                ying: line == ung,
            }
        })
        .collect();
    let br: Vec<usize> = lines.iter().map(|l| l.branch).collect();
    let (name, name_vi) = ten_que::TEN_QUE[palace * 8 + stage];
    Que {
        bits,
        name,
        name_vi,
        lower,
        upper,
        palace,
        stage,
        world_line: world,
        responding_line: ung,
        liu_chong: (0..3).all(|i| clash(br[i]) == br[i + 3]),
        liu_he: (0..3).all(|i| combine(br[i]) == br[i + 3]),
        lines,
    }
}

/// Hỗ quái: hào 2-3-4 làm quẻ dưới, 3-4-5 làm quẻ trên.
pub fn mutual(b: Vach) -> Vach {
    [b[1], b[2], b[3], b[2], b[3], b[4]]
}

/// Quẻ thuần của cung (八純), dùng tìm phục thần.
pub fn que_thuan(cung: usize) -> Que {
    hexagram(palace_sequence(cung)[0])
}

/// Lục thần của sáu hào theo can ngày (chỉ số 0..10), từ hào sơ lên (`six_spirits`).
pub fn six_spirits(day_stem: usize) -> [usize; 6] {
    let start = [0, 0, 1, 1, 2, 3, 4, 4, 5, 5][day_stem];
    std::array::from_fn(|k| (start + k) % 6)
}

/// Tên Hán của lục thần thứ `i` (0..6).
pub fn spirit_han(i: usize) -> &'static str {
    SPIRIT_HAN[i]
}

/// Tên Việt của lục thần thứ `i` (0..6).
pub fn spirit_vi(i: usize) -> &'static str {
    SPIRIT_VI[i]
}

/// `temporal_strength_e3.evaluate`: tín hiệu của hào với nguyệt kiến và nhật thần.
pub fn temporal(line_branch: usize, month_branch: usize, day_branch: usize) -> Vec<&'static str> {
    let mut out = Vec::new();
    if line_branch == month_branch {
        out.push("臨月建");
    }
    if clash(month_branch) == line_branch {
        out.push("月破");
    }
    if line_branch == day_branch {
        out.push("臨日辰");
    }
    if clash(day_branch) == line_branch {
        out.push("日沖");
    }
    out
}

/// Nhãn Việt của tín hiệu thời gian.
pub fn signal_vi(s: &str) -> &'static str {
    match s {
        "臨月建" => "lâm nguyệt kiến",
        "月破" => "nguyệt phá",
        "臨日辰" => "lâm nhật thần",
        _ => "nhật xung",
    }
}

/// `useful_god_e3.route`: dụng thần theo loại việc; `None` khi cần chọn tay.
pub fn useful_route(category: &str) -> Option<LucThan> {
    let k = category.to_uppercase();
    match k.as_str() {
        "PARENT" | "ELDER" | "DOCUMENT" | "HOUSE" | "VEHICLE" => Some(LucThan::PhuMau),
        "CAREER" | "OFFICIAL" | "HUSBAND" | "THIEF" => Some(LucThan::QuanQuy),
        "SIBLING" | "PEER" => Some(LucThan::HuynhDe),
        "WEALTH" | "WIFE" | "SERVANT" | "PROPERTY_VALUE" => Some(LucThan::TheTai),
        "CHILD" | "MEDICINE" | "STUDENT" | "ANIMAL" => Some(LucThan::TuTon),
        _ => None,
    }
}

/// `mod1(n, m) = ((n - 1) % m) + 1` với `%` kiểu Python.
pub fn mod1(n: i128, m: i128) -> i128 {
    (n - 1).rem_euclid(m) + 1
}

/// Kết quả `meihua_profiles_v2.compute` với profile có năm.
#[derive(Debug, Clone, Copy)]
pub struct SoQue {
    /// Số quái trên.
    pub upper: i128,
    /// Số quái dưới.
    pub lower: i128,
    /// Hào động.
    pub moving_line: i128,
}

/// Số quẻ theo năm tháng ngày giờ (`MEIHUA_TIME_NUMBER_DIGITAL_WITNESS_V1`).
pub fn meihua_compute(year: i128, month: i128, day: i128, hour: i128) -> SoQue {
    let base = year + month + day;
    SoQue {
        upper: mod1(base, 8),
        lower: mod1(base + hour, 8),
        moving_line: mod1(base + hour, 6),
    }
}

/// `meihua_body_use_e3.relation`: (quan hệ Hán, khuynh hướng) của dụng đối với thể.
pub fn body_use(body: &Quai, use_: &Quai) -> (&'static str, &'static str) {
    let (b, u) = (body.hanh, use_.hanh);
    if b == u {
        ("比和", "SUPPORTED")
    } else if u.sinh() == b {
        ("用生體", "FAVORABLE")
    } else if b.sinh() == u {
        ("體生用", "COSTLY")
    } else if b.khac() == u {
        ("體克用", "CONTROLLING")
    } else {
        ("用克體", "UNFAVORABLE")
    }
}

/// Phục thần: hào thuần cung mang lục thân `kin` đầu tiên (`fushen_k3.locate` khi chưa lộ).
pub fn fushen_locate(kin: LucThan, thuan: &Que) -> Option<&Hao> {
    thuan.lines.iter().find(|l| l.kin == kin)
}

#[cfg(test)]
mod tests {
    use super::{BRANCHES, combine, hexagram, palace_sequence, shi_ying, six_spirits, vi_tri};

    #[test]
    fn sau_muoi_bon_que_khac_nhau() {
        let mut ten = std::collections::BTreeSet::new();
        for cung in 0..8 {
            for (st, b) in palace_sequence(cung).iter().enumerate() {
                assert_eq!(vi_tri(*b), (cung, st));
                ten.insert(hexagram(*b).name);
            }
        }
        assert_eq!(ten.len(), 64);
    }

    #[test]
    fn que_can_vi_tri() {
        let q = hexagram([1; 6]);
        assert_eq!(q.name, "乾爲天");
        assert_eq!((q.world_line, q.responding_line), (6, 3));
        assert!(q.liu_chong);
        assert_eq!(shi_ying(6), (4, 1));
        assert_eq!(six_spirits(0), [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn luc_hop_doi_xung() {
        for i in 0..12 {
            assert_eq!(combine(combine(i)), i);
        }
        assert_eq!(BRANCHES.chars().count(), 12);
    }
}
