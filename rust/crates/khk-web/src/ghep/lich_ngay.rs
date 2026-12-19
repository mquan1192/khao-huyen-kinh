//! Lịch một ngày cho thẻ "Lịch" (`GET /api/lich-ngay`), như `web/lich_ngay.py`: âm lịch, can chi,
//! hoàng đạo hay hắc đạo, trực, việc nên làm và kiêng theo Trạch Nhật, hướng Hỷ thần, Tài thần,
//! Phúc thần. Không có dữ liệu cá nhân; kết quả giữ theo ngày (giờ Việt Nam).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Mutex, PoisonError};

use khk_lich::thoi_gian::{Ngay, ngay_cua, so_ngay, so_ngay_trong_thang};
use serde_json::{Value, json};

use super::lich_thang::{self as l, MAX_YEAR, MIN_YEAR};
use super::py::{dung, iso};
use super::{Chay, chuoi};
use crate::api::{ApiError, Loi, repr_float};

const SCHEMA: &str = "KHK_LICH_NGAY_V1";
const UTC_OFFSET: f64 = 7.0;
const CACHE_DAYS: usize = 4;
const CACHE_MONTHS: usize = 3;

/// Việc thường ngày, theo thứ tự hiện trên thẻ.
const VIEC: [(&str, &str); 26] = [
    ("祭祀", "Cúng tế"),
    ("祈福", "Cầu phúc"),
    ("出行", "Xuất hành"),
    ("會親友", "Gặp họ hàng"),
    ("嫁娶", "Cưới gả"),
    ("納采問名", "Dạm hỏi"),
    ("移徙", "Chuyển nhà"),
    ("開市", "Khai trương"),
    ("交易", "Giao dịch"),
    ("立券", "Ký kết"),
    ("納財", "Thu tiền"),
    ("修造動土", "Sửa nhà"),
    ("興造動土", "Động thổ"),
    ("豎柱上梁", "Cất nóc"),
    ("安牀", "Kê giường"),
    ("入學", "Nhập học"),
    ("求醫療病", "Chữa bệnh"),
    ("裁衣", "Cắt may"),
    ("剃頭", "Cắt tóc"),
    ("掃舍宇", "Dọn nhà"),
    ("栽種", "Trồng trọt"),
    ("納畜", "Mua gia súc"),
    ("求嗣", "Cầu con"),
    ("上官赴任", "Nhậm chức"),
    ("破土", "Phá thổ"),
    ("安葬", "An táng"),
];

const STEMS: &str = "甲乙丙丁戊己庚辛壬癸";
const HY_THAN: &str = "艮乾坤離巽艮乾坤離巽";
const TAI_THAN: &str = "艮艮坤坤坎坎震震離離";
const PHUC_THAN: &str = "巽巽震震坎離坤坤乾兌";

fn huong_vi(q: &str) -> &'static str {
    match q {
        "坎" => "Bắc (Khảm)",
        "艮" => "Đông Bắc (Cấn)",
        "震" => "Đông (Chấn)",
        "巽" => "Đông Nam (Tốn)",
        "離" => "Nam (Ly)",
        "坤" => "Tây Nam (Khôn)",
        "兌" => "Tây (Đoài)",
        _ => "Tây Bắc (Càn)",
    }
}

fn truc_nghia(truc: &str) -> (&'static str, bool) {
    match truc {
        "建" => ("đứng đầu tháng", false),
        "除" => ("trừ cũ, đón mới", true),
        "滿" => ("đầy, đầy thì tràn", false),
        "平" => ("san bằng chỗ đầy", false),
        "定" => ("yên định, hợp với tháng", true),
        "執" => ("giữ cái đã thành", true),
        "破" => ("xung với tháng", false),
        "危" => ("biết nguy mà giữ", true),
        "成" => ("thành, đủ tam hợp", true),
        "收" => ("thu về", false),
        "開" => ("mở, sinh khí", true),
        _ => ("đóng lại", false),
    }
}

