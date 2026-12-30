//! Lịch vạn niên dạng lịch tháng (`POST /api/lich-thang`), như `lich_thang.py`: mỗi ngày có dương
//! lịch, âm lịch, can chi, nạp âm, tiết khí, trực, thần hoàng đạo hay hắc đạo của ngày, tuổi xung, sao
//! trực ngày và ngày kỵ dân gian. Không tự đặt quy tắc: gom từ Trạch Nhật, `khk-lich`, `khk-bat-tu`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use khk_bat_tu::bo_sung;
use khk_bat_tu::can_chi::CanChi;
use khk_lich::thoi_gian::{Moc, Ngay, US_PER_DAY, so_ngay, so_ngay_trong_thang};
use khk_lich::{SolarTerm, am_lich};
use serde_json::{Map, Value, json};

use super::han_viet as v;
use super::py::{dung, iso, ordinal, py_str};
use super::xem_ngay::{self as x, CHI, CHI_VI, chi_idx};
use super::{Chay, chuoi};
use crate::api::{ApiError, Loi};

const SCHEMA: &str = "KHK_LICH_THANG_V1";
/// Năm nhỏ nhất, lớn nhất engine Trạch Nhật chạy được.
pub(crate) const MIN_YEAR: i64 = 1901;
/// Năm lớn nhất.
pub(crate) const MAX_YEAR: i64 = 2100;
const UTC_OFFSET: f64 = 7.0;
const ANY_ACTION: &str = "出行";
const TRUC: &str = "建除滿平定執破危成收開閉";
const STEMS: &str = "甲乙丙丁戊己庚辛壬癸";
const CHI_CHUOI: &str = "子丑寅卯辰巳午未申酉戌亥";
const CACHE_MAX: usize = 36;
const TU: [&str; 28] = [
    "角", "亢", "氐", "房", "心", "尾", "箕", "斗", "牛", "女", "虛", "危", "室", "壁", "奎", "婁",
    "胃", "昴", "畢", "觜", "參", "井", "鬼", "柳", "星", "張", "翼", "軫",
];
const TU_VI: [&str; 28] = [
    "Giác", "Cang", "Đê", "Phòng", "Tâm", "Vĩ", "Cơ", "Đẩu", "Ngưu", "Nữ", "Hư", "Nguy", "Thất",
    "Bích", "Khuê", "Lâu", "Vị", "Mão", "Tất", "Chủy", "Sâm", "Tỉnh", "Quỷ", "Liễu", "Tinh",
    "Trương", "Dực", "Chẩn",
];
const CHINH: [&str; 7] = ["木", "金", "土", "日", "月", "火", "水"];
const CHINH_VI: [&str; 7] = ["Mộc", "Kim", "Thổ", "Nhật", "Nguyệt", "Hỏa", "Thủy"];
const YEARS_BACK: i64 = 99;
const US_PER_HOUR: i64 = 3_600_000_000;

fn source() -> Value {
    json!({
        "work": "欽定協紀辨方書", "section": "卷七 義例五 · 黄道黒道",
        "names": "神樞經曰青龍明堂金匱天德玉堂司命皆月内天黄道之神也 … 天刑朱雀白虎天牢元武勾陳者月中黑道也",
        "rule": "其法則寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰\
                 月起日則建寅之月子日為青龍丑日為明堂日起時則子日申時起青龍酉時為明堂依次順數",
        "alias": "查天德黄道又名天對明星又名寳光 … 故取名寳光以别於天德云",
    })
}

fn source_tu() -> Value {
    json!({
        "work": "欽定協紀辨方書", "section": "卷三十六 辨譌 · 伏斷日宻日裁衣日",
        "text": "伏斷日宻日裁衣日皆以值宿起算查二十八宿選擇之法來自西域 … 密日者乃房虚星昴四宿七政屬日 … \
                 且西域二十八宿分屬七政其日各有宜忌與中國風俗逈然不同 … 並不可從",
        "use": "chỉ ghi sao trực ngày để đối chiếu lịch in; Hiệp Kỷ không dùng để chọn ngày nên QMystic không tính vào \
                Chọn ngày và không chép nghi kỵ của từng sao",
    })
}

