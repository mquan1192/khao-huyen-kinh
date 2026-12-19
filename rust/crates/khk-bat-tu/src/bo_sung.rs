//! Phần bổ sung cho lá Bát Tự: nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại,
//! thần sát. Bản Rust của `skills/khk-bat-tu/scripts/bo_sung.py` (theo 三命通會 quyển 1 đến 3);
//! chỉ nêu "an ở đâu", không phán cát hung.

use serde_json::{Map, Value, json};

use crate::bang;
use crate::can_chi::{CAN, CAN_VI, CHI, CHI_VI, CanChi, can_duong, chi_cach};

/// Profile của phần bổ sung.
pub const PROFILE_ID: &str = "KHK_BAT_TU_BO_SUNG_V1";
const SOURCE_ID: &str = "sanming_tonghui";

/// Bốn trụ theo thứ tự năm, tháng, ngày, giờ.
pub const ORDER: [&str; 4] = ["year", "month", "day", "hour"];

fn ten_tru(k: &str) -> &'static str {
    match k {
        "year" => "năm",
        "month" => "tháng",
        "day" => "ngày",
        "hour" => "giờ",
        "dayun" => "đại vận",
        _ => "lưu niên",
    }
}

/// Nguồn trích của một mục trong `SOURCES` (bản gốc, không thêm `source_id`).
fn nguon(id: &str) -> Map<String, Value> {
    bang::NGUON
        .iter()
        .find(|(k, _)| *k == id)
        .map_or_else(Map::new, |(_, cap)| {
            cap.iter()
                .map(|(k, v)| ((*k).to_owned(), Value::from(*v)))
                .collect()
        })
}

/// Toàn bộ `SOURCES`.
fn tat_ca_nguon() -> Map<String, Value> {
    bang::NGUON
        .iter()
        .map(|(k, _)| ((*k).to_owned(), Value::Object(nguon(k))))
        .collect()
}

// --------------------------------------------------------------------------- nạp âm

/// Nạp âm của một cặp can chi.
pub fn nap_am(gz: CanChi) -> Value {
    let (han, vi) = bang::NAP_AM[gz.vi_tri() / 2];
    let element = match han.chars().last() {
        Some('金') => "Kim",
        Some('木') => "Mộc",
        Some('水') => "Thủy",
        Some('火') => "Hỏa",
        _ => "Thổ",
    };
    let mut out = json!({"han": han, "vi": vi, "element": element});
    if let Some((_, note)) = bang::NAP_AM_GHI_CHU.iter().find(|(h, _)| *h == han) {
        out["note"] = Value::from(*note);
    }
    out
}

// --------------------------------------------------------------------------- trường sinh

const STAGES: [&str; 12] = [
    "長生", "沐浴", "冠帶", "臨官", "帝旺", "衰", "病", "死", "墓", "絕", "胎", "養",
];
const STAGES_VI: [&str; 12] = [
    "Trường Sinh",
    "Mộc Dục",
    "Quan Đới",
    "Lâm Quan",
    "Đế Vượng",
    "Suy",
    "Bệnh",
    "Tử",
    "Mộ",
    "Tuyệt",
    "Thai",
    "Dưỡng",
];
/// Chi trường sinh của mười can (Mậu theo Bính, Kỷ theo Đinh).
const SINH: [usize; 10] = [11, 6, 2, 9, 2, 9, 5, 0, 8, 3];

/// Giai đoạn trường sinh của can `can` tại chi `chi`.
pub fn truong_sinh(can: usize, chi: usize) -> Value {
    let start = SINH[can];
    let i = if can_duong(can) {
        (chi + 12 - start) % 12
    } else {
        (start + 12 - chi) % 12
    };
    json!({"han": STAGES[i], "vi": STAGES_VI[i], "index": i})
}

// --------------------------------------------------------------------------- tuần không

/// Hai chi tuần không của cặp can chi.
pub fn tuan_khong_chi(gz: CanChi) -> [usize; 2] {
    let idx = gz.vi_tri();
    let head = idx - idx % 10;
    [(head + 10) % 12, (head + 11) % 12]
}

