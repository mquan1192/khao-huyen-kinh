//! Xem ngày theo việc (`POST /api/xem-ngay`), như `xem_ngay.py`: ghép Trạch Nhật với tuổi người
//! làm việc theo vai, gắn thang điểm hiển thị và lớp tục lệ Việt (Kim Lâu, Hoang Ốc, Tam Tai, Tam
//! Nương, Nguyệt Kỵ) tách riêng. Chọn ngày, thần sát, giờ lấy hoàn toàn từ Trạch Nhật.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use khk_lich::am_lich;
use serde_json::{Map, Value, json};

use super::han_viet as v;
use super::py::{dung, fromisoformat, iso, py_str};
use super::{Chay, chuoi, khong_phai_object};
use crate::api::{ApiError, Loi};
use crate::cau_hinh::strip_py;

const SCHEMA: &str = "KHK_XEM_NGAY_V1";
/// Mười hai chi.
pub(crate) const CHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
/// Tên Việt của mười hai chi.
pub(crate) const CHI_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
const CHI_CHUOI: &str = "子丑寅卯辰巳午未申酉戌亥";
const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
/// Số người tối đa.
pub(crate) const MAX_PEOPLE: usize = 6;
const MAX_DAYS: i64 = 400;

/// 12 thần hoàng đạo, hắc đạo của giờ.
const HOANG_DAO_SEQ: [&str; 12] = [
    "青龍", "明堂", "天刑", "朱雀", "金匱", "寶光", "白虎", "玉堂", "天牢", "元武", "司命", "勾陳",
];
const WINDOWS: [&str; 12] = [
    "23:00-00:59",
    "01:00-02:59",
    "03:00-04:59",
    "05:00-06:59",
    "07:00-08:59",
    "09:00-10:59",
    "11:00-12:59",
    "13:00-14:59",
    "15:00-16:59",
    "17:00-18:59",
    "19:00-20:59",
    "21:00-22:59",
];
const HOANG_OC: [&str; 6] = [
    "Nhất Cát",
    "Nhì Nghi",
    "Tam Địa Sát",
    "Tứ Tấn Tài",
    "Ngũ Thọ Tử",
    "Lục Hoang Ốc",
];
const DAI_LOI: [(&str, &str); 6] = [
    ("大利", "Đại lợi"),
    ("妨媒氏首子", "Kỵ người mai mối, con đầu"),
    ("妨翁姑", "Kỵ cha mẹ chồng"),
    ("妨女父母", "Kỵ cha mẹ cô dâu"),
    ("妨夫", "Kỵ chồng"),
    ("妨本身", "Kỵ cô dâu"),
];
const KIM_LAU_EXEMPT: [&str; 8] = [
    "辛丑", "辛未", "己丑", "己未", "庚寅", "壬寅", "庚申", "壬申",
];

/// Thần hoàng đạo (tốt).
pub(crate) fn hoang_dao_tot(than: &str) -> bool {
    matches!(than, "青龍" | "明堂" | "金匱" | "寶光" | "玉堂" | "司命")
}

/// Vị trí của chi trong `CHI` (0 nếu không có).
pub(crate) fn chi_idx(b: &str) -> usize {
    CHI.iter().position(|x| *x == b).unwrap_or(0)
}

fn thang_dai_loi_source() -> Value {
    json!({
        "work": "欽定協紀辨方書", "section": "卷三十六 辨譌 · 男女合婚大利月",
        "rule": "其法以女命為主子寅辰午申戌六陽年自本命前一月向前順數丑夘己未酉亥六隂年自本命後一月向後逆數\
                 第一月為大利第二月妨媒氏首子第三月妨翁姑第四月妨女父母第五月妨夫第六月妨本身至第七月又復一轉",
        "note": "右女命已上親屬若得行嫁大利月是遇吉期無諸禁忌 … 餘月各有所忌如無所忌之人則吉",
        "critique": "惑世誣民則未有如合婚大利月之尤甚者 … 今已奏准刪除",
    })
}

fn scale() -> Value {
    json!([
        {"key": "rat-hop", "vi": "Rất hợp", "min": 9, "max": 10,
         "rule_vi": "Ngày đủ điều kiện theo sách và hợp tuổi người chính (tam hợp, lục hợp…). 10 điểm khi có từ 3 thần tốt cho việc này."},
        {"key": "hop", "vi": "Hợp", "min": 7, "max": 8,
         "rule_vi": "Ngày đủ điều kiện theo sách và có giờ dùng được. 8 điểm khi có từ 3 thần tốt cho việc này."},
        {"key": "kha", "vi": "Khá", "min": 5, "max": 6,
         "rule_vi": "Ngày có thần tốt cho việc này nhưng chưa đủ điều kiện, nên cần xem lại. 6 điểm khi ngày hợp tuổi người chính."},
        {"key": "can-nhac", "vi": "Cân nhắc", "min": 3, "max": 4,
         "rule_vi": "Ngày vừa có thần tốt vừa có thần xấu cho việc này (4 điểm), hoặc không có thần nào nói về việc này (3 điểm)."},
        {"key": "tranh", "vi": "Tránh", "min": 0, "max": 2,
         "rule_vi": "Ngày kỵ việc này (1 điểm), ngày xung tuổi người chính (2 điểm), hoặc cả hai (0 điểm)."},
    ])
}