fn source_xung(year: i64) -> Value {
    json!({
        "work": "欽定協紀辨方書", "section": "卷三十三 用事 · 論本命",
        "text": "本命地支切忌四柱地支衝之若又天干尅命干者名天尅地衝最凶 … 今選擇家通忌天尅地衝年月日時如甲子忌庚午之類\
                 並忌天比地衝年月日時如甲子忌甲午之類 … 又忌日納音尅化命納音而地支相衝者 … 具表扵後",
        "years": format!("năm sinh theo năm can chi (đổi ở Tết âm lịch hoặc Lập Xuân), liệt kê các năm từ {} đến {year}",
                         year - YEARS_BACK),
    })
}

fn tu_of(d: Ngay) -> Value {
    let i = usize::try_from((ordinal(d) + 24).rem_euclid(28)).unwrap_or(0);
    let c = i % 7;
    json!({"han": TU[i], "vi": TU_VI[i], "index": i + 1, "chinh": {"han": CHINH[c], "vi": CHINH_VI[c]}})
}

fn stem_idx(s: &str) -> usize {
    STEMS[..STEMS.find(s).unwrap_or(0)].chars().count()
}

fn stem_el(i: usize) -> &'static str {
    ["木", "木", "火", "火", "土", "土", "金", "金", "水", "水"][i % 10]
}

fn el_khac(e: &str) -> &'static str {
    match e {
        "木" => "土",
        "火" => "金",
        "土" => "水",
        "金" => "木",
        _ => "火",
    }
}

fn nap_khac(e: &str) -> &'static str {
    match e {
        "Kim" => "Mộc",
        "Mộc" => "Thổ",
        "Thổ" => "Thủy",
        "Thủy" => "Hỏa",
        _ => "Kim",
    }
}

fn can_chi(gz: &str) -> CanChi {
    let mut cs = gz.chars();
    let s = cs.next().map_or_default(String::from);
    let b = cs.next().map_or_default(String::from);
    CanChi {
        can: stem_idx(&s),
        chi: chi_idx(&b),
    }
}

fn nap_am(gz: &str) -> Value {
    bo_sung::nap_am(can_chi(gz))
}

/// Năm tuổi bị chi ngày xung, kèm loại theo quyển 33 và các năm sinh trong 0–99 tuổi.
fn xung_ages(day_gz: &str, year: i64) -> Value {
    let mut cs = day_gz.chars();
    let ds = cs.next().map_or_default(String::from);
    let db = cs.next().map_or_default(String::from);
    let xb = CHI[(chi_idx(&db) + 6) % 12];
    let di = stem_idx(&ds);
    let nap = chuoi(&nap_am(day_gz)["element"]).to_owned();
    let mut out = Vec::new();
    for si in (di % 2..10).step_by(2) {
        let s = STEMS.chars().nth(si).map_or_default(String::from);
        let gz = format!("{s}{xb}");
        let mut kinds = Vec::new();
        if si == di {
            kinds.push("天比地衝");
        } else if el_khac(stem_el(di)) == stem_el(si) {
            kinds.push("天剋地衝");
        }
        if nap_khac(&nap) == chuoi(&nap_am(&gz)["element"]) {
            kinds.push("納音剋");
        }
        let first = year - YEARS_BACK;
        let ci = i64::try_from(can_chi(&gz).vi_tri()).unwrap_or(0);
        let y0 = first + (ci - (first - 4)).rem_euclid(60);
        let years: Vec<i64> = (y0..=year).step_by(60).collect();
        let kinds_vi: Vec<&str> = kinds
            .iter()
            .map(|k| match *k {
                "天剋地衝" => "Thiên khắc địa xung",
                "天比地衝" => "Thiên tỷ địa xung",
                _ => "Nạp âm khắc",
            })
            .collect();
        out.push(
            json!({"ganzhi": gz, "vi": v::read(&gz), "kinds": kinds, "kinds_vi": kinds_vi,
                        "years": years}),
        );
    }
    Value::Array(out)
}

