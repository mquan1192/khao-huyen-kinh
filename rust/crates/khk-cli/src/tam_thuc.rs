//! `khk tam-thuc`: cùng hợp đồng với `skills/khk-tam-thuc/scripts/tam_thuc_cli.py`.
//!
//! Bản Python tự gói mọi lỗi (kể cả JSON hỏng, gốc không phải object) thành
//! `{"ok": false, "schema", "error", "ask_user"}`, nên môn này nhận nguyên văn đầu vào.

use khk_lich::thoi_gian::{Moc, US_PER_DAY, micro_cua_gio, ngay_cua, so_ngay};
use khk_lich::{LateZiRule, SolarTerm, all_terms, four_pillars, ganzhi, py_float, to_utc};
use khk_tam_thuc::ky_mon::{self, ROUTER_PROFILE, Route};
use khk_tam_thuc::ky_mon_cuc::{Block, ZHIRUN_MIN_DAYS, block_for};
use khk_tam_thuc::thai_at::{self, YearChart};
use khk_tam_thuc::that_chinh::{self, LuojiProfile};
use serde_json::{Map, Value, json};

use crate::py;

const SCHEMA: &str = "KHK_TAM_THUC_CLI_V1";

/// Cách bản Python kết thúc một yêu cầu không thành.
#[derive(Debug)]
enum Loi {
    /// `TamThucError`: mã, lời, câu hỏi lại.
    TamThuc {
        code: &'static str,
        message: String,
        ask_user: &'static [&'static str],
    },
    /// `ValueError` thoát khỏi `run()`: `main()` báo `INVALID_INPUT`.
    InvalidInput(String),
    /// Python sập (`TypeError`, `OverflowError`…): Rust báo `INPUT_INVALID`.
    Sap(String),
}

fn loi(code: &'static str, message: impl Into<String>) -> Loi {
    Loi::TamThuc {
        code,
        message: message.into(),
        ask_user: &[],
    }
}

fn hoi(code: &'static str, message: &str, ask_user: &'static [&'static str]) -> Loi {
    Loi::TamThuc {
        code,
        message: message.into(),
        ask_user,
    }
}

fn sap(message: &str) -> Loi {
    Loi::Sap(message.into())
}

fn that_bai(code: &str, message: &str, ask_user: &[&str]) -> Value {
    json!({"ok": false, "schema": SCHEMA, "error": {"code": code, "message": message}, "ask_user": ask_user})
}

/// Chạy một yêu cầu từ nguyên văn JSON (hoặc lỗi đọc tệp), trả JSON như bản Python.
pub(crate) fn chay(dau_vao: Result<&str, String>) -> Value {
    let text = match dau_vao {
        Ok(s) => s,
        Err(e) => return that_bai("INVALID_INPUT", &e, &[]),
    };
    let raw = match serde_json::from_str::<Value>(text) {
        Ok(v) => v,
        // KHAC_BIET.md mục 1: NaN, Infinity không phải JSON chuẩn.
        Err(e) if co_hang_so_la(text) => return that_bai("INPUT_INVALID", &e.to_string(), &[]),
        Err(e) => return that_bai("INVALID_INPUT", &e.to_string(), &[]),
    };
    match run(&raw) {
        Ok(Value::Object(body)) => {
            let mut out = Map::new();
            out.insert("ok".into(), Value::Bool(true));
            out.insert("schema".into(), SCHEMA.into());
            out.extend(body);
            out.insert(
                "boundaries".into(),
                json!({"rule_type": "TRADITIONAL_RULE", "auto_verdict": false,
                       "predictive_claim": false, "empirical_claim": false}),
            );
            Value::Object(out)
        }
        Ok(_) => that_bai("INPUT_INVALID", "kết quả không phải object", &[]),
        Err(Loi::TamThuc {
            code,
            message,
            ask_user,
        }) => that_bai(code, &message, ask_user),
        Err(Loi::InvalidInput(m)) => that_bai("INVALID_INPUT", &m, &[]),
        Err(Loi::Sap(m)) => that_bai("INPUT_INVALID", &m, &[]),
    }
}

/// Dòng chỉ hỏng vì có `NaN`, `Infinity`, `-Infinity` ngoài chuỗi (Python nhận, JSON chuẩn không nhận).
fn co_hang_so_la(s: &str) -> bool {
    let mut out = String::with_capacity(s.len());
    let mut co = false;
    let mut trong_chuoi = false;
    let mut thoat = false;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let c = rest.chars().next().unwrap_or(' ');
        if trong_chuoi {
            if thoat {
                thoat = false;
            } else if c == '\\' {
                thoat = true;
            } else if c == '"' {
                trong_chuoi = false;
            }
        } else if c == '"' {
            trong_chuoi = true;
        } else if let Some(t) = ["-Infinity", "Infinity", "NaN"]
            .iter()
            .find(|t| rest.starts_with(**t))
        {
            out.push_str("null");
            i += t.len();
            co = true;
            continue;
        }
        out.push(c);
        i += c.len_utf8();
    }
    co && serde_json::from_str::<Value>(&out).is_ok()
}