/// Mức của điểm: (khóa, tên Việt).
fn level(points: i64) -> (&'static str, &'static str) {
    match points {
        9..=10 => ("rat-hop", "Rất hợp"),
        7..=8 => ("hop", "Hợp"),
        5..=6 => ("kha", "Khá"),
        3..=4 => ("can-nhac", "Cân nhắc"),
        _ => ("tranh", "Tránh"),
    }
}

const LEVEL_KEYS: [&str; 5] = ["rat-hop", "hop", "kha", "can-nhac", "tranh"];

/// Tục lệ của các việc khi người nhập không khai vai.
fn tuc_for_action(action: &str) -> &'static [&'static str] {
    match action {
        "嫁娶" | "納采問名" => &["kim_lau", "tam_tai"],
        "興造動土" | "修造動土" => &["kim_lau", "hoang_oc", "tam_tai"],
        "移徙" | "開市" => &["tam_tai"],
        _ => &[],
    }
}

/// Hạng của một vai: (`main`, `first`) trong bảng `ROLES` của Python.
#[derive(Debug, Clone, Copy)]
enum Hang {
    /// Người chính, điền trước (`main` và `first`).
    Dau,
    /// Người chính, không điền trước.
    Chinh,
    /// Người phụ.
    Phu,
}

fn role(key: &str, vi: &str, hang: Hang, tuc: &[&str], hint: &str) -> Value {
    let (main, first) = match hang {
        Hang::Dau => (true, true),
        Hang::Chinh => (true, false),
        Hang::Phu => (false, false),
    };
    json!({"key": key, "vi": vi, "main": main, "tuc": tuc, "hint_vi": hint, "first": first})
}

fn khac() -> Value {
    role(
        "khac",
        "Người thân",
        Hang::Phu,
        &[],
        "Chỉ báo ngày xung tuổi để tránh mặt.",
    )
}

fn wedding() -> Vec<Value> {
    vec![
        role(
            "co_dau",
            "Cô dâu",
            Hang::Dau,
            &["kim_lau", "tam_tai", "dai_loi"],
            "Kim Lâu và tháng đại lợi khi cưới tính theo tuổi cô dâu.",
        ),
        role("chu_re", "Chú rể", Hang::Dau, &["tam_tai"], ""),
        role(
            "cha_me",
            "Bố mẹ hai bên",
            Hang::Phu,
            &[],
            "Chỉ báo ngày xung tuổi để tránh mặt.",
        ),
        khac(),
    ]
}

fn build_roles() -> Vec<Value> {
    vec![
        role(
            "chu_nha",
            "Chủ nhà",
            Hang::Dau,
            &["kim_lau", "hoang_oc", "tam_tai"],
            "Người đứng ra làm nhà.",
        ),
        role(
            "muon_tuoi",
            "Người mượn tuổi",
            Hang::Chinh,
            &["kim_lau", "hoang_oc", "tam_tai"],
            "Người đứng lễ thay khi chủ nhà phạm tuổi; khi có người này, ngày chọn theo tuổi họ.",
        ),
        role(
            "vo_chong",
            "Vợ hoặc chồng",
            Hang::Phu,
            &[],
            "Chỉ báo ngày xung tuổi để tránh mặt.",
        ),
        khac(),
    ]
}

/// Vai mặc định (`ROLES_DEFAULT`).
pub(crate) fn roles_default() -> Vec<Value> {
    vec![
        role("chinh", "Người làm việc", Hang::Dau, &[], ""),
        role(
            "khac",
            "Người đi cùng",
            Hang::Phu,
            &[],
            "Chỉ báo ngày xung tuổi.",
        ),
    ]
}

/// Bảng `ROLES`: (việc, vai), theo thứ tự của bản Python.
pub(crate) fn roles() -> Vec<(&'static str, Vec<Value>)> {
    vec![
        ("嫁娶", wedding()),
        ("納采問名", wedding()),
        ("興造動土", build_roles()),
        ("修造動土", build_roles()),
        (
            "移徙",
            vec![
                role("chu_nha", "Chủ nhà", Hang::Dau, &["tam_tai"], ""),
                role(
                    "vo_chong",
                    "Vợ hoặc chồng",
                    Hang::Phu,
                    &[],
                    "Chỉ báo ngày xung tuổi.",
                ),
                role(
                    "khac",
                    "Người ở cùng",
                    Hang::Phu,
                    &[],
                    "Chỉ báo ngày xung tuổi.",
                ),
            ],
        ),
        (
            "開市",
            vec![
                role("chu", "Chủ cửa hàng", Hang::Dau, &["tam_tai"], ""),
                role(
                    "gop_von",
                    "Người góp vốn",
                    Hang::Phu,
                    &[],
                    "Chỉ báo ngày xung tuổi.",
                ),
                khac(),
            ],
        ),
        (
            "安葬",
            vec![
                role(
                    "nguoi_mat",
                    "Người mất",
                    Hang::Dau,
                    &[],
                    "Ngày không xung tuổi người mất.",
                ),
                role(
                    "chu_tang",
                    "Chủ tang",
                    Hang::Dau,
                    &[],
                    "Con trưởng hoặc người đứng lễ.",
                ),
                role(
                    "khac",
                    "Con cháu",
                    Hang::Phu,
                    &[],
                    "Chỉ báo ngày xung tuổi để tránh mặt.",
                ),
            ],
        ),
    ]
}