/// Thần của ngày theo nguyệt kiến.
fn day_god(month_branch: &str, day_branch: &str) -> &'static str {
    x::hour_gods(month_branch)[chi_idx(day_branch)]
}

fn truc_of(month_branch: &str, day_branch: &str) -> String {
    let i = (chi_idx(day_branch) + 12 - chi_idx(month_branch)) % 12;
    TRUC.chars().nth(i).map_or_default(String::from)
}

fn so_nguyen(payload: &Map<String, Value>, key: &str, lo: i64, hi: i64) -> Result<i64, ApiError> {
    payload
        .get(key)
        .and_then(Value::as_i64)
        .filter(|v| (lo..=hi).contains(v))
        .ok_or_else(|| {
            ApiError::new(
                422,
                format!("{}_INVALID", key.to_uppercase()),
                format!("{key} là số nguyên trong khoảng {lo}–{hi}"),
            )
        })
}

/// Tiết khí của ba năm quanh `year`, theo giờ địa phương (UTC+7).
fn terms(year: i64) -> Vec<(Moc, SolarTerm)> {
    let mut out = Vec::new();
    for y in [year - 1, year, year + 1] {
        for t in khk_lich::terms_in_year(i128::from(y)).unwrap_or_default() {
            out.push((t.utc.cong_micro(7 * US_PER_HOUR), t));
        }
    }
    out.sort_by_key(|(t, _)| *t);
    out
}

fn ten_tiet(t: SolarTerm) -> (&'static str, &'static str) {
    t.to_dict(UTC_OFFSET).map_or(("", ""), |d| (d.han, d.vi))
}

fn moc(d: Ngay, gio: u32, phut: u32) -> Moc {
    Moc::tu_micro(
        so_ngay(d.nam, d.thang, d.ngay) * US_PER_DAY + i64::from(gio * 60 + phut) * 60_000_000,
    )
}

fn ngay_str(m: Moc) -> String {
    iso(m.ngay())
}

fn gio_phut(m: Moc) -> String {
    m.ngay_gio_phut()[11..].to_owned()
}

fn tru(d: Ngay, gio: u32, phut: u32) -> Result<khk_lich::Pillars, Loi> {
    khk_lich::four_pillars(moc(d, gio, phut), Some(UTC_OFFSET), None)
        .map(|f| f.pillars)
        .map_err(|_| Loi::NoiBo("LichError"))
}

/// Âm lịch của một ngày: lấy từ Trạch Nhật, hoặc tính ở UTC+8 khi trước 1968.
fn lunar_of(row: &Value, d: Ngay) -> Result<(Map<String, Value>, bool), Loi> {
    if dung(row.get("lunar")) {
        return Ok((row["lunar"].as_object().cloned().unwrap_or_default(), false));
    }
    let ld =
        am_lich::solar_to_lunar_pre1968(i64::from(d.ngay), i64::from(d.thang), i64::from(d.nam))
            .map_err(|_| Loi::NoiBo("CalendarRangeError"))?;
    let o = json!({"day": ld.day, "month": ld.month, "is_leap": ld.is_leap, "year": ld.year});
    Ok((o.as_object().cloned().unwrap_or_default(), true))
}

fn gz(han: &str) -> Value {
    json!({"han": han, "vi": v::read(han)})
}