/// Tuần chứa cặp can chi và hai chi không có can trong tuần ấy.
pub fn tuan_khong(gz: CanChi) -> Value {
    let idx = gz.vi_tri();
    let head = CanChi::tu_vi_tri(idx - idx % 10);
    let void = tuan_khong_chi(gz);
    json!({"tuan": head.han(), "tuan_vi": head.vi(),
           "void": void.map(|c| CHI[c]), "void_vi": void.map(|c| CHI_VI[c])})
}

// --------------------------------------------------------------------------- hợp xung hình hại

/// Một trụ trong phép xét quan hệ: (khóa, can chi).
pub type Tru = (&'static str, CanChi);

const CAN_HOP: [(&str, &str, &str); 5] = [
    ("Thổ", "中正之合", "trung chính"),
    ("Kim", "仁義之合", "nhân nghĩa"),
    ("Thủy", "威制之合", "uy chế"),
    ("Mộc", "淫慝之合", "dâm thắc"),
    ("Hỏa", "無情之合", "vô tình"),
];
const LUC_HOP: [[usize; 2]; 6] = [[0, 1], [2, 11], [3, 10], [4, 9], [5, 8], [6, 7]];
const LUC_HAI: [[usize; 2]; 6] = [[0, 7], [1, 6], [2, 5], [3, 4], [8, 11], [9, 10]];
/// Tam hợp: ba chi theo thứ tự trường sinh, vượng, mộ; hành của cục.
const TAM_HOP: [([usize; 3], &str); 4] = [
    ([8, 0, 4], "Thủy"),
    ([11, 3, 7], "Mộc"),
    ([2, 6, 10], "Hỏa"),
    ([5, 9, 1], "Kim"),
];
const HINH_GROUP: [([usize; 3], &str, &str); 2] = [
    ([2, 5, 8], "無恩之刑", "vô ân"),
    ([1, 10, 7], "恃勢之刑", "cậy thế"),
];
const TU_HINH: [usize; 4] = [4, 6, 9, 11];

fn co_cap(bang: &[[usize; 2]], a: usize, b: usize) -> bool {
    bang.iter()
        .any(|p| (p[0] == a && p[1] == b) || (p[0] == b && p[1] == a))
}

fn chuoi_chi(nhom: [usize; 3]) -> String {
    nhom.iter().map(|c| CHI[*c]).collect()
}

fn ten_nhom(nhom: [usize; 3]) -> String {
    nhom.map(|c| CHI_VI[c]).join(" ")
}

fn muc(
    kind: &str,
    han: &str,
    vi: &str,
    between: &Value,
    chars: String,
    text: String,
) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("type".into(), kind.into());
    m.insert("han".into(), han.into());
    m.insert("vi".into(), vi.into());
    m.insert("between".into(), between.clone());
    m.insert("chars".into(), chars.into());
    m.insert("text_vi".into(), text.into());
    m
}

/// Quan hệ giữa hai trụ a, b.
fn cap(a: Tru, b: Tru) -> Vec<Map<String, Value>> {
    let ((ka, ga), (kb, gb)) = (a, b);
    let (sa, ba, sb, bb) = (ga.can, ga.chi, gb.can, gb.chi);
    let between = json!([ka, kb]);
    let mut out = Vec::new();
    if sa.abs_diff(sb) == 5 {
        let (el, name_han, name_vi) = CAN_HOP[sa.min(sb)];
        let mut m = muc(
            "can_hop",
            "天干合",
            "Can hợp",
            &between,
            format!("{}{}", CAN[sa], CAN[sb]),
            format!("{} hợp {}", CAN_VI[sa], CAN_VI[sb]),
        );
        m.insert("transforms_to".into(), el.into());
        m.insert("name_han".into(), name_han.into());
        m.insert("name_vi".into(), name_vi.into());
        out.push(m);
    }
    let chars = format!("{}{}", CHI[ba], CHI[bb]);
    let (va, vb) = (CHI_VI[ba], CHI_VI[bb]);
    let mut them = |kind: &str, han: &str, vi: &str, text: String| {
        out.push(muc(kind, han, vi, &between, chars.clone(), text));
    };
    if ba != bb {
        if co_cap(&LUC_HOP, ba, bb) {
            them("luc_hop", "六合", "Lục hợp", format!("{va} hợp {vb}"));
        }
        if (ba + 12 - bb) % 12 == 6 {
            them("luc_xung", "六沖", "Lục xung", format!("{va} xung {vb}"));
        }
        if co_cap(&LUC_HAI, ba, bb) {
            them("luc_hai", "六害", "Lục hại", format!("{va} hại {vb}"));
        }
        if co_cap(&[[0, 3]], ba, bb) {
            them(
                "tam_hinh",
                "無禮之刑",
                "Hình vô lễ",
                format!("{va} hình {vb}"),
            );
        }
        for (nhom, han, vi) in HINH_GROUP {
            if nhom.contains(&ba) && nhom.contains(&bb) {
                them(
                    "tam_hinh",
                    han,
                    &format!("Hình {vi}"),
                    format!("{va} hình {vb}"),
                );
            }
        }
    } else if TU_HINH.contains(&ba) {
        them("tu_hinh", "自刑", "Tự hình", format!("{va} gặp {vb}"));
    }
    out
}