/// `GET /api/xem-ngay/roles`.
pub(crate) fn roles_api() -> Value {
    let roles: Map<String, Value> = roles()
        .into_iter()
        .map(|(k, r)| (k.to_owned(), Value::Array(r)))
        .collect();
    json!({"ok": true, "roles": roles, "default": roles_default(), "max_people": MAX_PEOPLE})
}

fn roles_for(action: &str) -> Vec<Value> {
    roles()
        .into_iter()
        .find(|(k, _)| *k == action)
        .map_or_else(roles_default, |(_, r)| r)
}

fn idx(v: i64, m: i64) -> usize {
    usize::try_from(v.rem_euclid(m)).unwrap_or(0)
}

/// Chi của năm âm lịch.
pub(crate) fn year_branch(lunar_year: i64) -> &'static str {
    CHI[idx(lunar_year - 4, 12)]
}

/// Can chi của năm âm lịch.
pub(crate) fn year_ganzhi(lunar_year: i64) -> String {
    format!(
        "{}{}",
        STEMS[idx(lunar_year - 4, 10)],
        year_branch(lunar_year)
    )
}

fn dai_loi(birth_branch: &str) -> Map<String, Value> {
    let i = i64::try_from(chi_idx(birth_branch)).unwrap_or(0);
    let step = if i % 2 == 0 { 1 } else { -1 };
    let mut label: HashMap<usize, usize> = HashMap::new();
    for k in 0..12i64 {
        label.insert(idx(i + step * (k + 1), 12), idx(k, 6));
    }
    let months: Vec<Value> = (1..=12i64)
        .map(|m| {
            let b = idx(m + 1, 12);
            let (code, vi) = DAI_LOI[label.get(&b).copied().unwrap_or(0)];
            json!({"month": m, "branch": CHI[b], "code": code, "vi": vi})
        })
        .collect();
    let dl: Vec<Value> = months
        .iter()
        .filter(|x| x["code"] == "大利")
        .map(|x| x["month"].clone())
        .collect();
    let mut o = Map::new();
    o.insert("birth_branch".into(), Value::from(birth_branch));
    o.insert("months".into(), Value::Array(months));
    o.insert("dai_loi_months".into(), Value::Array(dl));
    o
}

fn kim_lau(age: i64) -> Option<&'static str> {
    match age.rem_euclid(9) {
        1 => Some("Kim Lâu Thân (hại bản thân)"),
        3 => Some("Kim Lâu Thê (hại vợ)"),
        6 => Some("Kim Lâu Tử (hại con)"),
        8 => Some("Kim Lâu Súc (hại vật nuôi, của cải)"),
        _ => None,
    }
}

/// Hoang Ốc phạm (cung 3, 5, 6): tên cung.
fn hoang_oc_pham(age: i64) -> Option<&'static str> {
    if age < 10 {
        return None;
    }
    let cung = ((age.div_euclid(10) - 1) + age.rem_euclid(10)).rem_euclid(6) + 1;
    matches!(cung, 3 | 5 | 6).then(|| HOANG_OC[idx(cung - 1, 6)])
}

fn tam_tai(birth_branch: &str, lunar_year: i64) -> bool {
    let yb = year_branch(lunar_year);
    [
        ("申子辰", "寅卯辰"),
        ("寅午戌", "申酉戌"),
        ("亥卯未", "巳午未"),
        ("巳酉丑", "亥子丑"),
    ]
    .iter()
    .any(|(g, ys)| g.contains(birth_branch) && !birth_branch.is_empty() && ys.contains(yb))
}

/// Chi giờ → tên thần của một ngày theo chi ngày (`hour_gods`).
pub(crate) fn hour_gods(day_branch: &str) -> [&'static str; 12] {
    let start = match chi_idx(day_branch) % 6 {
        0 => 8,
        1 => 10,
        2 => 0,
        3 => 2,
        4 => 4,
        _ => 6,
    };
    let mut out = [""; 12];
    for (i, g) in HOANG_DAO_SEQ.iter().enumerate() {
        out[(start + i) % 12] = g;
    }
    out
}

/// Sáu giờ hoàng đạo của một ngày theo chi ngày.
fn hoang_dao_hours(day_branch: &str) -> Value {
    let gods = hour_gods(day_branch);
    Value::Array(
        (0..12)
            .filter(|i| hoang_dao_tot(gods[*i]))
            .map(|i| {
                json!({"branch": CHI[i], "branch_vi": CHI_VI[i], "window": WINDOWS[i],
                       "than": gods[i], "than_vi": v::read(gods[i])})
            })
            .collect(),
    )
}