#[expect(
    clippy::too_many_lines,
    reason = "theo đúng hàm `_build` của bản Python"
)]
fn lap(year: i64, month: i64, run: Chay) -> Result<Value, Loi> {
    let nam = i32::try_from(year).unwrap_or(0);
    let thang = u32::try_from(month).unwrap_or(1);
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
    let tn = run.json(
        "trach-nhat",
        &json!({"action": ANY_ACTION, "start_date": iso(first), "end_date": iso(last),
                "people": [], "top_n": 400, "include_rejected_rows": true}),
    )?;
    if !dung(tn.get("ok")) {
        let err = tn.get("error").filter(|e| dung(Some(e)));
        let code = err
            .and_then(|e| e.get("code"))
            .and_then(Value::as_str)
            .unwrap_or("CLI_ERROR")
            .to_owned();
        let msg = err
            .and_then(|e| e.get("message"))
            .map_or_else(|| "không tính được".to_owned(), py_str);
        return Err(ApiError::new(422, code, format!("Trạch Nhật: {msg}")).into());
    }
    let mut rows: HashMap<String, Value> = HashMap::new();
    for k in ["strict_candidates", "review_required", "rejected_rows"] {
        if let Some(Value::Array(a)) = tn.get(k) {
            for r in a {
                rows.insert(chuoi(&r["date"]).to_owned(), r.clone());
            }
        }
    }
    let terms = terms(year);
    let (mut days, mut warnings, mut pre1968) = (Vec::new(), Vec::new(), false);
    let so_dau = so_ngay(first.nam, first.thang, first.ngay);
    for n in 0..i64::from(last.ngay) {
        let d = khk_lich::thoi_gian::ngay_cua(so_dau + n);
        let ngay_iso = iso(d);
        let Some(row) = rows.get(&ngay_iso) else {
            return Err(ApiError::new(
                500,
                "CALENDAR_INCOMPLETE",
                format!("phần chọn ngày không trả ngày {ngay_iso}"),
            )
            .into());
        };
        let pil = tru(d, 12, 0)?;
        if row["day_ganzhi"].as_str() != Some(pil.day.han.as_str()) {
            return Err(ApiError::new(
                500,
                "CALENDAR_MISMATCH",
                format!("can chi ngày {ngay_iso} lệch giữa lịch tiết khí và phần chọn ngày"),
            )
            .into());
        }
        let mb = chuoi(&row["solar_month"]["branch"]).to_owned();
        let day_gz = chuoi(&row["day_ganzhi"]).to_owned();
        let db: String = day_gz.chars().nth(1).map_or_default(String::from);
        if pil.month.branch != mb {
            warnings.push(Value::from(format!(
                "MONTH_BOUNDARY: ngày {ngay_iso} là ngày giao tiết: phần chọn ngày lấy tháng {mb}, còn lịch tiết khí lúc 12:00 là tháng \
                 {}; trực và thần của ngày tính theo phần chọn ngày",
                pil.month.branch
            )));
        }
        let (mut lunar, old) = lunar_of(row, d)?;
        pre1968 = pre1968 || old;
        let lgz = x::year_ganzhi(lunar.get("year").and_then(Value::as_i64).unwrap_or(0));
        lunar.insert("year_ganzhi".into(), Value::from(lgz.clone()));
        lunar.insert("year_vi".into(), Value::from(v::read(&lgz)));
        let lunar = Value::Object(lunar);
        let factors: Vec<String> = match row.get("active_factors") {
            Some(Value::Array(a)) => a.iter().map(|f| chuoi(f).to_owned()).collect(),
            _ => Vec::new(),
        };
        let la_ngay = |f: &str, tap: &str| {
            let cs: Vec<char> = f.chars().collect();
            cs.len() == 2 && cs[1] == '日' && tap.contains(cs[0])
        };
        let truc = factors
            .iter()
            .find(|f| la_ngay(f, TRUC))
            .and_then(|f| f.chars().next());
        let than = day_god(&mb, &db);
        let nap = nap_am(&day_gz);
        let start = moc(d, 0, 0);
        let end = start.cong_micro(US_PER_DAY);
        let today: Vec<&(Moc, SolarTerm)> = terms
            .iter()
            .filter(|(t, _)| start <= *t && *t < end)
            .collect();
        let cur = terms.iter().rfind(|(t, _)| *t < end);
        let nxt = terms.iter().find(|(t, _)| *t >= end);
        let (Some(cur), Some(nxt)) = (cur, nxt) else {
            return Err(Loi::NoiBo("IndexError"));
        };
        let xung = CHI[(chi_idx(&db) + 6) % 12];
        let mut alt = Value::Null;
        if let Some((_, t0)) = today.first()
            && t0.is_jie()
        {
            let nb = tru(d, 22, 59)?.month.branch;
            if nb != mb {
                let at = truc_of(nb, &db);
                let ag = day_god(nb, &db);
                let at_vi = at.chars().next().and_then(v::chu).unwrap_or_default();
                alt = json!({"month_branch": nb, "truc": {"han": at, "vi": at_vi},
                             "than": {"han": ag, "vi": v::read(ag), "hoang_dao": x::hoang_dao_tot(ag)}});
            }
        }
        let term = today.first().map_or(Value::Null, |(t, s)| {
            let (han, vi) = ten_tiet(*s);
            json!({"han": han, "vi": vi, "time": gio_phut(*t), "is_jie": s.is_jie()})
        });
        let (cur_han, cur_vi) = ten_tiet(cur.1);
        let (nxt_han, nxt_vi) = ten_tiet(nxt.1);
        let loc: Vec<Value> = factors
            .iter()
            .filter(|f| !la_ngay(f, &format!("{TRUC}{STEMS}{CHI_CHUOI}")))
            .map(|f| Value::from(f.as_str()))
            .collect();
        days.push(json!({
            "date": ngay_iso, "weekday": row["weekday"], "lunar": lunar,
            "ganzhi": {"day": gz(&day_gz), "month": {"han": pil.month.han, "vi": pil.month.vi},
                       "year": {"han": pil.year.han, "vi": pil.year.vi}},
            "nap_am": {"han": nap["han"], "vi": nap["vi"], "element": nap["element"]},
            "month_branch": mb,
            "truc": truc.map_or(Value::Null, |t| json!({"han": t.to_string(), "vi": v::chu(t)})),
            "than": {"han": than, "vi": v::read(than), "hoang_dao": x::hoang_dao_tot(than)},
            "term": term,
            "tiet": {"current": {"han": cur_han, "vi": cur_vi, "since": ngay_str(cur.0)},
                     "next": {"han": nxt_han, "vi": nxt_vi, "at": ngay_str(nxt.0)}},
            "alt": alt,
            "xung": {"branch": xung, "vi": CHI_VI[chi_idx(xung)], "ages": xung_ages(&day_gz, year)},
            "tu": tu_of(d),
            "folk": x::folk_day(Some(&lunar)),
            "factors": v::read_all(&loc),
        }));
    }
    if pre1968 {
        warnings.push(Value::from(
            "LUNAR_PRE1968_UTC8: âm lịch trước năm 1968 tính theo múi giờ UTC+8, như lịch in ở Việt Nam thời đó; \
             từ 1901 khớp từng ngày với bảng của Đài thiên văn Hồng Kông",
        ));
    }
    let mut months: Vec<Value> = Vec::new();
    let mut khoa_cuoi: Option<(Value, Value, Value)> = None;
    for d in &days {
        let l = &d["lunar"];
        let khoa = (l["year"].clone(), l["month"].clone(), l["is_leap"].clone());
        if khoa_cuoi.as_ref() != Some(&khoa) {
            months.push(json!({"month": khoa.1, "is_leap": khoa.2, "year": khoa.0,
                               "year_vi": l["year_vi"], "from": d["date"]}));
            khoa_cuoi = Some(khoa);
        }
    }
    let terms_out: Vec<Value> = days
        .iter()
        .filter(|d| !d["term"].is_null())
        .map(|d| {
            json!({"han": d["term"]["han"], "vi": d["term"]["vi"], "date": d["date"],
                   "time": d["term"]["time"], "is_jie": d["term"]["is_jie"]})
        })
        .collect();
    let engine = match tn.get("ruleset").and_then(|r| r.get("engine_profile")) {
        Some(e) => py_str(e),
        None => String::new(),
    };
    Ok(json!({
        "ok": true, "schema": SCHEMA, "year": year, "month": month, "utc_offset": UTC_OFFSET,
        "range": [iso(first), iso(last)], "limits": {"min_year": MIN_YEAR, "max_year": MAX_YEAR},
        "days": days, "lunar_months": months,
        "terms": terms_out,
        "hoang_dao": x::hoang_dao_all(),
        "ruleset": {
            "calendar": format!("{}; âm lịch {}", khk_lich::PROFILE_ID,
                                if pre1968 { am_lich::PRE1968_PROFILE_ID } else { am_lich::PROFILE_ID }),
            "ganzhi": "can chi năm đổi ở Lập Xuân, tháng đổi ở 12 tiết, xét lúc 12:00 của ngày (như engine Trạch Nhật)",
            "day_factors": format!("{engine} (trực, thần sát trong ngày)"),
            "nap_am": bo_sung::PROFILE_ID,
            "hoang_dao": source(),
            "truc": "欽定協紀辨方書 卷四 建除十二神: 每月交節則疊兩值日其法從月建上起建 … 如正月建寅則寅日起建順行十二辰",
            "jie_day": "ngày giao tiết: nguyệt kiến xét lúc 12:00 (engine); nếu tiết rơi sau 12:00 thì 'alt' ghi trực và \
                        thần ngày theo tháng mới, như lịch in tính cả ngày giao tiết vào tháng mới",
            "tu": source_tu(),
            "xung": source_xung(year),
            "folk": "Tam Nương ngày âm 3·7·13·18·22·27; Nguyệt Kỵ ngày âm 5·14·23 (tục dân gian Việt)",
        },
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": false, "personal_data": false,
                       "folk_rule_type": "FOLK_CUSTOM",
                       "note": "Chỉ an theo sách cho từng ngày, không chọn ngày cho việc nào."},
        "warnings": warnings,
    }))
}