fn run(raw: &Value) -> Result<Value, Loi> {
    let system = raw.as_object().and_then(|o| o.get("system"));
    if let Some(Value::Array(_) | Value::Object(_)) = system {
        return Err(sap("system không băm được (unhashable)"));
    }
    let Some(obj) = raw.as_object() else {
        return Err(system_required());
    };
    match system.and_then(Value::as_str) {
        Some("qimen") => qimen(obj),
        Some("taiyi") => taiyi(obj),
        Some("qizheng") => qizheng(obj),
        _ => Err(system_required()),
    }
}

fn system_required() -> Loi {
    hoi(
        "SYSTEM_REQUIRED",
        "system là qimen, taiyi hoặc qizheng",
        &["Anh/chị muốn xem Kỳ Môn, Thái Ất hay Thất Chính?"],
    )
}

/// `bool(x)` của Python; khóa vắng coi như `None`.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

/// `str(x)` rồi `strptime(..., "%Y-%m-%d %H:%M")`: chỉ chuỗi mới có thể khớp.
fn doc_thoi_diem(t: &Value) -> Option<Moc> {
    let s = t.as_str()?;
    let n = py::strptime_ngay_gio(s)?;
    Moc::tu_ngay_gio(n.nam, n.thang, n.ngay, n.gio, n.phut, 0)
}

fn ngay_iso(day: i64) -> String {
    let n = ngay_cua(day);
    format!("{:04}-{:02}-{:02}", n.nam, n.thang, n.ngay)
}

/// Mốc nằm trong khoảng `datetime` của Python (năm 1 tới 9999); ngoài đó Python báo `OverflowError`.
fn trong_datetime(m: Moc) -> bool {
    let dau = so_ngay(1, 1, 1) * US_PER_DAY;
    let cuoi = so_ngay(10_000, 1, 1) * US_PER_DAY;
    (dau..cuoi).contains(&m.micro())
}

/// `str()` của một số trong JSON (số nguyên giữ dạng nguyên, số thực như `repr`).
fn py_str_so(v: &Value) -> String {
    match v {
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) if n.is_f64() => py_float(n.as_f64().unwrap_or(f64::NAN)),
        other => other.to_string(),
    }
}

// --------------------------------------------------------------------------- Kỳ Môn

const LATE_ZI_ASK: &[&str] =
    &["Giờ từ 23:00 tới 23:59: tính sang ngày hôm sau (next_day) hay giữ ngày cũ (same_day)?"];
const UTC_OFFSET_ASK: &[&str] = &["Ở múi giờ nào (UTC+7, UTC+8…)?"];

fn palace_han(p: u8) -> &'static str {
    ["", "坎", "坤", "震", "巽", "中", "乾", "兌", "艮", "離"][usize::from(p)]
}

fn palace_vi(p: u8) -> &'static str {
    [
        "", "Khảm 1", "Khôn 2", "Chấn 3", "Tốn 4", "Trung 5", "Càn 6", "Đoài 7", "Cấn 8", "Ly 9",
    ][usize::from(p)]
}

fn arrangement(profile: &str) -> &'static str {
    if profile == "CHAOJIE" {
        "CHAOJIE (超神接氣置閏)"
    } else {
        "CHAIBU (拆補)"
    }
}

/// Tên Hán và Việt của tiết (qua `to_dict` của khk-lich).
fn ten_tiet(t: SolarTerm) -> (&'static str, &'static str) {
    t.to_dict(0.0).map_or(("", ""), |d| (d.han, d.vi))
}

fn current_term(utc: Moc) -> Result<SolarTerm, Loi> {
    let terms = all_terms();
    let i = terms.partition_point(|t| t.utc <= utc);
    if i == 0 {
        return Err(loi("YEAR_OUT_OF_RANGE", "ngoài bảng tiết khí"));
    }
    Ok(terms[i - 1])
}