/// Đủ 12 giờ của một ngày có chi `day_branch` (Tý → Hợi), mỗi giờ kèm thần trực giờ và hoàng đạo hay
/// không; cho vòng 12 giờ của màn Hôm nay (giao diện mới).
pub(crate) fn gio_trong_ngay(day_branch: &str) -> Vec<Value> {
    let gods = hour_gods(day_branch);
    (0..12)
        .map(|i| {
            json!({"branch": CHI[i], "branch_vi": CHI_VI[i], "window": WINDOWS[i],
                   "than": gods[i], "than_vi": v::read(gods[i]), "hoang_dao": hoang_dao_tot(gods[i])})
        })
        .collect()
}

/// `{b: hoang_dao_hours(b) for b in CHI}`.
pub(crate) fn hoang_dao_all() -> Value {
    Value::Object(
        CHI.iter()
            .map(|b| ((*b).to_owned(), hoang_dao_hours(b)))
            .collect(),
    )
}

/// Ngày kỵ dân gian theo ngày âm lịch (`folk_day`).
pub(crate) fn folk_day(lunar: Option<&Value>) -> Value {
    if !dung(lunar) {
        return json!([]);
    }
    let d = lunar.and_then(|l| l.get("day")).and_then(so_nguyen);
    let mut out = Vec::new();
    if d.is_some_and(|d| [3, 7, 13, 18, 22, 27].contains(&d)) {
        out.push(json!({"code": "TAM_NUONG", "vi": "Tam Nương"}));
    }
    if d.is_some_and(|d| [5, 14, 23].contains(&d)) {
        out.push(json!({"code": "NGUYET_KY", "vi": "Nguyệt Kỵ"}));
    }
    Value::Array(out)
}

/// Số nguyên theo phép so `==` của Python (`3.0 == 3`).
fn so_nguyen(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| {
            n.as_f64().and_then(|f| {
                #[expect(clippy::cast_possible_truncation, reason = "chỉ khi f là số nguyên")]
                let i = f as i64;
                #[expect(clippy::cast_precision_loss, reason = "so ngược để chắc là số nguyên")]
                let lai = i as f64;
                #[expect(clippy::float_cmp, reason = "so bằng đúng như `==` của Python")]
                let bang = lai == f;
                bang.then_some(i)
            })
        }),
        Value::Bool(b) => Some(i64::from(*b)),
        _ => None,
    }
}

/// Dấu hiệu của một ngày dùng để chấm điểm (`_score`).
#[derive(Debug, Clone, Copy)]
struct DauHieu {
    /// Có người chính bị xung.
    conflict: bool,
    /// Có người chính được hợp.
    support: bool,
    /// Khớp từ ba việc nên làm trở lên.
    many_yi: bool,
}

fn score(dh: DauHieu, row: &Value) -> i64 {
    let DauHieu {
        conflict,
        support,
        many_yi,
    } = dh;
    let d = row.get("decision").and_then(Value::as_str);
    if d == Some("REJECT") {
        return i64::from(!conflict);
    }
    if conflict {
        return 2;
    }
    if matches!(d, Some("STRICT_DATE_HOUR" | "STRICT_DATE")) {
        return if support { 9 } else { 7 } + i64::from(many_yi);
    }
    match row.get("action_state").and_then(Value::as_str) {
        Some("YI") => {
            if support {
                6
            } else {
                5
            }
        }
        Some("BOTH") => 4,
        _ => 3,
    }
}

fn mang(v: Option<&Value>) -> Vec<Value> {
    match v {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    }
}

fn them_relation_vi(xs: &[Value]) -> Value {
    Value::Array(
        xs.iter()
            .map(|c| {
                let mut c = c.clone();
                let r = v::read_v(c.get("relation").unwrap_or(&Value::Null));
                if let Value::Object(o) = &mut c {
                    o.insert("relation_vi".into(), Value::from(r));
                }
                c
            })
            .collect(),
    )
}

fn la_nguoi_chinh(c: &Value, main: &BTreeSet<String>) -> bool {
    c.get("person")
        .and_then(Value::as_str)
        .is_some_and(|p| main.contains(p))
}