/// Một mục của bộ nhớ: ((năm, tháng), kết quả).
type MucThang = ((i64, i64), Arc<Value>);

/// Bộ nhớ kết quả theo (năm, tháng), như `_cache` của bản Python (bỏ mục cũ nhất khi đầy).
#[derive(Debug, Default)]
pub(crate) struct BoNho {
    muc: Mutex<Vec<MucThang>>,
}

impl BoNho {
    fn lay(&self, khoa: (i64, i64)) -> Option<Arc<Value>> {
        let muc = self.muc.lock().unwrap_or_else(PoisonError::into_inner);
        muc.iter()
            .find(|(k, _)| *k == khoa)
            .map(|(_, v)| Arc::clone(v))
    }

    fn dat(&self, khoa: (i64, i64), v: Arc<Value>) {
        let mut muc = self.muc.lock().unwrap_or_else(PoisonError::into_inner);
        if muc.iter().any(|(k, _)| *k == khoa) {
            return;
        }
        if muc.len() >= CACHE_MAX {
            muc.remove(0);
        }
        muc.push((khoa, v));
    }
}

/// Lịch một tháng (dùng chung với `lich_ngay`).
///
/// # Errors
///
/// Như `_build` của bản Python.
pub(crate) fn thang(year: i64, month: i64, run: Chay, nho: &BoNho) -> Result<Arc<Value>, Loi> {
    if let Some(v) = nho.lay((year, month)) {
        return Ok(v);
    }
    let v = Arc::new(lap(year, month, run)?);
    nho.dat((year, month), Arc::clone(&v));
    Ok(v)
}

/// `build(payload, run)` của `lich_thang.py`.
///
/// # Errors
///
/// `INPUT_NOT_OBJECT` (400), `YEAR_INVALID`, `MONTH_INVALID` (422) và lỗi của Trạch Nhật.
pub(crate) fn build(payload: &Value, run: Chay, nho: &BoNho) -> Result<Value, Loi> {
    let Value::Object(p) = payload else {
        return Err(super::khong_phai_object().into());
    };
    let year = so_nguyen(p, "year", MIN_YEAR, MAX_YEAR)?;
    let month = so_nguyen(p, "month", 1, 12)?;
    thang(year, month, run, nho).map(|v| (*v).clone())
}