/// Bộ ba trụ đủ tam hợp hay đủ tam hình.
fn bo_ba(items: &[Tru]) -> Vec<Value> {
    let mut out = Vec::new();
    let n = items.len();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let trio = [items[i], items[j], items[k]];
                let mut chis: Vec<usize> = trio.iter().map(|t| t.1.chi).collect();
                chis.sort_unstable();
                chis.dedup();
                if chis.len() < 3 {
                    continue;
                }
                let keys: Vec<&str> = trio.iter().map(|t| t.0).collect();
                let la = |nhom: [usize; 3]| {
                    let mut g = nhom.to_vec();
                    g.sort_unstable();
                    g == chis
                };
                for (nhom, element) in TAM_HOP {
                    if la(nhom) {
                        out.push(json!({"type": "tam_hop", "han": "三合", "vi": "Tam hợp",
                            "between": keys, "chars": chuoi_chi(nhom),
                            "text_vi": format!("{} hợp cục {element}", ten_nhom(nhom)),
                            "transforms_to": element}));
                    }
                }
                for (nhom, han, vi) in HINH_GROUP {
                    if la(nhom) {
                        out.push(json!({"type": "tam_hinh_du", "han": han,
                            "vi": format!("Tam hình {vi} đủ ba chi"), "between": keys,
                            "chars": chuoi_chi(nhom),
                            "text_vi": format!("{} đủ bộ", ten_nhom(nhom))}));
                    }
                }
            }
        }
    }
    out
}

/// Hợp xung hình hại giữa bốn trụ; `adjacent` cho biết hai trụ có liền nhau không.
pub fn relations(tru: &[Tru; 4]) -> Vec<Value> {
    let mut out = Vec::new();
    for i in 0..4 {
        for j in i + 1..4 {
            for mut r in cap(tru[i], tru[j]) {
                r.insert("adjacent".into(), Value::Bool(j - i == 1));
                out.push(Value::Object(r));
            }
        }
    }
    out.extend(bo_ba(tru));
    out
}

/// Quan hệ của một cặp can chi bên ngoài (đại vận, lưu niên) với bốn trụ gốc.
pub fn relations_with(key: &'static str, gz: CanChi, tru: &[Tru; 4]) -> Vec<Value> {
    let ext = (key, gz);
    let mut out: Vec<Value> = Vec::new();
    for t in tru {
        out.extend(cap(ext, *t).into_iter().map(Value::Object));
    }
    for i in 0..4 {
        for j in i + 1..4 {
            out.extend(bo_ba(&[ext, tru[i], tru[j]]));
        }
    }
    out
}

// --------------------------------------------------------------------------- thần sát

/// Một chữ an sao: can hoặc chi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chu {
    Can(usize),
    Chi(usize),
}

impl Chu {
    fn han(self) -> &'static str {
        match self {
            Chu::Can(c) => CAN[c],
            Chu::Chi(c) => CHI[c],
        }
    }
}

/// Sao an trên can hay chi của bốn trụ, hay riêng chi giờ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum On {
    Branch,
    Stem,
    HourBranch,
}

impl On {
    fn as_str(self) -> &'static str {
        match self {
            On::Branch => "branch",
            On::Stem => "stem",
            On::HourBranch => "hour_branch",
        }
    }
}