/// Một ngày của kết quả (`_day`).
fn ngay(row: &Value, main: &BTreeSet<String>) -> Value {
    let conf = mang(row.get("person_conflicts"));
    let sup = mang(row.get("person_supports"));
    let conf_main: Vec<Value> = conf
        .iter()
        .filter(|c| la_nguoi_chinh(c, main))
        .cloned()
        .collect();
    let sup_main: Vec<Value> = sup
        .iter()
        .filter(|c| la_nguoi_chinh(c, main))
        .cloned()
        .collect();
    let conf_other: Vec<Value> = conf
        .iter()
        .filter(|c| !la_nguoi_chinh(c, main))
        .cloned()
        .collect();
    let many_yi = mang(row.get("yi_matched")).len() >= 3;
    let pts = score(
        DauHieu {
            conflict: !conf_main.is_empty(),
            support: !sup_main.is_empty(),
            many_yi,
        },
        row,
    );
    let (lv, lv_vi) = level(pts);
    let gio = mang(row.get("hours"));
    let kept: BTreeSet<String> = gio.iter().map(|h| chuoi(&h["branch"]).to_owned()).collect();
    let loc: Vec<&Value> = gio
        .iter()
        .filter(|h| {
            let rel = h.get("relation").unwrap_or(&Value::Null);
            !(rel.is_null() || rel == "NEUTRAL") || dung(h.get("shensha"))
        })
        .collect();
    let chon: Vec<&Value> = if loc.is_empty() {
        gio.iter().collect()
    } else {
        loc
    };
    let hours: Vec<Value> = chon
        .into_iter()
        .map(|h| {
            let mut o = h.as_object().cloned().unwrap_or_default();
            let b = h.get("branch").unwrap_or(&Value::Null);
            let bvi = match b.as_str() {
                Some(s) if CHI_CHUOI.contains(s) => {
                    // `CHI.index(...)` của chuỗi: chi đầu của đoạn khớp.
                    let pos = CHI_CHUOI.find(s).unwrap_or(0);
                    Value::from(CHI_VI[CHI_CHUOI[..pos].chars().count()])
                }
                _ => b.clone(),
            };
            o.insert("branch_vi".into(), bvi);
            if dung(h.get("relation")) {
                o.insert("relation_vi".into(), Value::from(v::read_v(&h["relation"])));
            }
            if dung(h.get("shensha")) {
                o.insert(
                    "shensha_vi".into(),
                    Value::Array(
                        mang(h.get("shensha"))
                            .iter()
                            .map(|x| Value::from(v::read_v(x)))
                            .collect(),
                    ),
                );
            }
            Value::Object(o)
        })
        .collect();
    let dgz = chuoi(&row["day_ganzhi"]);
    let gods = hour_gods(&dgz.chars().nth(1).map_or_default(String::from));
    let hd_off: Vec<Value> = (0..12)
        .filter(|i| !kept.is_empty() && !kept.contains(CHI[*i]) && hoang_dao_tot(gods[*i]))
        .map(|i| Value::from(CHI[i]))
        .collect();
    json!({
        "date": row["date"], "weekday": row["weekday"], "lunar": row.get("lunar").cloned().unwrap_or(Value::Null),
        "day_ganzhi": row["day_ganzhi"], "day_ganzhi_vi": v::read(dgz),
        "score": pts, "level": lv, "level_vi": lv_vi, "decision": row["decision"],
        "decision_vi": row.get("decision_vi").cloned().unwrap_or(Value::Null),
        "yi": v::read_all(&mang(row.get("yi_matched"))), "ji": v::read_all(&mang(row.get("ji_matched"))),
        "hours": hours, "hour_source_vi": row.get("hour_source_vi").cloned().unwrap_or(Value::Null),
        "conflicts": them_relation_vi(&conf_main), "supports": them_relation_vi(&sup_main),
        "conflicts_other": them_relation_vi(&conf_other),
        "hd_off": hd_off,
        "tuc_ngay": folk_day(row.get("lunar")),
        "reasons_vi": if dung(row.get("review_reasons_vi")) { row["review_reasons_vi"].clone() } else { json!([]) },
    })
}

/// `_ok(r, what)`: kết quả lỗi của một môn thành `ApiError` 422.
pub(crate) fn ok_hoac_loi(
    r: Map<String, Value>,
    what: &str,
) -> Result<Map<String, Value>, ApiError> {
    if dung(r.get("ok")) {
        return Ok(r);
    }
    let err = r.get("error").filter(|e| dung(Some(e)));
    let code = err
        .and_then(|e| e.get("code"))
        .and_then(Value::as_str)
        .unwrap_or("CLI_ERROR")
        .to_owned();
    let msg = match err.and_then(|e| e.get("message")) {
        Some(m) => py_str(m),
        None => "không tính được".to_owned(),
    };
    Err(ApiError::new(422, code, format!("{what}: {msg}")))
}

/// Một người đã đọc (`_person`).
struct Nguoi {
    o: Map<String, Value>,
}

impl Nguoi {
    fn ten(&self) -> &str {
        chuoi(&self.o["name"])
    }

    fn main(&self) -> bool {
        self.o["main"] == true
    }

    fn tuc(&self) -> Vec<String> {
        mang(self.o.get("tuc"))
            .iter()
            .map(|x| chuoi(x).to_owned())
            .collect()
    }
}

