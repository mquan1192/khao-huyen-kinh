//! Bát Trạch (hướng nhà) theo 陽宅十書, như `web/bat_trach.py`: cung mệnh (phúc nguyên), nhóm Đông tứ
//! hay Tây tứ, sao du niên của tám phương. Chỉ an theo sách, không chấm nhà.

use serde_json::{Map, Value, json};

use super::han_viet as v;
use super::py::py_str;
use crate::api::ApiError;

const SCHEMA: &str = "KHK_BAT_TRACH_V1";
const MIN_YEAR: i64 = 1864;
const MAX_YEAR: i64 = 2100;
const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

/// Bát quái theo vòng mà bài 大遊年 đếm.
const GUA: [&str; 8] = ["乾", "坎", "艮", "震", "巽", "離", "坤", "兌"];
const GUA_VI: [&str; 8] = ["Càn", "Khảm", "Cấn", "Chấn", "Tốn", "Ly", "Khôn", "Đoài"];
const DIRECTION_VI: [&str; 8] = [
    "Tây Bắc",
    "Bắc",
    "Đông Bắc",
    "Đông",
    "Đông Nam",
    "Nam",
    "Tây Nam",
    "Tây",
];
/// Thứ tự in tám phương.
const THU_TU: [&str; 8] = ["坎", "艮", "震", "巽", "離", "坤", "兌", "乾"];
/// Bài 大遊年, theo thứ tự `GUA`.
const YOU_NIAN: [&str; 8] = [
    "六天五禍絕延生",
    "五天生延絕禍六",
    "六絕禍生延天五",
    "延生禍絕五天六",
    "天五六禍生絕延",
    "六五絕延禍生天",
    "天延絕生禍五六",
    "生禍延絕六五天",
];
const YUAN_EPOCH: i64 = 1504;
const YUAN: [(&str, &str); 3] = [
    ("上元", "Thượng nguyên"),
    ("中元", "Trung nguyên"),
    ("下元", "Hạ nguyên"),
];

fn vi_tri_gua(g: &str) -> usize {
    GUA.iter().position(|x| *x == g).unwrap_or(0)
}

/// Quái của số Lạc thư (5 không có).
fn luoshu(n: i64) -> Option<&'static str> {
    Some(match n {
        1 => "坎",
        2 => "坤",
        3 => "震",
        4 => "巽",
        6 => "乾",
        7 => "兌",
        8 => "艮",
        9 => "離",
        _ => return None,
    })
}

fn star(key: char) -> Value {
    let (han, vi, alias, nine, nine_vi, element, group) = match key {
        '生' => ("生氣", "Sinh Khí", None, "貪狼", "Tham Lang", "木", "cat"),
        '天' => (
            "天乙",
            "Thiên Ất",
            Some("Thiên Y"),
            "巨門",
            "Cự Môn",
            "土",
            "cat",
        ),
        '延' => ("延年", "Diên Niên", None, "武曲", "Vũ Khúc", "金", "cat"),
        '禍' => ("禍害", "Họa Hại", None, "祿存", "Lộc Tồn", "土", "hung"),
        '六' => ("六煞", "Lục Sát", None, "文曲", "Văn Khúc", "水", "hung"),
        '五' => ("五鬼", "Ngũ Quỷ", None, "廉貞", "Liêm Trinh", "火", "hung"),
        '絕' => ("絕命", "Tuyệt Mệnh", None, "破軍", "Phá Quân", "金", "hung"),
        _ => ("伏位", "Phục Vị", None, "輔弼", "Phụ Bật", "木", "ban_cung"),
    };
    let element_vi = match element {
        "木" => "Mộc",
        "火" => "Hỏa",
        "土" => "Thổ",
        "金" => "Kim",
        _ => "Thủy",
    };
    let mut o = json!({"han": han, "vi": vi, "nine": nine, "nine_vi": nine_vi, "element": element,
                       "group": group, "element_vi": element_vi});
    if let Some(a) = alias {
        o["alias_vi"] = Value::from(a);
    }
    o
}