/// Múi giờ đọc từ JSON cho Kỳ Môn: Python truyền thẳng giá trị thô vào `khk_lich.to_utc`.
fn offset_ky_mon(raw: &Map<String, Value>) -> Result<Option<(f64, Value)>, Loi> {
    match raw.get("utc_offset") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some((if *b { 1.0 } else { 0.0 }, Value::Bool(*b)))),
        Some(Value::Number(n)) => Ok(Some((
            n.as_f64().unwrap_or(f64::NAN),
            Value::Number(n.clone()),
        ))),
        Some(_) => Err(sap(
            "'<=' not supported between instances of 'int' and 'str'",
        )),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "đi theo đúng thứ tự của hàm qimen() bản Python"
)]
fn qimen(raw: &Map<String, Value>) -> Result<Value, Loi> {
    let t = raw.get("time");
    if !truthy(t) {
        return Err(hoi(
            "TIME_REQUIRED",
            "cần thời điểm lập cục",
            &["Anh/chị muốn lập cục Kỳ Môn cho thời điểm nào (ngày giờ dương lịch, giờ đồng hồ)?"],
        ));
    }
    let time_invalid = || loi("TIME_INVALID", "time phải dạng YYYY-MM-DD HH:MM");
    let local = t.and_then(doc_thoi_diem).ok_or_else(time_invalid)?;
    let off_raw = offset_ky_mon(raw)?;
    if let Some((o, _)) = off_raw
        && (-12.0..=14.0).contains(&o)
        && !micro_cua_gio(o).is_some_and(|us| trong_datetime(local.cong_micro(-us)))
    {
        return Err(sap("date value out of range"));
    }
    let late = raw
        .get("late_zi_rule")
        .and_then(Value::as_str)
        .and_then(LateZiRule::parse);
    let fp = match four_pillars(local, off_raw.as_ref().map(|x| x.0), late) {
        Ok(fp) => fp,
        Err(e) => {
            let ask = match e.code {
                "LATE_ZI_RULE_REQUIRED" => LATE_ZI_ASK,
                "UTC_OFFSET_REQUIRED" => UTC_OFFSET_ASK,
                _ => &[],
            };
            let message = match (&off_raw, e.code) {
                (Some((_, v)), "UTC_OFFSET_INVALID") => {
                    format!("UTC_OFFSET_INVALID: {}", py_str_so(v))
                }
                _ => e.to_string(),
            };
            return Err(Loi::TamThuc {
                code: e.code,
                message,
                ask_user: ask,
            });
        }
    };
    let profile = match raw.get("profile") {
        None => "CHAOJIE",
        Some(Value::String(s)) if s == "CHAOJIE" || s == "CHAIBU" => s.as_str(),
        Some(Value::Array(_) | Value::Object(_)) => return Err(sap("unhashable type")),
        Some(_) => {
            return Err(loi(
                "PROFILE_BLOCKED",
                "profile chỉ nhận CHAOJIE (siêu thần tiếp khí đặt nhuận, 超神接氣置閏) hoặc CHAIBU (sách bổ, 拆補)",
            ));
        }
    };
    let min_days = match raw.get("zhirun_min_days") {
        None => Some(ZHIRUN_MIN_DAYS),
        Some(Value::Number(n)) => n.as_i64().filter(|d| (8..=10).contains(d)),
        Some(_) => None,
    }
    .ok_or_else(|| {
        loi(
            "ZHIRUN_MIN_DAYS_INVALID",
            "zhirun_min_days phải là số nguyên 8, 9 hoặc 10",
        )
    })?;

    let (offset, offset_json) = off_raw.unwrap_or((khk_lich::DEFAULT_UTC_OFFSET, json!(7.0)));
    let (utc, _) = to_utc(local, Some(offset)).map_err(|e| loi(e.code, e.to_string()))?;
    let offset_us = micro_cua_gio(offset).unwrap_or(0);
    let term = current_term(utc)?;

    // Phù đầu: ngày Giáp hoặc Kỷ gần nhất (kể cả hôm nay) theo trụ ngày đã dùng.
    let day_idx = fp.pillars.day.index60;
    let back = day_idx % 5;
    let futou = ganzhi(day_idx - back);
    let civil = so_ngay(local.ngay().nam, local.ngay().thang, local.ngay().ngay);
    let next_day =
        local.gio() == 23 && raw.get("late_zi_rule").and_then(Value::as_str) == Some("next_day");
    let day_civil = if next_day { civil + 1 } else { civil };
    let back_i = i64::try_from(back).unwrap_or(0);
    let futou_date = day_civil - back_i;
    let futou_utc = futou_date * US_PER_DAY - offset_us;

    let terms = all_terms();
    let block = match block_for(day_civil, terms, offset_us, min_days) {
        Ok(b) => Some(b),
        Err(_) if profile == "CHAOJIE" => {
            return Err(loi("YEAR_OUT_OF_RANGE", "ngoài bảng khối siêu tiếp"));
        }
        Err(_) => None,
    };
    let route = |tm: SolarTerm| -> Result<Route, Loi> {
        ky_mon::route(tm.longitude, tm.utc.micro(), futou_utc, futou.branch).ok_or_else(|| {
            loi(
                "QIMEN_GATE_BLOCKED",
                "engine chặn: BLOCKED_INVALID_TERM_OR_FUTOU",
            )
        })
    };
    let chaibu = route(term)?;
    let chaojie = match block {
        Some(b) => {
            let r = route(b.term)?;
            if r.yuan != b.yuan {
                return Err(loi(
                    "QIMEN_YUAN_MISMATCH",
                    "nguyên theo khối 15 ngày không khớp chi của phù đầu",
                ));
            }
            Some(r)
        }
        None => None,
    };
    // Ngưỡng đặt nhuận 8, 9, 10 ngày chỉ đáng nhắc khi chúng cho tiết khác nhau ở đúng ngày này.
    let mut threshold_matters = false;
    if let (Some(b), "CHAOJIE") = (block, profile) {
        for md in [8, 9, 10] {
            if md == min_days {
                continue;
            }
            let khac = block_for(day_civil, terms, offset_us, md)
                .map_err(|_| Loi::InvalidInput("ngoài phạm vi bảng khối siêu tiếp".into()))?;
            if khac.term.longitude != b.term.longitude {
                threshold_matters = true;
            }
        }
    }

    let (r, used_term, relation, basis, other_key) = if profile == "CHAOJIE" {
        let b: Block =
            block.ok_or_else(|| loi("YEAR_OUT_OF_RANGE", "ngoài bảng khối siêu tiếp"))?;
        let r = chaojie.ok_or_else(|| loi("YEAR_OUT_OF_RANGE", "ngoài bảng khối siêu tiếp"))?;
        let basis = format!("tiết {}, {}", ten_tiet(b.term).1, b.kind.short_vi());
        (r, b.term, b.kind, basis, "CHAIBU")
    } else {
        let basis = format!("tiết {}", ten_tiet(term).1);
        (chaibu, term, chaibu.relation, basis, "CHAOJIE")
    };
    let other_route = if other_key == "CHAIBU" {
        Some(chaibu)
    } else {
        chaojie
    };
    let other = match (other_route, block) {
        (Some(o), _) if other_key == "CHAIBU" => Some((o, term)),
        (Some(o), Some(b)) => Some((o, b.term)),
        _ => None,
    };
    let other_json = other.map(|(o, o_term)| {
        let (han, vi) = ten_tiet(o_term);
        let same = (o.dun, o.ju) == (r.dun, r.ju);
        (
            json!({
                "profile": other_key, "arrangement": arrangement(other_key), "dun": o.dun.as_str(),
                "yuan": o.yuan.as_str(), "ju": o.ju, "solar_term": {"han": han, "vi": vi},
                "summary_vi": format!("{} {} cục, {} (tiết {vi})", o.dun.vi(), o.ju, o.yuan.vi()),
                "same_ju": same,
            }),
            same,
            format!("{} {} cục, {} (tiết {vi})", o.dun.vi(), o.ju, o.yuan.vi()),
        )
    });

    let plate = ky_mon::earth_plate(r.dun, r.ju);
    let pl = ky_mon::plates(r.dun, fp.pillars.hour.index60, &plate);
    let td = |t: SolarTerm| t.to_dict(offset).map_err(|e| loi(e.code, e.to_string()));
    let used = td(used_term)?;
    let cur = td(term)?;
    let ju_block = match (profile, block) {
        ("CHAOJIE", Some(b)) => json!({
            "start": ngay_iso(b.block_start), "kind": b.kind.han(), "kind_vi": b.kind.kind_vi(),
            "lead_days": b.lead_days, "zhirun_min_days": min_days,
        }),
        _ => Value::Null,
    };
    let earth_plate: Vec<Value> = (1..=9_u8)
        .map(|p| {
            json!({"palace": p, "palace_han": palace_han(p), "palace_vi": palace_vi(p),
                   "stem": plate[usize::from(p)]})
        })
        .collect();
    let palaces: Vec<Value> = pl
        .palaces
        .iter()
        .map(|x| {
            let mut v = serde_json::to_value(x).unwrap_or(Value::Null);
            if let Value::Object(m) = &mut v {
                m.insert("palace_han".into(), palace_han(x.palace).into());
                m.insert("palace_vi".into(), palace_vi(x.palace).into());
                if let Some(o) = &x.outer {
                    let stars_vi: Vec<&str> = o.stars.iter().map(|s| ky_mon::star_vi(s)).collect();
                    m.insert("stars_vi".into(), json!(stars_vi));
                    m.insert("door_vi".into(), ky_mon::door_vi(o.door).into());
                    m.insert("spirit_vi".into(), ky_mon::spirit_vi(o.spirit).into());
                }
            }
            v
        })
        .collect();

    let mut warnings: Vec<String> = vec![
        "QIMEN_ZHUANPAN: thiên bàn, sao, cửa, thần xếp theo phép chuyển bàn (轉盤) của 煙波釣叟歌 và ví dụ trong 遁甲演義; \
         cung 5 gửi Khôn 2. Phái 飛盤 hay 陰盤 sẽ ra bàn khác"
            .into(),
        "SPIRITS_CONVENTION: ba tên 螣蛇 白虎 玄武 (Đằng Xà, Bạch Hổ, Huyền Vũ) lấy theo 欽定協紀辨方書 卷35 và 遁甲演義 卷3; \
         sách khác gọi vị thứ năm, thứ sáu là 勾陳 朱雀 (奇門遁甲統宗; 協紀 ghi là 一説)"
            .into(),
        "PATTERNS_NAMED_ONLY: chỉ gọi tên cách theo 煙波釣叟歌 (can trên can), không nói tốt xấu".into(),
        if profile == "CHAOJIE" {
            "CHAOJIE_ARRANGEMENT: cục tính theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) trong 遁甲演義 卷一: cứ 15 ngày dùng trọn \
             một tiết khí, tính từ ngày Giáp Tý, Kỷ Mão, Giáp Ngọ hoặc Kỷ Dậu; chỉ lặp lại tiết ở Mang Chủng và Đại Tuyết"
                .into()
        } else {
            "CHAIBU_ARRANGEMENT: cục tính theo phép sách bổ (拆補): lấy tiết khí đang hành, còn nguyên thì theo ngày Giáp hoặc Kỷ gần nhất"
                .into()
        },
    ];
    if let Some((_, false, summary)) = &other_json {
        let phep = if other_key == "CHAIBU" {
            "sách bổ (拆補)"
        } else {
            "siêu thần, tiếp khí, đặt nhuận (超神接氣置閏)"
        };
        warnings.push(format!(
            "ARRANGEMENT_VARIANT: tính theo phép {phep} thì giờ này là {summary}, khác với cục ở trên"
        ));
    }
    if threshold_matters {
        warnings.push(
            "ZHIRUN_THRESHOLD: ngày này nằm trong đoạn mà cách đếm ngày đặt nhuận làm đổi kết quả. KHK đặt nhuận khi Mang Chủng hoặc Đại Tuyết \
             tới sau ngày mở khối từ 8 ngày, theo ví dụ năm 丙戌 trong 遁甲演義; đếm 9 hoặc 10 ngày thì ra tiết khác"
                .into(),
        );
    }

    let d = r.dun;
    Ok(json!({
        "system": "qimen", "profile": ROUTER_PROFILE, "arrangement_profile": profile,
        "arrangement": arrangement(profile),
        "time": {"local": fp.input.local, "utc_offset": offset_json, "hour_ganzhi": fp.pillars.hour.han,
                 "day_ganzhi": fp.pillars.day.han, "month_ganzhi": fp.pillars.month.han,
                 "year_ganzhi": fp.pillars.year.han},
        "solar_term": {"han": used.han, "vi": used.vi, "local": used.local},
        "solar_term_current": {"han": cur.han, "vi": cur.vi, "local": cur.local},
        "futou": {"ganzhi": futou.han, "date": ngay_iso(futou_date), "relation": relation.han()},
        "ju_block": ju_block,
        "other_arrangement": other_json.map_or(Value::Null, |x| x.0),
        "zhirun_threshold_matters": threshold_matters,
        "dun": d.as_str(), "dun_vi": d.vi(), "yuan": r.yuan.as_str(), "yuan_vi": r.yuan.vi(), "ju": r.ju,
        "summary_vi": format!("{} {} cục, {} ({basis})", d.vi(), r.ju, r.yuan.vi()),
        "earth_plate": earth_plate,
        "xun": pl.xun, "xun_yi": pl.xun_yi, "zhifu": pl.zhifu, "zhishi": pl.zhishi,
        "palaces": palaces,
        "three_dun": pl.three_dun, "star_fuyin": pl.star_fuyin, "star_fanyin": pl.star_fanyin,
        "not_computed": {"geju_verdicts": "NOT_IMPLEMENTED", "yinpan_feigong_variants": "NOT_IMPLEMENTED"},
        "warnings": warnings,
    }))
}