fn source_huong() -> Value {
    json!({
        "hy_than": [
            {"work": "欽定協紀辨方書", "section": "卷七 義例五 · 喜神",
             "text": "甲巳日艮方寅時乙庚日乾方戌時丙辛日坤方申時丁壬日離方午時戊癸日巽方辰時"},
            {"work": "玉匣記", "section": "民俗吉凶日篇 · 喜神方位歌",
             "text": "甲己在艮乙庚乾，丙辛坤位喜神安，丁壬只在離宮坐，戊癸遊來在巽間。"},
        ],
        "tai_than": [{"work": "玉匣記", "section": "民俗吉凶日篇 · 財神方位歌",
                      "text": "甲乙東北是財神，丙丁向在西南尋，戊己正北坐方位，庚辛正東去安身，壬癸原來正南坐，便是財神方位真。"}],
        "phuc_than": [{"work": "玉匣記", "section": "民俗吉凶日篇 · 福神方位歌",
                       "text": "甲乙東南是福神，丙丁正東是堪宜，戊北己南庚辛坤，壬在乾方癸在西。"}],
        "rule_type": {"hy_than": "TRADITIONAL_RULE", "tai_than": "FOLK_CUSTOM", "phuc_than": "FOLK_CUSTOM"},
        "note": "Hiệp Kỷ chỉ chép Hỷ thần; Tài thần, Phúc thần theo Ngọc Hạp Ký (sách lịch tục), nên ghi là tục lịch.",
    })
}

fn source_truc() -> Value {
    json!({
        "work": "欽定協紀辨方書", "section": "卷四 義例二 · 建除十二神",
        "text": "考原曰按月建十二神除危定執成開為吉建破平收滿閉為凶歴書所謂建滿平收黑除危定執黄成開皆可用閉破不相當者也 … \
                 按建者一月之主 … 建次為除除舊布新 … 故曰滿滿則必溢矣 … 平概滿則平繼滿 … 建前四位則三合合亦定也 … \
                 執者守其成也 … 對七為衝衝則破也 … 救破以危 … 繼危者成何以成建三合備也既成必收 … 故開為生氣也 … \
                 故受之以閉終焉",
    })
}

fn source_hoang_dao() -> Value {
    json!({
        "work": "欽定協紀辨方書", "section": "卷七 義例五 · 黄道黒道",
        "text": "神樞經曰青龍明堂金匱天德玉堂司命皆月内天黄道之神也所值之日皆宜興衆務 … \
                 天刑朱雀白虎天牢元武勾陳者月中黑道也所理之方所值之日皆不可興土功營屋舍移徙逺行嫁娶出軍",
    })
}

const NOTE: &str = "Theo Hiệp Kỷ Biện Phương Thư và Ngọc Hạp Ký; chỉ để tham khảo văn hóa, không phán việc thành bại.";

fn huong(day_ganzhi: &str) -> Value {
    let can = day_ganzhi.chars().next().map_or_default(String::from);
    let i = STEMS[..STEMS.find(can.as_str()).unwrap_or(0)]
        .chars()
        .count();
    let lay = |t: &str| {
        let q = t.chars().nth(i).map_or_default(String::from);
        json!({"han": q, "vi": huong_vi(&q)})
    };
    json!({"hy_than": lay(HY_THAN), "tai_than": lay(TAI_THAN), "phuc_than": lay(PHUC_THAN)})
}

fn quality(than: &Value) -> Value {
    if dung(than.get("hoang_dao")) {
        json!({"key": "hoang-dao", "vi": "Hoàng đạo"})
    } else {
        json!({"key": "hac-dao", "vi": "Hắc đạo"})
    }
}

type HopKy = HashMap<String, (Vec<&'static str>, Vec<&'static str>)>;