fn source() -> Value {
    json!({
        "work": "陽宅十書 (欽定古今圖書集成 博物彙編 藝術典 卷675–676 堪輿部彙考)",
        "fu_yuan": "生人之年值何卦此卦即為福德宮而男中五則寄坤宮女中五則寄艮宮",
        "yuan": "上元甲子一宮連中元起巽下兌間上五中二下八女男逆女順起根源",
        "you_nian": "乾六天五禍絕延生 坎五天生延絕禍六 艮六絕禍生延天五 震延生禍絕五天六 \
                     巽天五六禍生絕延 離六五絕延禍生天 坤天延絕生禍五六 兌生禍延絕六五天",
        "use": "數至吉星得地處宜居住開門凶星宜碾磨豬圈之類",
        "house": "九宮是八卦之名實在人生年福德不在居宅 蓋宅但可謂八方不可謂八卦",
        "couple": "大抵夫婦福德不同則當以夫為主耳",
    })
}

fn idx(v: i64, m: i64) -> usize {
    usize::try_from(v.rem_euclid(m)).unwrap_or(0)
}

/// Can chi của năm.
pub(crate) fn ganzhi(year: i64) -> String {
    format!(
        "{}{}",
        STEMS[idx(year - 4, 10)],
        BRANCHES[idx(year - 4, 12)]
    )
}

/// Cung phúc nguyên của người sinh năm âm lịch `year`.
fn fu_yuan(year: i64, phai: Phai) -> Value {
    let nam = phai == Phai::Nam;
    let k = (year - YUAN_EPOCH).rem_euclid(180);
    let (y, start_year, n) = (k / 60, year - k % 60, k % 60);
    let start = if nam { [1, 4, 7] } else { [5, 2, 8] }[idx(y, 3)];
    let num = if nam {
        (start - 1 - n).rem_euclid(9) + 1
    } else {
        (start - 1 + n).rem_euclid(9) + 1
    };
    let gua = luoshu(num).unwrap_or(if nam { "坤" } else { "艮" });
    let dong = matches!(gua, "震" | "巽" | "坎" | "離");
    let gz = ganzhi(year);
    json!({"year": year, "ganzhi": gz, "ganzhi_vi": v::read(&gz), "number": num, "gua": gua,
           "vi": GUA_VI[vi_tri_gua(gua)], "via_center": num == 5,
           "yuan": {"han": YUAN[idx(y, 3)].0, "vi": YUAN[idx(y, 3)].1, "from": start_year},
           "group": if dong { "dong" } else { "tay" },
           "group_vi": if dong { "Đông tứ mệnh" } else { "Tây tứ mệnh" }})
}

/// Tên Việt của một quẻ.
pub(crate) fn ten_gua(g: &str) -> &'static str {
    GUA_VI[vi_tri_gua(g)]
}

/// Sao đại du niên của quẻ `b` khởi từ cung `a` (dùng cho Hợp tuổi, để so với tiểu du niên).
pub(crate) fn du_nien(a: &str, b: &str) -> Value {
    let tu = vi_tri_gua(a);
    let buoc = (vi_tri_gua(b) + 8 - tu) % 8;
    let sao = buoc
        .checked_sub(1)
        .and_then(|n| YOU_NIAN[tu].chars().nth(n));
    star(sao.unwrap_or('伏'))
}

/// Tám phương với sao du niên khởi từ cung `gua`.
fn directions(gua: &str) -> Value {
    let i = vi_tri_gua(gua);
    let mut ds: Vec<(&str, char)> = vec![(gua, '伏')];
    for (k, key) in YOU_NIAN[i].chars().enumerate() {
        ds.push((GUA[(i + k + 1) % 8], key));
    }
    ds.sort_by_key(|(g, _)| THU_TU.iter().position(|x| x == g));
    Value::Array(
        ds.into_iter()
            .map(|(g, key)| {
                let j = vi_tri_gua(g);
                json!({"gua": g, "gua_vi": GUA_VI[j], "direction_vi": DIRECTION_VI[j], "star": star(key)})
            })
            .collect(),
    )
}

/// `str(v or "").strip().lower()` rồi đổi sang `nam` / `nu`.
/// Giới tính, quyết định chiều khởi cung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phai {
    Nam,
    Nu,
}