// --------------------------------------------------------------------------- Thái Ất

/// Số nguyên của Python đọc từ JSON (không nhận `bool`, không nhận số thực).
fn so_nguyen(v: &Value) -> Option<i128> {
    let Value::Number(n) = v else { return None };
    n.as_i64()
        .map(i128::from)
        .or_else(|| n.as_u64().map(i128::from))
}

/// Số nguyên có dấu phẩy ngăn hàng nghìn (`f"{x:,}"`).
fn phay_nghin(x: i128) -> String {
    let s = x.unsigned_abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 1);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if x < 0 { format!("-{out}") } else { out }
}

fn so_json(x: i128) -> Result<Value, Loi> {
    if let Ok(i) = i64::try_from(x) {
        Ok(json!(i))
    } else if let Ok(u) = u64::try_from(x) {
        Ok(json!(u))
    } else {
        Err(sap("số nguyên quá lớn cho JSON"))
    }
}

fn taiyi(raw: &Map<String, Value>) -> Result<Value, Loi> {
    let year = raw.get("year").filter(|v| !v.is_null());
    let acc = raw.get("accumulated_years").filter(|v| !v.is_null());
    let (c, source): (YearChart, &str) = match (year, acc) {
        (None, None) => {
            return Err(hoi(
                "YEAR_REQUIRED",
                "Thái Ất 歲計 cần năm cần xem",
                &["Anh/chị muốn xem Thái Ất cho năm nào (năm can chi, tính từ Lập Xuân)?"],
            ));
        }
        (Some(y), _) => {
            let y = so_nguyen(y).ok_or_else(|| loi("YEAR_INVALID", "year phải là số nguyên"))?;
            let c = thai_at::year_chart(y).map_err(|e| loi(e.code, e.message))?;
            (c, "JINJING_EPOCH_724")
        }
        (None, Some(a)) => {
            let a = so_nguyen(a).filter(|a| *a > 0).ok_or_else(|| {
                loi(
                    "ACCUMULATED_YEARS_INVALID",
                    "accumulated_years phải là số nguyên dương",
                )
            })?;
            let c = thai_at::year_chart(a - thai_at::EPOCH_ACCUMULATED + thai_at::EPOCH_YEAR)
                .map_err(|e| loi(e.code, e.message))?;
            (c, "USER_DECLARED")
        }
    };
    if thai_at::engine_annual(c.accumulated_years) != Some((c.taiyi_palace, c.jishen)) {
        return Err(loi(
            "TAIYI_ENGINE_MISMATCH",
            "cung Thái Ất / Kế thần lệch với operator engine",
        ));
    }
    let gv = |g: &str| json!({"han": g, "vi": thai_at::god_vi(g)});
    let pv =
        |n: u8| json!({"palace": n, "han": thai_at::palace_han(n), "vi": thai_at::palace_vi(n)});
    let summary = format!(
        "Năm {} ({}): tích niên {}, {} cục dương, Thái Ất ở {} năm thứ {} ({}), Văn Xương {}, Thủy Kích {}, chủ toán {}, khách toán {}",
        c.year,
        c.year_ganzhi,
        phay_nghin(c.accumulated_years),
        c.ju,
        thai_at::palace_vi(c.taiyi_palace),
        c.year_in_palace,
        thai_at::role_vi(c.role),
        thai_at::god_vi(c.tianmu),
        thai_at::god_vi(c.shiji),
        c.host_suan,
        c.guest_suan,
    );
    Ok(json!({
        "system": "taiyi", "method": "SUIJI (歲計)", "profile": thai_at::PROFILE,
        "engine_profile": thai_at::ENGINE_PROFILE,
        "year": so_json(c.year)?, "year_ganzhi": c.year_ganzhi, "accumulated_years": so_json(c.accumulated_years)?,
        "accumulated_source": source,
        "ji": so_json(c.ji)?, "year_in_palace": so_json(c.year_in_palace)?, "role": c.role,
        "role_vi": thai_at::role_vi(c.role), "hexin": c.hexin,
        "door": {"han": format!("{}門", c.door), "vi": thai_at::door_vi(c.door),
                 "year_in_door": so_json(c.year_in_door)?},
        "ju": c.ju, "dun": "YANG", "taiyi": pv(c.taiyi_palace),
        "wenchang_tianmu": gv(c.tianmu), "shiji_kemu": gv(c.shiji), "jishen": c.jishen,
        "host": {"suan": c.host_suan, "big_general": pv(c.host_generals.big),
                 "deputy_general": pv(c.host_generals.deputy)},
        "guest": {"suan": c.guest_suan, "big_general": pv(c.guest_generals.big),
                  "deputy_general": pv(c.guest_generals.deputy)},
        "relations": c.relations,
        "summary_vi": summary,
        "not_computed": {"po_ji_direction": "AMBIGUOUS_IN_SOURCE", "monthly_daily_hourly_ji": "NOT_IMPLEMENTED"},
        "warnings": [
            "TAIYI_EPOCH_JINJING: tích niên (số năm cộng dồn) theo Thái Ất Kim Kính Thức Kinh (太乙金鏡式經) quyển 1: 1.937.281 năm tính tới năm 724 (năm Khai Nguyên thứ 12 đời Đường, Giáp Tý). \
             Sách khác, như Thái Ất Thống Tông Bảo Giám (太乙統宗寶鑑), dùng gốc khác nên ra cục khác",
            "TAIYI_YEAR_BOUNDARY: năm tính theo can chi Thái Tuế; ngày nằm giữa Đông chí và Lập Xuân thì cần xác nhận thuộc năm nào",
            "GENERALS_RULE: cách tính Tham tướng 參將 (lấy Đại tướng 大將 nhân 3, giữ hàng đơn vị) và cách đổi toán 算 20, 30, 40 thành cung 2, 3, 4 là suy ra từ ví dụ trong sách; sách không viết thành công thức",
            "PO_JI_NOT_COMPUTED: Bách 迫 và Kích 擊 (xét thần đứng liền trước, liền sau) chưa tính, vì sách không nói rõ chiều nào là 'trước' trên vòng 16 thần",
            "TAIYI_SCALE: Thái Ất là phép xem việc lớn theo năm (vận nước); sách không dùng cho việc riêng hằng ngày",
        ],
    }))
}