/// Lộc của mười can.
const LOC: [usize; 10] = [2, 3, 5, 6, 5, 6, 8, 9, 11, 0];
/// Thiên Ất quý nhân của mười can (hai chi, theo thứ tự bảng).
const THIEN_AT: [[usize; 2]; 10] = [
    [1, 7],
    [0, 8],
    [11, 9],
    [11, 9],
    [1, 7],
    [0, 8],
    [1, 7],
    [6, 2],
    [3, 5],
    [3, 5],
];
/// Thiên Đức theo chi tháng.
const THIEN_DUC: [Chu; 12] = [
    Chu::Chi(5),  // 子 -> 巳
    Chu::Can(6),  // 丑 -> 庚
    Chu::Can(3),  // 寅 -> 丁
    Chu::Chi(8),  // 卯 -> 申
    Chu::Can(8),  // 辰 -> 壬
    Chu::Can(7),  // 巳 -> 辛
    Chu::Chi(11), // 午 -> 亥
    Chu::Can(0),  // 未 -> 甲
    Chu::Can(9),  // 申 -> 癸
    Chu::Chi(2),  // 酉 -> 寅
    Chu::Can(2),  // 戌 -> 丙
    Chu::Can(1),  // 亥 -> 乙
];
/// Nguyệt Đức và Nguyệt Đức Hợp theo bộ tam hợp của chi tháng (thứ tự như `TAM_HOP`).
const NGUYET_DUC: [usize; 4] = [8, 0, 2, 6];
const NGUYET_DUC_HOP: [usize; 4] = [3, 5, 7, 1];
/// Triệt Lộ theo can ngày.
const TRIET_LO: [[usize; 2]; 5] = [[8, 9], [6, 7], [4, 5], [2, 3], [10, 11]];
/// Nhận can âm ở chi trước Lộc (滴天髓闡微); Kỷ để trống.
fn am_nhan_truoc_loc(can: usize) -> Option<usize> {
    match can {
        1 => Some(2),
        3 => Some(5),
        7 => Some(8),
        9 => Some(11),
        _ => None,
    }
}

fn cuc(chi: usize) -> ([usize; 3], usize) {
    TAM_HOP
        .iter()
        .enumerate()
        .find(|(_, (nhom, _))| nhom.contains(&chi))
        .map(|(i, (nhom, _))| (*nhom, i))
        .expect("mỗi chi thuộc một bộ tam hợp")
}

fn ten_sao(id: &str) -> (&'static str, &'static str) {
    match id {
        "thien_at" => ("天乙貴人", "Thiên Ất Quý Nhân"),
        "loc" => ("祿", "Lộc"),
        "duong_nhan" => ("羊刃", "Dương Nhận"),
        "kim_du" => ("金輿", "Kim Dư"),
        "dich_ma" => ("驛馬", "Dịch Mã"),
        "tuong_tinh" => ("將星", "Tướng Tinh"),
        "hoa_cai" => ("華蓋", "Hoa Cái"),
        "ham_tri" => ("咸池", "Hàm Trì (Đào Hoa)"),
        "kiep_sat" => ("劫煞", "Kiếp Sát"),
        "vong_than" => ("亡神", "Vong Thần"),
        "co_than" => ("孤辰", "Cô Thần"),
        "qua_tu" => ("寡宿", "Quả Tú"),
        "thien_duc" => ("天德", "Thiên Đức"),
        "nguyet_duc" => ("月德", "Nguyệt Đức"),
        "nguyet_duc_hop" => ("月德合", "Nguyệt Đức Hợp"),
        "khong_vong" => ("空亡", "Không Vong"),
        _ => ("截路空亡", "Triệt Lộ Không Vong"),
    }
}

fn basis_vi(basis: &str) -> &'static str {
    match basis {
        "day_stem" => "theo can ngày",
        "year_stem" => "theo can năm",
        "day_branch" => "theo chi ngày",
        "year_branch" => "theo chi năm",
        "month_branch" => "theo chi tháng",
        "day_pillar" => "theo tuần của trụ ngày",
        _ => "theo tuần của trụ năm",
    }
}

fn doi_chieu(id: &str) -> Option<&'static str> {
    match id {
        "thien_at" => Some("bt_thien_at"),
        "loc" => Some("bt_loc"),
        "duong_nhan" => Some("bt_duong_nhan"),
        "truong_sinh" => Some("bt_truong_sinh_tho"),
        "thien_duc" => Some("bt_thien_duc"),
        "nguyet_duc" => Some("bt_nguyet_duc"),
        "nguyet_duc_hop" => Some("bt_nguyet_duc_hop"),
        "dich_ma" | "ham_tri" | "kiep_sat" => Some("bt_sao_tam_hop"),
        _ => None,
    }
}