/// Bộ nhớ của thẻ: kết quả theo ngày, (Hợp, Kỵ) theo tháng.
#[derive(Debug, Default)]
pub(crate) struct BoNho {
    ngay: Mutex<Vec<(String, Value)>>,
    yiji: Mutex<Vec<((i64, i64), HopKy)>>,
}

fn mot_viec(
    action: &str,
    first: Ngay,
    last: Ngay,
    run: Chay,
) -> Result<HashMap<String, String>, Loi> {
    let r = run.json(
        "trach-nhat",
        &json!({"action": action, "start_date": iso(first), "end_date": iso(last), "people": [],
                "top_n": 400, "include_rejected_rows": true}),
    )?;
    if !dung(r.get("ok")) {
        return Err(ApiError::new(
            500,
            "LICH_NGAY_FAILED",
            format!("Trạch Nhật ({action}) không tính được"),
        )
        .into());
    }
    let mut out = HashMap::new();
    for k in ["strict_candidates", "review_required", "rejected_rows"] {
        let Some(Value::Array(a)) = r.get(k) else {
            return Err(Loi::NoiBo("KeyError"));
        };
        for x in a {
            out.insert(
                chuoi(&x["date"]).to_owned(),
                chuoi(&x["action_state"]).to_owned(),
            );
        }
    }
    Ok(out)
}