fn person(p: &Value, i: usize, run: Chay, action: &str) -> Result<Nguoi, Loi> {
    let Value::Object(p) = p else {
        return Err(ApiError::new(
            400,
            "PERSON_INVALID",
            "mỗi người là một object {name, birth_date, role}",
        )
        .into());
    };
    let rs = roles_for(action);
    let rk = p.get("role").unwrap_or(&Value::Null);
    let role = if rk.is_null() || rk == "" {
        role(
            "",
            "Người làm việc",
            Hang::Chinh,
            tuc_for_action(action),
            "",
        )
    } else {
        if rk.is_array() || rk.is_object() {
            // `rk in roles` với list / dict: TypeError (không băm được).
            return Err(Loi::NoiBo("TypeError"));
        }
        let tim = rk
            .as_str()
            .and_then(|k| rs.iter().find(|r| r["key"] == k).cloned());
        let Some(r) = tim else {
            let ten: String = py_str(rk).chars().take(20).collect();
            let cac: Vec<&str> = rs.iter().map(|r| chuoi(&r["key"])).collect();
            return Err(ApiError::new(
                422,
                "ROLE_INVALID",
                format!(
                    "vai '{ten}' không có cho việc này; các vai: {}",
                    cac.join(", ")
                ),
            )
            .into());
        };
        r
    };
    let mac_dinh = format!("Người {}", i + 1);
    let goc = match p.get("name") {
        Some(n) if dung(Some(n)) => py_str(n),
        _ => chuoi(&role["vi"]).to_owned(),
    };
    let goc = if goc.is_empty() {
        mac_dinh.clone()
    } else {
        goc
    };
    let mut name: String = strip_py(&goc).chars().take(40).collect();
    if name.is_empty() {
        name = mac_dinh;
    }
    let bd =
        fromisoformat(&py_str(p.get("birth_date").unwrap_or(&Value::Null))).ok_or_else(|| {
            ApiError::new(
                422,
                "BIRTH_DATE_REQUIRED",
                format!("{name}: cần ngày sinh dương lịch dạng YYYY-MM-DD"),
            )
        })?;
    let (dd, mm, yy) = (i64::from(bd.ngay), i64::from(bd.thang), i64::from(bd.nam));
    let doi = if yy < am_lich::MIN_YEAR {
        am_lich::solar_to_lunar_pre1968(dd, mm, yy).map(|l| (l.year, am_lich::PRE1968_PROFILE_ID))
    } else {
        am_lich::solar_to_lunar(dd, mm, yy).map(|l| (l.year, am_lich::PROFILE_ID))
    };
    let (ly, basis) = doi.map_err(|_| {
        ApiError::new(
            422,
            "BIRTH_YEAR_RANGE",
            format!(
                "{name}: năm sinh phải trong khoảng {}–{}",
                am_lich::PRE1968_MIN_YEAR,
                am_lich::MAX_YEAR
            ),
        )
    })?;
    let stamp = format!("{} 12:00", iso(bd));
    let pil = ok_hoac_loi(
        run.json(
            "lich",
            &json!({"action": "pillars", "birth_time": stamp, "utc_offset": 7}),
        )?,
        &format!("{name}: tứ trụ"),
    )?;
    let lgz = year_ganzhi(ly);
    let o = json!({"name": name, "role": role["key"], "role_vi": role["vi"], "main": dung(role.get("main")),
                   "tuc": role["tuc"], "birth_date": iso(bd),
                   "year_ganzhi": pil["pillars"]["year"]["han"], "year_ganzhi_vi": pil["pillars"]["year"]["vi"],
                   "lunar_birth_year": ly, "lunar_birth_year_vi": v::read(&lgz),
                   "birth_branch": year_branch(ly), "lunar_birth_ganzhi": lgz, "lunar_calendar": basis});
    Ok(Nguoi {
        o: o.as_object().cloned().unwrap_or_default(),
    })
}

/// Tên không trùng; có người mượn tuổi thì chủ nhà thôi là người chính.
fn settle_roles(people: &mut [Nguoi]) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for p in people.iter_mut() {
        let ten = p.ten().to_owned();
        let n = seen.get(&ten).copied().unwrap_or(0) + 1;
        seen.insert(ten.clone(), n);
        if n > 1 {
            let moi: String = format!("{ten} {n}").chars().take(44).collect();
            p.o.insert("name".into(), Value::from(moi));
        }
    }
    if people.iter().any(|p| p.o["role"] == "muon_tuoi") {
        for p in people.iter_mut() {
            if p.o["role"] == "chu_nha" {
                p.o.insert("main".into(), Value::Bool(false));
                p.o.insert(
                    "note_vi".into(),
                    Value::from(
                        "Đã có người mượn tuổi đứng lễ: chủ nhà chỉ báo xung tuổi để tránh mặt.",
                    ),
                );
            }
        }
    }
}

fn tuc_viet(people: &[Nguoi], lunar_years: &[i64]) -> Vec<Value> {
    let mut out = Vec::new();
    for p in people {
        let kinds = p.tuc();
        if kinds.is_empty() {
            continue;
        }
        let co = |k: &str| kinds.iter().any(|x| x == k);
        let lby = p.o["lunar_birth_year"].as_i64().unwrap_or(0);
        let bb = chuoi(&p.o["birth_branch"]);
        for &y in lunar_years {
            let age = y - lby + 1;
            let mut flags = Vec::new();
            if co("kim_lau")
                && let Some(k) = kim_lau(age)
            {
                let mut flag = json!({"code": "KIM_LAU", "vi": k});
                if KIM_LAU_EXEMPT.contains(&chuoi(&p.o["lunar_birth_ganzhi"])) {
                    flag["note_vi"] =
                        Value::from("Tuổi này thuộc 8 tuổi dân gian cho là không kỵ Kim Lâu.");
                }
                flags.push(flag);
            }
            if co("hoang_oc")
                && let Some(h) = hoang_oc_pham(age)
            {
                flags.push(json!({"code": "HOANG_OC", "vi": format!("Hoang Ốc: {h}")}));
            }
            if co("tam_tai") && tam_tai(bb, y) {
                flags.push(json!({"code": "TAM_TAI", "vi": "Tam Tai"}));
            }
            out.push(json!({"person": p.o["name"], "role_vi": p.o.get("role_vi").cloned().unwrap_or_else(|| json!("")),
                            "lunar_year": y,
                            "lunar_year_vi": format!("{y} ({})", CHI_VI[chi_idx(year_branch(y))]),
                            "tuoi_mu": age, "flags": flags}));
        }
    }
    out
}