/// Một dòng thần sát: sao, căn cứ, an trên gì, vị trí an.
#[derive(Debug, Clone)]
struct Sao {
    id: &'static str,
    basis: &'static str,
    on: On,
    targets: Vec<Chu>,
}

impl Sao {
    fn json(&self) -> Map<String, Value> {
        let (han, vi) = ten_sao(self.id);
        let src_key = if self.id == "khong_vong" {
            "tuan_khong"
        } else {
            self.id
        };
        let mut source = Map::new();
        source.insert("source_id".into(), SOURCE_ID.into());
        source.extend(nguon(src_key));
        let targets: Vec<&str> = self.targets.iter().map(|t| t.han()).collect();
        let targets_vi: Vec<&str> = self
            .targets
            .iter()
            .map(|t| match *t {
                Chu::Can(c) => CAN_VI[c],
                Chu::Chi(c) => CHI_VI[c],
            })
            .collect();
        let mut m = Map::new();
        m.insert("id".into(), self.id.into());
        m.insert("han".into(), han.into());
        m.insert("vi".into(), vi.into());
        m.insert("basis".into(), self.basis.into());
        m.insert("basis_vi".into(), basis_vi(self.basis).into());
        m.insert("on".into(), self.on.as_str().into());
        m.insert("targets".into(), json!(targets));
        m.insert("targets_vi".into(), json!(targets_vi));
        m.insert("source".into(), Value::Object(source));
        if let Some(d) = doi_chieu(self.id) {
            m.insert("doi_chieu".into(), d.into());
        }
        m
    }

    fn trung(&self, chu: Chu) -> bool {
        self.targets.contains(&chu)
    }
}

/// Mọi sao theo thứ tự của bản Python; chưa xét trụ nào trúng.
fn cac_sao(tru: &[Tru; 4]) -> Vec<Sao> {
    let [(_, nam), (_, thang), (_, ngay), _] = *tru;
    let mut rows = Vec::new();
    let mut add = |id, basis, on, targets: Vec<Chu>| {
        rows.push(Sao {
            id,
            basis,
            on,
            targets,
        });
    };
    for (basis, s) in [("day_stem", ngay.can), ("year_stem", nam.can)] {
        add(
            "thien_at",
            basis,
            On::Branch,
            THIEN_AT[s].iter().map(|c| Chu::Chi(*c)).collect(),
        );
        add("loc", basis, On::Branch, vec![Chu::Chi(LOC[s])]);
        add(
            "kim_du",
            basis,
            On::Branch,
            vec![Chu::Chi(chi_cach(LOC[s], 2))],
        );
        if can_duong(s) {
            add(
                "duong_nhan",
                basis,
                On::Branch,
                vec![Chu::Chi(chi_cach(LOC[s], 1))],
            );
        }
    }
    for (basis, b) in [("year_branch", nam.chi), ("day_branch", ngay.chi)] {
        let ([sinh, vuong, mo], _) = cuc(b);
        for (id, t) in [
            ("tuong_tinh", vuong),
            ("hoa_cai", mo),
            ("dich_ma", chi_cach(sinh, 6)),
            ("ham_tri", chi_cach(sinh, 1)),
            ("kiep_sat", chi_cach(mo, 1)),
            ("vong_than", chi_cach(vuong, -1)),
        ] {
            add(id, basis, On::Branch, vec![Chu::Chi(t)]);
        }
    }
    // Phương: 亥子丑, 寅卯辰, 巳午未, 申酉戌; `dau_phuong` là chi đầu phương của chi năm.
    let dau_phuong = chi_cach((nam.chi + 1) / 3 * 3, -1);
    add(
        "co_than",
        "year_branch",
        On::Branch,
        vec![Chu::Chi(chi_cach(dau_phuong, 3))],
    );
    add(
        "qua_tu",
        "year_branch",
        On::Branch,
        vec![Chu::Chi(chi_cach(dau_phuong, -1))],
    );
    let td = THIEN_DUC[thang.chi];
    let on_td = if matches!(td, Chu::Can(_)) {
        On::Stem
    } else {
        On::Branch
    };
    add("thien_duc", "month_branch", on_td, vec![td]);
    let (_, cuc_thang) = cuc(thang.chi);
    add(
        "nguyet_duc",
        "month_branch",
        On::Stem,
        vec![Chu::Can(NGUYET_DUC[cuc_thang])],
    );
    add(
        "nguyet_duc_hop",
        "month_branch",
        On::Stem,
        vec![Chu::Can(NGUYET_DUC_HOP[cuc_thang])],
    );
    add(
        "khong_vong",
        "day_pillar",
        On::Branch,
        tuan_khong_chi(ngay).map(Chu::Chi).to_vec(),
    );
    add(
        "khong_vong",
        "year_pillar",
        On::Branch,
        tuan_khong_chi(nam).map(Chu::Chi).to_vec(),
    );
    add(
        "triet_lo",
        "day_stem",
        On::HourBranch,
        TRIET_LO[ngay.can % 5].map(Chu::Chi).to_vec(),
    );
    rows
}