fn gender(v: Option<&Value>) -> Result<Phai, ApiError> {
    let s = match v {
        Some(x) if super::py::dung(Some(x)) => py_str(x),
        _ => String::new(),
    };
    match crate::cau_hinh::strip_py(&s).to_lowercase().as_str() {
        "nam" | "male" | "m" => Ok(Phai::Nam),
        "nữ" | "nu" | "female" | "f" => Ok(Phai::Nu),
        _ => Err(ApiError::new(
            422,
            "GENDER_REQUIRED",
            "gender là 'nam' hoặc 'nữ' (nam nữ khởi cung khác nhau)",
        )),
    }
}

/// `build(payload)` của `web/bat_trach.py`.
///
/// # Errors
///
/// `INPUT_NOT_OBJECT` (400), `YEAR_INVALID`, `GENDER_REQUIRED` (422).
pub(crate) fn build(payload: &Value) -> Result<Value, ApiError> {
    let Value::Object(p) = payload else {
        return Err(super::khong_phai_object());
    };
    let year = p
        .get("year")
        .and_then(Value::as_i64)
        .filter(|y| (MIN_YEAR..=MAX_YEAR).contains(y))
        .ok_or_else(|| {
            ApiError::new(
                422,
                "YEAR_INVALID",
                format!("year là năm sinh âm lịch, số nguyên {MIN_YEAR}–{MAX_YEAR}"),
            )
        })?;
    let phai = gender(p.get("gender"))?;
    let me = fu_yuan(year, phai);
    let gua = me["gua"].as_str().unwrap_or_default().to_owned();
    let mut out: Map<String, Value> = Map::new();
    out.insert("ok".into(), Value::Bool(true));
    out.insert("schema".into(), Value::from(SCHEMA));
    out.insert(
        "gender".into(),
        Value::from(if phai == Phai::Nam { "nam" } else { "nu" }),
    );
    out.insert("directions".into(), directions(&gua));
    out.insert("alt".into(), Value::Null);
    out.insert("source".into(), source());
    out.insert(
        "boundaries".into(),
        json!({"rule_type": "TRADITIONAL_RULE", "predictive_claim": false,
               "note": "Chỉ an cung mệnh và sao tám phương theo sách, không chấm điểm nhà."}),
    );
    let mut warnings = Vec::new();
    if let Some(Value::String(lichun)) = p.get("year_ganzhi_lichun")
        && Some(lichun.as_str()) != me["ganzhi"].as_str()
    {
        for y in [year - 1, year + 1] {
            if ganzhi(y) == *lichun && (MIN_YEAR..=MAX_YEAR).contains(&y) {
                let alt = fu_yuan(y, phai);
                let ag = alt["gua"].as_str().unwrap_or_default().to_owned();
                warnings.push(Value::from(format!(
                    "YEAR_BOUNDARY: sinh giữa Tết và Lập Xuân. Theo năm âm lịch ({}) là cung {}; \
                     theo Lập Xuân ({}) là cung {}. Sách chỉ nói \"生人之年\" (năm sinh), không nói lấy mốc nào",
                    me["ganzhi"].as_str().unwrap_or_default(),
                    me["vi"].as_str().unwrap_or_default(),
                    alt["ganzhi"].as_str().unwrap_or_default(),
                    alt["vi"].as_str().unwrap_or_default(),
                )));
                out.insert(
                    "alt".into(),
                    json!({"menh": alt, "directions": directions(&ag)}),
                );
            }
        }
    }
    out.insert("menh".into(), me);
    out.insert("warnings".into(), Value::Array(warnings));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::build;

    #[test]
    fn cung_menh() {
        let r = build(&json!({"year": 1990, "gender": "nam"})).unwrap();
        assert_eq!(r["menh"]["gua"], "坎");
        assert_eq!(r["directions"][0]["gua"], "坎");
        let r = build(&json!({"year": 1990, "gender": "NỮ"})).unwrap();
        assert_eq!(r["menh"]["gua"], "艮");
        assert_eq!(
            build(&json!({"year": true, "gender": "nam"}))
                .unwrap_err()
                .code,
            "YEAR_INVALID"
        );
    }
}