fn thang_yiji(year: i64, month: i64, run: Chay, nho: &BoNho) -> Option<HopKy> {
    {
        let yiji = nho.yiji.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, v)) = yiji.iter().find(|(k, _)| *k == (year, month)) {
            return Some(v.clone());
        }
    }
    let nam = i32::try_from(year).ok()?;
    let thang = u32::try_from(month).ok()?;
    let first = Ngay {
        nam,
        thang,
        ngay: 1,
    };
    let last = Ngay {
        nam,
        thang,
        ngay: so_ngay_trong_thang(nam, thang),
    };
    // Như `ThreadPoolExecutor(max_workers=4)` của bản Python: mỗi việc một lần chạy Trạch Nhật.
    let states: Vec<Result<HashMap<String, String>, Loi>> = std::thread::scope(|s| {
        let phan: Vec<_> = VIEC
            .chunks(VIEC.len().div_ceil(4))
            .map(|nhom| {
                s.spawn(move || {
                    nhom.iter()
                        .map(|(h, _)| mot_viec(h, first, last, run))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        phan.into_iter()
            .flat_map(|p| p.join().unwrap_or_default())
            .collect()
    });
    if states.len() != VIEC.len() {
        return None;
    }
    let states: Vec<HashMap<String, String>> = states.into_iter().collect::<Result<_, _>>().ok()?;
    let so_dau = so_ngay(nam, thang, 1);
    let mut out = HopKy::new();
    for n in 0..i64::from(last.ngay) {
        let ngay_iso = iso(ngay_cua(so_dau + n));
        let theo = |st: &str| -> Vec<&'static str> {
            VIEC.iter()
                .zip(&states)
                .filter(|(_, s)| s.get(&ngay_iso).map(String::as_str) == Some(st))
                .map(|((_, vi), _)| *vi)
                .collect()
        };
        let hop = theo("YI");
        let ky = theo("JI");
        out.insert(ngay_iso.clone(), (hop, ky));
    }
    let mut yiji = nho.yiji.lock().unwrap_or_else(PoisonError::into_inner);
    if yiji.len() >= CACHE_MONTHS {
        yiji.remove(0);
    }
    yiji.push(((year, month), out.clone()));
    Some(out)
}

fn ngay_cua_thang(d: Ngay, run: Chay, nho_thang: &l::BoNho) -> Result<Value, Loi> {
    let thang = l::thang(i64::from(d.nam), i64::from(d.thang), run, nho_thang)?;
    let ngay_iso = iso(d);
    match &thang["days"] {
        Value::Array(a) => a
            .iter()
            .find(|x| x["date"] == ngay_iso.as_str())
            .cloned()
            .ok_or(Loi::NoiBo("KeyError")),
        _ => Err(Loi::NoiBo("KeyError")),
    }
}

/// `build(d, run)` của `web/lich_ngay.py`.
///
/// # Errors
///
/// `DATE_OUT_OF_RANGE` (422) ngoài 1901–2100; lỗi của Lịch vạn niên.
pub(crate) fn build(d: Ngay, run: Chay, nho: &BoNho, nho_thang: &l::BoNho) -> Result<Value, Loi> {
    let nam = i64::from(d.nam);
    if !(MIN_YEAR..=MAX_YEAR).contains(&nam)
        || d >= (Ngay {
            nam: 2100,
            thang: 12,
            ngay: 31,
        })
    {
        return Err(ApiError::new(
            422,
            "DATE_OUT_OF_RANGE",
            format!("chỉ tính được từ {MIN_YEAR} đến {MAX_YEAR}"),
        )
        .into());
    }
    let row = ngay_cua_thang(d, run, nho_thang)?;
    let nxt = ngay_cua_thang(d.cong(1), run, nho_thang)?;
    let yiji = thang_yiji(nam, i64::from(d.thang), run, nho);
    let mut warnings = Vec::new();
    let (hop, ky) = if let Some(y) = &yiji {
        let (h, k) = y.get(&iso(d)).cloned().unwrap_or_default();
        (json!(h), json!(k))
    } else {
        warnings.push(json!(
            "YIJI_UNAVAILABLE: chưa tính được việc nên làm, kiêng; phần lịch vẫn đúng"
        ));
        (Value::Null, Value::Null)
    };
    let truc = if dung(row.get("truc")) {
        let (nghia, tot) = truc_nghia(chuoi(&row["truc"]["han"]));
        let mut t = row["truc"].clone();
        t["nghia"] = json!(nghia);
        t["tot"] = json!(tot);
        t
    } else {
        Value::Null
    };
    let hd = dung(row["than"].get("hoang_dao"));
    Ok(json!({
        "ok": true, "schema": SCHEMA, "date": iso(d), "weekday": row["weekday"], "utc_offset": UTC_OFFSET,
        "lunar": row["lunar"],
        "ganzhi": row["ganzhi"],
        "nap_am": row["nap_am"],
        "truc": truc,
        "than": row["than"],
        "quality": quality(&row["than"]),
        "y_nghia": if hd {
            "Ngày có thần hoàng đạo: sách cho là hợp làm nhiều việc (宜興衆務)."
        } else {
            "Ngày có thần hắc đạo: sách dặn tránh động thổ, làm nhà, chuyển nhà, đi xa, cưới gả."
        },
        "hop": hop, "ky": ky,
        "huong": huong(chuoi(&row["ganzhi"]["day"]["han"])),
        "folk": row["folk"],
        "alt": row["alt"],
        "ngay_mai": {"date": nxt["date"], "than": nxt["than"], "quality": quality(&nxt["than"])},
        "note": NOTE,
        "ruleset": {
            "calendar": "như Lịch vạn niên KHK (lich_thang.py): âm lịch Việt UTC+7, trực và thần theo engine Trạch Nhật",
            "yiji": "engine Trạch Nhật, 欽定協紀辨方書 卷11 用事: Hợp = chỉ nghi khớp (YI), Kỵ = chỉ kỵ khớp (JI); \
                     vừa nghi vừa kỵ (BOTH) không xếp bên nào",
            "viec": VIEC.iter().map(|(h, vi)| json!({"han": h, "vi": vi})).collect::<Vec<_>>(),
            "hoang_dao": source_hoang_dao(), "truc": source_truc(), "huong": source_huong(),
        },
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "folk_rule_type": "FOLK_CUSTOM", "predictive_claim": false,
                       "personal_data": false},
        "warnings": warnings,
    }))
}

/// Kết quả của ngày `d` (giờ Việt Nam), giữ trong bộ nhớ khi đủ phần Hợp, Kỵ (`Cache.get`).
///
/// # Errors
///
/// Như [`build`].
pub(crate) fn lay(d: Ngay, run: Chay, nho: &BoNho, nho_thang: &l::BoNho) -> Result<Value, Loi> {
    let khoa = iso(d);
    let mut ngay = nho.ngay.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, v)) = ngay.iter().find(|(k, _)| *k == khoa) {
        return Ok(v.clone());
    }
    let v = build(d, run, nho, nho_thang)?;
    if v["warnings"].as_array().is_some_and(Vec::is_empty) {
        if ngay.len() >= CACHE_DAYS {
            ngay.remove(0);
        }
        ngay.push((khoa, v.clone()));
    }
    Ok(v)
}