/// Thần sát kèm danh sách trụ trúng (`at`). Sao an theo chi của một trụ thì không tính chính trụ ấy.
pub fn than_sat(tru: &[Tru; 4]) -> Vec<Value> {
    cac_sao(tru)
        .iter()
        .map(|row| {
            let hits: Vec<&str> = match row.on {
                On::Stem => tru
                    .iter()
                    .filter(|(_, g)| row.trung(Chu::Can(g.can)))
                    .map(|(k, _)| *k)
                    .collect(),
                On::HourBranch => {
                    if row.trung(Chu::Chi(tru[3].1.chi)) {
                        vec!["hour"]
                    } else {
                        vec![]
                    }
                }
                On::Branch => {
                    let skip = match row.basis {
                        "day_branch" | "day_pillar" => Some("day"),
                        "year_branch" | "year_pillar" => Some("year"),
                        _ => None,
                    };
                    tru.iter()
                        .filter(|(k, g)| Some(*k) != skip && row.trung(Chu::Chi(g.chi)))
                        .map(|(k, _)| *k)
                        .collect()
                }
            };
            let at_vi: Vec<String> = hits.iter().map(|k| format!("trụ {}", ten_tru(k))).collect();
            let mut m = row.json();
            m.insert("at".into(), json!(hits));
            m.insert("at_vi".into(), json!(at_vi));
            Value::Object(m)
        })
        .collect()
}

/// Một cặp can chi bên ngoài (đại vận, lưu niên) rơi vào vị trí thần sát nào của lá số gốc.
pub fn than_sat_hits_for(gz: CanChi, tru: &[Tru; 4]) -> Vec<Value> {
    cac_sao(tru)
        .iter()
        .filter(|row| match row.on {
            On::HourBranch => false,
            On::Stem => row.trung(Chu::Can(gz.can)),
            On::Branch => row.trung(Chu::Chi(gz.chi)),
        })
        .map(|row| {
            let (han, vi) = ten_sao(row.id);
            json!({"id": row.id, "han": han, "vi": vi, "basis": row.basis,
                   "basis_vi": basis_vi(row.basis)})
        })
        .collect()
}

/// Nhận của can âm (dị bản), chỉ để tham khảo: không tính điểm, không nằm trong `than_sat`.
pub fn than_sat_tham_khao(tru: &[Tru; 4]) -> Vec<Value> {
    let mut out = Vec::new();
    for (basis, s) in [("day_stem", tru[2].1.can), ("year_stem", tru[0].1.can)] {
        if can_duong(s) {
            continue;
        }
        for (pos, target, src) in [
            ("sau_loc", Some(chi_cach(LOC[s], 1)), bang::AM_NHAN_SAU_LOC),
            ("truoc_loc", am_nhan_truoc_loc(s), bang::AM_NHAN_TRUOC_LOC),
        ] {
            let mut source = Map::new();
            let mut position_vi = "";
            for (k, v) in src {
                if *k == "position_vi" {
                    position_vi = v;
                } else {
                    source.insert((*k).to_owned(), (*v).into());
                }
            }
            let note = if target.is_some() {
                bang::AM_NHAN_NOTE.to_owned()
            } else {
                format!(
                    "Sách không nói can {} ({}) ở vị trí này, để trống. {}",
                    CAN_VI[s],
                    CAN[s],
                    bang::AM_NHAN_NOTE
                )
            };
            out.push(json!({
                "id": "duong_nhan_am", "han": "羊刃 (can âm)",
                "vi": "Nhận can âm (dị bản, chỉ tham khảo)", "variant": true, "scored": false,
                "basis": basis, "basis_vi": basis_vi(basis), "on": "branch", "position": pos,
                "position_vi": position_vi,
                "targets": target.map(|t| CHI[t]).into_iter().collect::<Vec<_>>(),
                "targets_vi": target.map(|t| CHI_VI[t]).into_iter().collect::<Vec<_>>(),
                "note": note, "source": source}));
        }
    }
    out
}