// --------------------------------------------------------------------------- Thất Chính

fn qizheng(raw: &Map<String, Value>) -> Result<Value, Loi> {
    let t = raw.get("time");
    if !truthy(t) {
        return Err(hoi(
            "TIME_REQUIRED",
            "cần thời điểm",
            &[
                "Anh/chị muốn xem vị trí Thất Chính Tứ Dư lúc nào (ngày giờ dương lịch, giờ đồng hồ)?",
            ],
        ));
    }
    let prof_raw = raw.get("luoji_profile");
    let mac_dinh = !truthy(prof_raw);
    let prof = if mac_dinh {
        LuojiProfile::TangSongMing
    } else {
        match prof_raw {
            Some(Value::Array(_) | Value::Object(_)) => return Err(sap("unhashable type")),
            Some(Value::String(s)) => LuojiProfile::parse(s),
            _ => None,
        }
        .ok_or_else(|| {
            loi(
                "LUOJI_PROFILE_INVALID",
                "luoji_profile là TANG_SONG_MING hoặc QING_SHIXIAN",
            )
        })?
    };
    let time_invalid = || loi("TIME_INVALID", "time phải dạng YYYY-MM-DD HH:MM");
    let local = t.and_then(doc_thoi_diem).ok_or_else(time_invalid)?;
    let offset_json = match raw.get("utc_offset") {
        None | Some(Value::Null) => {
            if local.ngay().nam < 1976 {
                return Err(hoi(
                    "UTC_OFFSET_REQUIRED",
                    "trước 1976 cần khai múi giờ",
                    UTC_OFFSET_ASK,
                ));
            }
            json!(7)
        }
        Some(v) => v.clone(),
    };
    // float(offset): chuỗi đọc như float() của Python; list, dict làm Python sập (TypeError).
    let h = match &offset_json {
        Value::Array(_) | Value::Object(_) => {
            return Err(sap("float() argument must be a string or a real number"));
        }
        v => py::float(v).map_err(|_| time_invalid())?,
    };
    // timedelta(hours=h): NaN là ValueError, vô cực hoặc quá lớn là OverflowError; timezone() cần |h| < 24.
    if h.is_nan() {
        return Err(time_invalid());
    }
    if !h.is_finite() || h / 24.0 >= 1_000_000_000.0 || h / 24.0 < -999_999_999.0 {
        return Err(sap("timedelta overflow"));
    }
    let offset_us = micro_cua_gio(h)
        .filter(|us| us.abs() < US_PER_DAY)
        .ok_or_else(time_invalid)?;
    let utc = local.cong_micro(-offset_us);
    if !trong_datetime(utc) {
        return Err(sap("date value out of range"));
    }
    let c = that_chinh::chart(local, offset_us, prof).map_err(|e| loi(e.code, e.message))?;
    let utc_s = format!("{}Z", utc.ngay_gio_phut().replacen(' ', "T", 1));
    let mut out = json!({
        "system": "qizheng",
        "time": {"local": local.ngay_gio_phut(), "utc_offset": offset_json, "utc": utc_s},
        "frame": {"zodiac": "TROPICAL_APPARENT_ECLIPTIC_OF_DATE", "ci_profile": "TROPICAL_XINGJI_FROM_WINTER_SOLSTICE",
                  "cung_sach_profile": "SIDEREAL_SHOUSHI_HUANGDAO_XIUDU_1281_PRECESSED",
                  "mansion_profile": "MING_QING_JUXING_ECLIPTIC_LONGITUDE_OF_DATE", "ephemeris": "JPL_DE440S_DAILY_TABLE",
                  "nodes_apogee": "MEEUS_MEAN"},
        "engine_state": "BLOCKED_BY_EPOCH_CALENDAR_PROFILE",
        "not_computed": {"ziqi": "BLOCKED_NO_VERIFIED_EPOCH", "ming_gong_houses": "NOT_IN_LOADED_SOURCE",
                         "readings": "NOT_IMPLEMENTED"},
        "warnings": [
            "CUNG_SACH: cung theo sách (cung_sach) tính theo độ của hai mươi tám tú như 張果星宗, 星學大成, 星命總括 chép (số gốc là bảng \
             Thụ Thời lịch trong 元史 卷五十四), ranh gắn với sao nên nay lệch khoảng 14° so với cách chia đều mười hai thứ từ Đông chí (ci); \
             sao sát ranh dưới 0,8° (near_boundary) thì các sách chép tròn độ có thể xếp sang cung bên cạnh",
            "QIZHENG_PROFILE_SPECIFIC: đây là một hệ tọa độ cụ thể do KHK chọn (ghi ở mục frame), không phải 'Thất Chính truyền thống' nói chung; \
             phần luận của Thất Chính thì KHK vẫn chưa mở",
            format!("LUOJI_PROFILE: {}{}. 羅睺/計都 (La Hầu, Kế Đô) có hai cách gọi ngược nhau; \
                     KHK mặc định theo cách gọi Tống–Minh vì sách luận Thất Chính dùng cách này; cách gọi đời Thanh (QING_SHIXIAN) đổi chỗ hai tên",
                    prof.as_str(), if mac_dinh { " (mặc định)" } else { "" }),
            "ZIQI_BLOCKED: 紫氣 (Tử Khí) chưa tính, vì chưa có điểm gốc kiểm chứng được",
            "MANSION_ORDER: theo sao mốc (距星) thời Minh–Thanh, kinh độ sao mốc của tú Sâm (參宿三) nhỏ hơn của tú Chủy (觜宿二), nên ở ngày này Sâm đứng trước Chủy; KHK xếp theo kinh độ",
            "CI_BOUNDARY: thứ Tinh Kỷ (星紀) bắt đầu ở Đông chí (cách chia 12 cung theo tiết khí, tức kiểu nhiệt đới). Hệ đời Hán đặt Đông chí ở giữa Tinh Kỷ",
            "APOGEE_MODEL: 月孛 (Nguyệt Bột) tính theo điểm Mặt Trăng xa Trái Đất nhất, lấy trung bình theo công thức Meeus; có thể lệch tới khoảng 0,13° so với mô hình khác",
        ],
    });
    if let (Value::Object(m), Ok(Value::Object(ct))) = (&mut out, serde_json::to_value(&c)) {
        m.extend(ct);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::chay;

    fn goi(v: &Value) -> Value {
        chay(Ok(&v.to_string()))
    }

    /// `test_qimen_example_li_dong_middle_yuan`.
    #[test]
    fn ky_mon_lap_dong_trung_nguyen() {
        let r = goi(&json!({"system": "qimen", "time": "2026-11-22 09:30", "profile": "CHAIBU"}));
        assert_eq!(r["ok"], true);
        assert_eq!(r["solar_term"]["han"], "立冬");
        assert_eq!(r["futou"]["ganzhi"], "己亥");
        assert_eq!(
            (r["dun"].as_str(), r["yuan"].as_str(), r["ju"].as_u64()),
            (Some("YIN"), Some("MIDDLE"), Some(9))
        );
        let cung9 = &r["earth_plate"][8];
        assert_eq!(
            (cung9["palace"].as_u64(), cung9["stem"].as_str()),
            (Some(9), Some("戊"))
        );
    }

    /// `test_qimen_fail_closed`.
    #[test]
    fn ky_mon_bao_loi() {
        let ma = |v: Value| goi(&v)["error"]["code"].as_str().map(str::to_owned);
        assert_eq!(
            ma(json!({"system": "qimen"})).as_deref(),
            Some("TIME_REQUIRED")
        );
        assert_eq!(
            ma(json!({"system": "qimen", "time": "2026-11-22 23:10"})).as_deref(),
            Some("LATE_ZI_RULE_REQUIRED")
        );
        assert_eq!(
            ma(json!({"system": "qimen", "time": "2026-11-22 09:30", "profile": "YINPAN"}))
                .as_deref(),
            Some("PROFILE_BLOCKED")
        );
        for bad in [json!(7), json!(11), json!("9"), json!(true)] {
            assert_eq!(
                ma(json!({"system": "qimen", "time": "2026-11-22 09:30", "zhirun_min_days": bad}))
                    .as_deref(),
                Some("ZHIRUN_MIN_DAYS_INVALID")
            );
        }
        assert_eq!(
            ma(json!({"system": "x"})).as_deref(),
            Some("SYSTEM_REQUIRED")
        );
        assert_eq!(chay(Ok("[]"))["error"]["code"], "SYSTEM_REQUIRED");
        assert_eq!(chay(Ok("{"))["error"]["code"], "INVALID_INPUT");
    }

    /// `test_taiyi_year_or_declared_accumulated_years`.
    #[test]
    fn thai_at_nam_hoac_tich_nien() {
        let thieu = goi(&json!({"system": "taiyi"}));
        assert_eq!(thieu["error"]["code"], "YEAR_REQUIRED");
        assert!(!thieu["ask_user"].as_array().is_none_or(Vec::is_empty));
        let a = goi(&json!({"system": "taiyi", "year": 2026}));
        let b = goi(&json!({"system": "taiyi", "accumulated_years": a["accumulated_years"]}));
        assert_eq!(a["ju"], b["ju"]);
        assert_eq!(b["accumulated_source"], "USER_DECLARED");
    }

    #[test]
    fn that_chinh_mac_dinh_tong_minh() {
        let r = goi(&json!({"system": "qizheng", "time": "2026-11-22 09:30"}));
        assert_eq!(r["luoji_profile"], "TANG_SONG_MING");
        assert_eq!(r["time"]["utc"], "2026-11-22T02:30Z");
        let truoc = goi(&json!({"system": "qizheng", "time": "1970-01-01 00:00"}));
        assert_eq!(truoc["error"]["code"], "UTC_OFFSET_REQUIRED");
    }
}