/// `site.get("sitting_branch") in CHI` (chuỗi con của `CHI`); `None` khi không phải chuỗi.
fn trong_chi(v: Option<&Value>) -> Result<Option<String>, Loi> {
    match v {
        Some(Value::String(s)) => Ok(CHI_CHUOI.contains(s.as_str()).then(|| s.clone())),
        // `None in "..."`, số, list, dict: TypeError.
        _ => Err(Loi::NoiBo("TypeError")),
    }
}

/// `build(payload, run)` của `xem_ngay.py`.
///
/// # Errors
///
/// Như bản Python: lỗi API có mã, hoặc lỗi nội bộ khi bản Python ném ngoại lệ không bắt.
#[expect(
    clippy::too_many_lines,
    reason = "theo đúng một hàm `build` của bản Python"
)]
pub(crate) fn build(payload: &Value, run: Chay) -> Result<Value, Loi> {
    let Value::Object(pl) = payload else {
        return Err(khong_phai_object().into());
    };
    let doc_ngay = |k: &str| fromisoformat(&py_str(pl.get(k).unwrap_or(&Value::Null)));
    let (Some(s), Some(e)) = (doc_ngay("start_date"), doc_ngay("end_date")) else {
        return Err(ApiError::new(
            422,
            "DATE_RANGE_REQUIRED",
            "start_date, end_date dạng YYYY-MM-DD",
        )
        .into());
    };
    let so = |n: khk_lich::thoi_gian::Ngay| khk_lich::thoi_gian::so_ngay(n.nam, n.thang, n.ngay);
    if e < s || so(e) - so(s) >= MAX_DAYS {
        return Err(ApiError::new(
            422,
            "DATE_RANGE_INVALID",
            format!("khoảng ngày tối đa {MAX_DAYS} ngày"),
        )
        .into());
    }
    let raw_people = match pl.get("people") {
        Some(x) if dung(Some(x)) => x.clone(),
        _ => json!([]),
    };
    let raw_people = match raw_people {
        Value::Array(a) if a.len() <= MAX_PEOPLE => a,
        _ => {
            return Err(
                ApiError::new(422, "PEOPLE_INVALID", format!("tối đa {MAX_PEOPLE} người")).into(),
            );
        }
    };
    let action_raw = pl.get("action").unwrap_or(&Value::Null);
    let action = if dung(Some(action_raw)) {
        py_str(action_raw)
    } else {
        String::new()
    };
    let mut people = Vec::new();
    for (i, p) in raw_people.iter().enumerate() {
        people.push(person(p, i, run, &action)?);
    }
    settle_roles(&mut people);
    let main: BTreeSet<String> = people
        .iter()
        .filter(|p| p.main())
        .map(|p| p.ten().to_owned())
        .collect();
    let mut tn_in = json!({"action": action_raw, "start_date": iso(s), "end_date": iso(e),
        "people": people.iter().map(|p| json!({"name": p.o["name"], "year_ganzhi": p.o["year_ganzhi"],
                                               "from_bat_tu": true})).collect::<Vec<_>>(),
        "top_n": MAX_DAYS, "include_rejected_rows": true});
    if let Some(Value::Object(site)) = pl.get("site")
        && let Some(sb) = trong_chi(site.get("sitting_branch"))?
    {
        let facing = match site.get("facing_branch") {
            Some(f) if dung(Some(f)) => f.clone(),
            _ => {
                let pos = CHI_CHUOI[..CHI_CHUOI.find(sb.as_str()).unwrap_or(0)]
                    .chars()
                    .count();
                Value::from(CHI[(pos + 6) % 12])
            }
        };
        tn_in["site"] = json!({"sitting_branch": sb, "facing_branch": facing});
    }
    let tn = ok_hoac_loi(run.json("trach-nhat", &tn_in)?, "Trạch Nhật")?;
    let mut rows: Vec<Value> = mang(tn.get("strict_candidates"));
    rows.extend(mang(tn.get("review_required")));
    rows.extend(mang(tn.get("rejected_rows")));
    let mut days: Vec<Value> = rows.iter().map(|r| ngay(r, &main)).collect();
    days.sort_by(|a, b| chuoi(&a["date"]).cmp(chuoi(&b["date"])));
    let lunar_years: Vec<i64> = days
        .iter()
        .filter(|d| dung(d.get("lunar")))
        .filter_map(|d| d["lunar"]["year"].as_i64())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut counts: BTreeMap<&str, i64> = LEVEL_KEYS.iter().map(|k| (*k, 0)).collect();
    for d in &days {
        if let Some(c) = counts.get_mut(chuoi(&d["level"])) {
            *c += 1;
        }
    }
    let mut warnings = mang(tn.get("warnings"));
    let tn_action = chuoi(&tn["action"]).to_owned();
    let tuc = tuc_viet(&people, &lunar_years);
    let thang_cuoi: Vec<Value> = if tn_action == "嫁娶" {
        people
            .iter()
            .filter(|p| p.tuc().iter().any(|k| k == "dai_loi"))
            .map(|p| {
                let mut o = Map::new();
                o.insert("person".into(), p.o["name"].clone());
                o.insert(
                    "role_vi".into(),
                    p.o.get("role_vi").cloned().unwrap_or_else(|| json!("")),
                );
                o.extend(dai_loi(chuoi(&p.o["birth_branch"])));
                Value::Object(o)
            })
            .collect()
    } else {
        Vec::new()
    };
    if !tuc.is_empty() {
        warnings.push(Value::from(
            "TUC_VIET_SEPARATE: Kim Lâu, Hoang Ốc, Tam Tai là tục dân gian Việt, sách Hiệp Kỷ Biện Phương Thư không có. \
             QMystic tính theo tuổi mụ và năm âm lịch, báo riêng, không cộng vào điểm",
        ));
    }
    if !thang_cuoi.is_empty() {
        warnings.push(Value::from(
            "THANG_CUOI_TUC: tháng đại lợi cưới tính theo tuổi cô dâu. Hiệp Kỷ quyển 36 chép phép này để bác bỏ \
             (\"惑世誣民之尤甚者\", lừa đời dối dân hơn cả), nên QMystic chỉ báo như một tục lệ, không cộng vào điểm",
        ));
    }
    if people
        .iter()
        .any(|p| p.o["lunar_calendar"] == am_lich::PRE1968_PROFILE_ID)
    {
        warnings.push(Value::from(
            "LUNAR_PRE1968_UTC8: người sinh trước năm 1968: năm âm lịch tính theo múi giờ UTC+8, \
             như lịch in ở Việt Nam thời đó; từ 1901 khớp từng ngày với bảng của Đài thiên văn Hồng Kông",
        ));
    }
    if people.iter().any(|p| !p.main()) {
        warnings.push(Value::from(
            "ROLE_SECONDARY: với người ở vai phụ, QMystic chỉ báo ngày xung tuổi (nên tránh mặt); \
             điểm của ngày không đổi",
        ));
    }
    let co_site = tn_in.get("site").is_some();
    let needs_site = matches!(
        tn_action.as_str(),
        "興造動土" | "修造動土" | "安牀" | "移徙"
    ) && !co_site;
    let mut ruleset = tn
        .get("ruleset")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut thang_cuoi_rule = thang_dai_loi_source();
    thang_cuoi_rule["use"] = Value::from(
        "chỉ báo theo tuổi cô dâu, không tính điểm; tháng tính theo \
         tháng âm lịch (tháng Giêng là Dần), tháng nhuận theo số tháng",
    );
    for (k, x) in [
        (
            "score",
            json!("KHK_WEB_DISPLAY_SCALE_V1 (đổi từ các mức của sách, không phải xác suất)"),
        ),
        (
            "tuc_viet",
            json!(
                "Kim Lâu chia 9 dư 1·3·6·8; Hoang Ốc mốc 10 tuổi cung 1; Tam Tai theo tam hợp chi năm sinh; \
                 Tam Nương ngày âm 3·7·13·18·22·27; Nguyệt Kỵ ngày âm 5·14·23"
            ),
        ),
        ("thang_cuoi", thang_cuoi_rule),
        (
            "hoang_dao",
            json!(
                "12 thần theo chi ngày, thứ tự như 六十日時辰定局 (Hiệp Kỷ quyển 32); chỉ tham khảo"
            ),
        ),
        (
            "roles",
            json!("KHK_WEB_ROLES_V1 (vai chính tính vào điểm, vai phụ chỉ báo xung)"),
        ),
    ] {
        ruleset.insert(k.into(), x);
    }
    let mut boundaries = tn
        .get("boundaries")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    boundaries.insert("tuc_viet_rule_type".into(), json!("FOLK_CUSTOM"));
    Ok(json!({
        "ok": true, "schema": SCHEMA, "action": tn["action"], "action_vi": tn["action_vi"],
        "range": tn["range"], "people": people.into_iter().map(|p| Value::Object(p.o)).collect::<Vec<_>>(),
        "roles": roles_for(&tn_action), "site": tn_in.get("site").cloned().unwrap_or(Value::Null),
        "needs_site": needs_site,
        "scale": scale(), "counts": counts, "days": days, "tuc_viet": tuc, "thang_cuoi": thang_cuoi,
        "hoang_dao": hoang_dao_all(),
        "ruleset": ruleset,
        "boundaries": boundaries,
        "warnings": warnings,
    }))
}