// --------------------------------------------------------------------------- gộp

/// Kết quả `enrich` của bản Python (các phần CLI dùng).
#[derive(Debug, Clone)]
pub struct BoSung {
    /// Phần thêm cho từng trụ, theo thứ tự `ORDER`.
    pub pillars: [Map<String, Value>; 4],
    /// Tuần không theo trụ ngày và trụ năm.
    pub tuan_khong: Value,
    /// Hợp xung hình hại.
    pub relations: Vec<Value>,
    /// Thần sát.
    pub than_sat: Vec<Value>,
    /// Nhận can âm (tham khảo).
    pub than_sat_tham_khao: Vec<Value>,
}

/// Toàn bộ phần bổ sung cho bốn trụ.
pub fn enrich(tru: &[Tru; 4]) -> BoSung {
    let can_ngay = tru[2].1.can;
    let void_ngay = tuan_khong_chi(tru[2].1);
    let void_nam = tuan_khong_chi(tru[0].1);
    let pillars = tru.map(|(k, g)| {
        let mut m = Map::new();
        m.insert("nap_am".into(), nap_am(g));
        m.insert("truong_sinh".into(), truong_sinh(can_ngay, g.chi));
        m.insert("tu_toa".into(), truong_sinh(g.can, g.chi));
        m.insert(
            "void_by_day".into(),
            Value::Bool(k != "day" && void_ngay.contains(&g.chi)),
        );
        m.insert(
            "void_by_year".into(),
            Value::Bool(k != "year" && void_nam.contains(&g.chi)),
        );
        m
    });
    BoSung {
        pillars,
        tuan_khong: json!({"day": tuan_khong(tru[2].1), "year": tuan_khong(tru[0].1)}),
        relations: relations(tru),
        than_sat: than_sat(tru),
        than_sat_tham_khao: than_sat_tham_khao(tru),
    }
}

/// `ruleset.bo_sung` của CLI: profile, nguồn, dị bản, sao chưa an.
pub fn ruleset() -> Value {
    json!({
        "profile": PROFILE_ID,
        "source": {"source_id": SOURCE_ID, "edition": "zh.wikisource, chữ giản thể",
                   "sections": tat_ca_nguon()},
        "variants": bang::DI_BAN,
        "not_placed": bang::CHUA_AN,
    })
}

#[cfg(test)]
mod tests {
    use super::{CanChi, nap_am, truong_sinh, tuan_khong};

    fn gz(han: &str) -> CanChi {
        (0..60)
            .map(CanChi::tu_vi_tri)
            .find(|g| g.han() == han)
            .expect("can chi hợp lệ")
    }

    #[test]
    fn nap_am_mau() {
        assert_eq!(nap_am(gz("甲子"))["han"], "海中金");
        assert_eq!(nap_am(gz("癸亥"))["han"], "大海水");
        assert_eq!(nap_am(gz("庚午"))["element"], "Thổ");
        assert_eq!(nap_am(gz("戊申"))["note"], "chữ Hán đọc Đại Dịch Thổ");
    }

    #[test]
    fn truong_sinh_mau() {
        // 甲 sinh ở 亥, lâm quan ở 寅 (Lộc); 乙 sinh ở 午, đi nghịch.
        assert_eq!(truong_sinh(0, 11)["index"], 0);
        assert_eq!(truong_sinh(0, 2)["han"], "臨官");
        assert_eq!(truong_sinh(1, 5)["index"], 1);
    }

    #[test]
    fn tuan_khong_mau() {
        let t = tuan_khong(gz("庚辰"));
        assert_eq!(t["tuan"], "甲戌");
        assert_eq!(t["void"], serde_json::json!(["申", "酉"]));
    }
}