/// Thứ tự khóa của kết quả trong bản Python (dict giữ thứ tự chèn), để thân trả về và `ETag` giống
/// từng byte.
const THU_TU: [&str; 50] = [
    "ok",
    "schema",
    "date",
    "weekday",
    "utc_offset",
    "lunar",
    "ganzhi",
    "day",
    "month",
    "is_leap",
    "year",
    "year_ganzhi",
    "year_vi",
    "key",
    "code",
    "han",
    "vi",
    "element",
    "nghia",
    "tot",
    "nap_am",
    "month_branch",
    "calendar",
    "yiji",
    "viec",
    "hoang_dao",
    "truc",
    "than",
    "quality",
    "y_nghia",
    "hop",
    "ky",
    "huong",
    "hy_than",
    "tai_than",
    "phuc_than",
    "folk",
    "alt",
    "ngay_mai",
    "rule_type",
    "folk_rule_type",
    "predictive_claim",
    "personal_data",
    "note",
    "ruleset",
    "boundaries",
    "warnings",
    "work",
    "section",
    "text",
];

fn viet(v: &Value, out: &mut String) {
    match v {
        Value::Object(o) => {
            let mut khoa: Vec<&String> = o.keys().collect();
            khoa.sort_by_key(|k| (THU_TU.iter().position(|x| x == k).unwrap_or(usize::MAX), *k));
            out.push('{');
            for (i, k) in khoa.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                viet(&o[k], out);
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                viet(x, out);
            }
            out.push(']');
        }
        Value::Number(n) if n.is_f64() => {
            let _ = write!(out, "{}", n.as_f64().map_or_else(String::new, repr_float));
        }
        _ => out.push_str(&serde_json::to_string(v).unwrap_or_default()),
    }
}

/// `json.dumps(kq, ensure_ascii=False, separators=(",", ":"))` với thứ tự khóa của bản Python.
pub(crate) fn dumps(v: &Value) -> String {
    let mut out = String::new();
    viet(v, &mut out);
    out
}

/// Số giây tới nửa đêm (giờ Việt Nam), ít nhất 1 (`seconds_to_midnight`); `micro` là micro giây UTC.
pub(crate) fn seconds_to_midnight(micro: i64) -> i64 {
    let ngay = 86_400_000_000i64;
    let local = micro + 7 * 3_600_000_000;
    let con = ngay - local.rem_euclid(ngay);
    (con / 1_000_000).max(1)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{THU_TU, dumps, seconds_to_midnight};

    #[test]
    fn thu_tu_khoa() {
        assert_eq!(
            dumps(&json!({"vi": "a", "han": "b", "x": 7.0, "a": [1, "\n"]})),
            "{\"han\":\"b\",\"vi\":\"a\",\"a\":[1,\"\\n\"],\"x\":7.0}"
        );
        let mut k = THU_TU.to_vec();
        k.sort_unstable();
        k.dedup();
        assert_eq!(k.len(), THU_TU.len());
    }

    #[test]
    fn nua_dem() {
        assert_eq!(seconds_to_midnight(17 * 3_600_000_000 - 1_000_000), 1);
        assert_eq!(seconds_to_midnight(17 * 3_600_000_000), 86_400);
    }
}
