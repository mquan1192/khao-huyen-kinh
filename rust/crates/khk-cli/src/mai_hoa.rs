//! `khk mai-hoa`: cùng hợp đồng với `skills/khk-mai-hoa/scripts/mai_hoa_cli.py`.

use khk_dich::{
    BRANCHES, Hanh, Quai, TIME_PROFILE, Vach, body_use, branch_index, hexagram, meihua_compute,
    mod1, mutual, quai_theo_so, quai_theo_vach,
};
use khk_lich::FourPillars;
use khk_lich::am_lich;
use khk_lich::thoi_gian::Moc;
use serde_json::{Map, Value, json};

use crate::dich_chung::{
    LoiDich, chay_tho, chu, chu_loi, dung, int_py, noi_dung_ghi_chu, repr_py, so_json, str_py,
    strip_py, tinh_tu_tru,
};
use crate::py;

const SCHEMA: &str = "KHK_MAI_HOA_CLI_V1";

fn quan_he_vi(r: &str) -> &'static str {
    match r {
        "比和" => "cùng hành với Thể (tỷ hòa)",
        "用生體" => "sinh cho Thể",
        "體生用" => "được Thể sinh (Thể bị hao)",
        "體克用" => "bị Thể khắc",
        _ => "khắc Thể",
    }
}

/// Mùa theo chi nguyệt kiến: (tên Hán, tên Việt, hành thịnh, hành suy).
fn mua(chi_thang: usize) -> (&'static str, &'static str, Hanh, Hanh) {
    match chi_thang {
        2 | 3 => ("春", "mùa xuân", Hanh::Moc, Hanh::Tho),
        5 | 6 => ("夏", "mùa hạ", Hanh::Hoa, Hanh::Kim),
        8 | 9 => ("秋", "mùa thu", Hanh::Kim, Hanh::Moc),
        11 | 0 => ("冬", "mùa đông", Hanh::Thuy, Hanh::Hoa),
        _ => ("四季", "tháng tứ quý", Hanh::Tho, Hanh::Thuy),
    }
}

fn thong_tin_quai(q: &Quai) -> Value {
    json!({"han": q.han, "vi": q.vi, "number": q.xiantian, "element": q.hanh.ma(),
           "element_vi": q.hanh.vi(), "image": q.image})
}

/// Số quẻ sau khi khởi: `cast` của kết quả cùng ba số dùng tiếp.
struct Cast {
    json: Map<String, Value>,
    upper: i128,
    lower: i128,
    moving_line: i128,
}

fn parse_time(raw: &Map<String, Value>) -> Result<(Moc, FourPillars), LoiDich> {
    let ct = raw.get("cast_time");
    if !dung(ct) {
        return Err(LoiDich::dich(
            "CAST_TIME_REQUIRED",
            "cần thời điểm khởi quẻ",
            &[
                "Anh/chị khởi quẻ (hoặc gặp sự việc) lúc nào: ngày giờ dương lịch, giờ đồng hồ nơi đó?",
            ],
        ));
    }
    let loi_gio = || {
        LoiDich::dich(
            "CAST_TIME_INVALID",
            "cast_time phải dạng YYYY-MM-DD HH:MM",
            &[],
        )
    };
    let n = py::strptime_ngay_gio(&str_py(ct.unwrap_or(&Value::Null))).ok_or_else(loi_gio)?;
    let local = Moc::tu_ngay_gio(n.nam, n.thang, n.ngay, n.gio, n.phut, 0).ok_or_else(loi_gio)?;
    let td = tinh_tu_tru(
        raw,
        local,
        "Giờ từ 23:00 tới 23:59: tính sang ngày hôm sau (next_day) hay giữ ngày cũ (same_day)?",
        "Ở múi giờ nào (UTC+7, UTC+8…)?",
    )?;
    Ok((local, td.tu_tru))
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => unreachable!("json! object literal"),
    }
}

/// `year_branch` chỉ số chi (1..=12) từ năm âm lịch.
fn so_chi(chi: &str) -> i128 {
    i128::try_from(branch_index(chi).expect("chi năm âm lịch hợp lệ") + 1).expect("nhỏ")
}

/// `年以子年起一數…時以子時起一數` (梅花易數).
fn time_numbers(raw: &Map<String, Value>, local: Moc) -> Result<Cast, LoiDich> {
    let ngay = if local.gio() == 23
        && raw.get("late_zi_rule").and_then(Value::as_str) == Some("next_day")
    {
        local.ngay().cong(1)
    } else {
        local.ngay()
    };
    let lu = am_lich::solar_to_lunar(
        i64::from(ngay.ngay),
        i64::from(ngay.thang),
        i64::from(ngay.nam),
    )
    .map_err(|e| LoiDich::dich("CALENDAR_OUT_OF_RANGE", e.to_string(), &[]))?;
    if lu.is_leap && !dung(raw.get("leap_month_number")) {
        return Err(LoiDich::dich(
            "LEAP_MONTH_RULE_REQUIRED",
            "ngày rơi vào tháng nhuận; 梅花易數 không nói số tháng nhuận tính thế nào",
            &[
                "Ngày này thuộc tháng nhuận. Anh/chị muốn tính số tháng theo tháng chính trước nó (vd nhuận 4 → 4) \
               hay theo tháng sau (5)? Nếu theo thầy hay phần mềm nào thì theo cách đó.",
            ],
        ));
    }
    let year_num = so_chi(lu.year_branch());
    let hour_idx = usize::try_from(local.gio().div_ceil(2) % 12).expect("nhỏ hơn 12");
    let hour_num = i128::try_from(hour_idx + 1).expect("nhỏ");
    let month = if dung(raw.get("leap_month_number")) {
        let v = raw.get("leap_month_number").unwrap_or(&Value::Null);
        int_py(v).map_err(|gia_tri| {
            if gia_tri {
                LoiDich::GiaTri(format!(
                    "invalid literal for int() with base 10: {}",
                    repr_py(v)
                ))
            } else {
                LoiDich::Sap("int() của kiểu không phải số".into())
            }
        })?
    } else {
        i128::from(lu.month)
    };
    let day = i128::from(lu.day);
    let r = meihua_compute(year_num, month, day, hour_num);
    let hour_branch = khk_dich::branch_han(hour_idx);
    Ok(Cast {
        json: obj(json!({
            "lunar": {"year": lu.year, "year_branch": lu.year_branch(), "month": lu.month, "day": lu.day,
                      "is_leap": lu.is_leap},
            "numbers": {"year": year_num, "month": so_json(month)?, "day": day, "hour": hour_num,
                        "hour_branch": hour_branch, "upper_sum": so_json(year_num + month + day)?,
                        "total": so_json(year_num + month + day + hour_num)?},
            "upper": r.upper, "lower": r.lower, "moving_line": r.moving_line, "profile": TIME_PROFILE,
        })),
        upper: r.upper,
        lower: r.lower,
        moving_line: r.moving_line,
    })
}

/// Chỉ số (đếm theo ký tự) của chuỗi con `s` trong `BRANCHES`, như `str.index`; `None` nếu không có.
fn chi_so_con(s: &str) -> Option<i128> {
    let pos = BRANCHES.find(s)?;
    i128::try_from(BRANCHES[..pos].chars().count()).ok()
}

/// Người dùng khai sẵn năm (chi), tháng, ngày âm lịch và giờ (chi).
fn declared_numbers(raw: &Map<String, Value>) -> Result<Cast, LoiDich> {
    let rong = Map::new();
    let d = match raw.get("lunar_declared") {
        Some(Value::Object(o)) => o,
        Some(v) if dung(Some(v)) => {
            return Err(LoiDich::Sap("lunar_declared không có .get".into()));
        }
        _ => &rong,
    };
    let lay = |k: &str| d.get(k).map_or(String::new(), str_py);
    let (yb, hb) = (lay("year_branch"), lay("hour_branch"));
    let so = |k: &str| d.get(k).map_or(Err(false), int_py);
    let (month, day) = match (so("month"), so("day")) {
        (Ok(m), Ok(dd)) => (m, dd),
        _ => (0, 0),
    };
    let (Some(y0), Some(h0)) = (chi_so_con(&yb), chi_so_con(&hb)) else {
        return Err(loi_khai());
    };
    if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
        return Err(loi_khai());
    }
    let (y, h) = (y0 + 1, h0 + 1);
    let r = meihua_compute(y, month, day, h);
    Ok(Cast {
        json: obj(json!({
            "lunar": {"year_branch": yb, "month": month, "day": day, "source": "USER_DECLARED"},
            "numbers": {"year": y, "month": month, "day": day, "hour": h, "hour_branch": hb,
                        "upper_sum": y + month + day, "total": y + month + day + h},
            "upper": r.upper, "lower": r.lower, "moving_line": r.moving_line, "profile": TIME_PROFILE,
        })),
        upper: r.upper,
        lower: r.lower,
        moving_line: r.moving_line,
    })
}

fn loi_khai() -> LoiDich {
    LoiDich::dich(
        "LUNAR_DECLARED_INVALID",
        "lunar_declared cần year_branch, month (1-12), day (1-30), hour_branch",
        &[],
    )
}

/// `isinstance(n, int) and n > 0` với giá trị JSON (bool cũng là int trong Python).
fn so_nguyen_duong(v: &Value) -> Option<i128> {
    let n = match v {
        Value::Bool(b) => i128::from(*b),
        Value::Number(n) => n
            .as_i64()
            .map(i128::from)
            .or_else(|| n.as_u64().map(i128::from))?,
        _ => return None,
    };
    (n > 0).then_some(n)
}

/// 物數/聲音: số thứ nhất làm quẻ trên; số thứ hai (hoặc số giờ) làm quẻ dưới; tổng chia 6 lấy hào động.
fn count_numbers(raw: &Map<String, Value>, local: Option<Moc>) -> Result<Cast, LoiDich> {
    let loi_so = || {
        LoiDich::dich(
            "NUMBERS_INVALID",
            "numbers là [a] (ghép số giờ) hoặc [a, b], số nguyên dương",
            &[
                "Anh/chị lấy số nào để khởi quẻ (đếm vật, số tiếng, số nét…)? Một số thì em ghép với giờ.",
            ],
        )
    };
    let Some(Value::Array(nums)) = raw
        .get("numbers")
        .filter(|v| v.as_array().is_some_and(|a| (1..=2).contains(&a.len())))
    else {
        return Err(loi_so());
    };
    let gia: Vec<i128> = nums
        .iter()
        .map(so_nguyen_duong)
        .collect::<Option<_>>()
        .ok_or_else(loi_so)?;
    let a = gia[0];
    let (b, b_json, basis) = if gia.len() == 2 {
        (gia[1], nums[1].clone(), "NUMBER_PAIR")
    } else {
        let Some(local) = local else {
            return Err(LoiDich::dich(
                "CAST_TIME_REQUIRED",
                "một số thì cần giờ khởi quẻ để làm quẻ dưới",
                &["Anh/chị khởi quẻ lúc mấy giờ?"],
            ));
        };
        let b = i128::from(local.gio().div_ceil(2) % 12) + 1;
        (b, json!(b), "NUMBER_PLUS_HOUR")
    };
    let (upper, lower, mv) = (mod1(a, 8), mod1(b, 8), mod1(a + b, 6));
    Ok(Cast {
        json: obj(json!({
            "numbers": {"a": nums[0], "b": b_json, "total": so_json(a + b)?, "basis": basis},
            "upper": upper, "lower": lower, "moving_line": mv,
            "profile": "MEIHUA_COUNT_NUMBER_V1 (梅花易數: 以所值之時數作下卦，併卦數時數總除取爻)",
        })),
        upper,
        lower,
        moving_line: mv,
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "một hàm dựng kết quả như `build` của bản Python"
)]
fn build(raw: &Map<String, Value>) -> Result<Value, LoiDich> {
    let question = raw.get("question").map_or(String::new(), str_py);
    let question = strip_py(&question);
    if question.is_empty() {
        return Err(LoiDich::dich(
            "QUESTION_REQUIRED",
            "cần việc muốn xem",
            &[
                "Anh/chị muốn xem việc gì? Sách dạy: 不動不占，不因事不占 — có việc, có động mới xem.",
            ],
        ));
    }
    let method = match raw.get("method") {
        Some(Value::String(s)) if s == "time" || s == "numbers" => s.as_str(),
        _ => {
            return Err(LoiDich::dich(
                "METHOD_REQUIRED",
                "method là 'time' (năm tháng ngày giờ) hoặc 'numbers' (theo số đếm)",
                &[
                    "Anh/chị muốn khởi quẻ theo thời điểm (năm tháng ngày giờ) hay theo một con số đếm được?",
                ],
            ));
        }
    };
    let declared = method == "time" && dung(raw.get("lunar_declared"));
    let (mut local, mut fp) = (None, None);
    if (method == "time" && !declared) || dung(raw.get("cast_time")) {
        let (l, f) = parse_time(raw)?;
        local = Some(l);
        fp = Some(f);
    }
    let cast = if declared {
        declared_numbers(raw)?
    } else if method == "time" {
        time_numbers(raw, local.expect("method time không khai sẵn đã có giờ"))?
    } else {
        count_numbers(raw, local)?
    };

    let upper = quai_theo_so(cast.upper).expect("số quái trên 1..=8");
    let lower = quai_theo_so(cast.lower).expect("số quái dưới 1..=8");
    let bits: Vach = [
        lower.bits[0],
        lower.bits[1],
        lower.bits[2],
        upper.bits[0],
        upper.bits[1],
        upper.bits[2],
    ];
    let mv = usize::try_from(cast.moving_line).expect("hào động 1..=6");
    let mut changed_bits = bits;
    changed_bits[mv - 1] = 1 - changed_bits[mv - 1];
    let (main, changed) = (hexagram(bits), hexagram(changed_bits));

    // 凡上下二卦無動爻者為體，有動爻者為用
    let (body, use_) = if mv <= 3 {
        (upper, lower)
    } else {
        (lower, upper)
    };
    let changed_use = if mv <= 3 {
        quai_theo_vach([changed_bits[0], changed_bits[1], changed_bits[2]])
    } else {
        quai_theo_vach([changed_bits[3], changed_bits[4], changed_bits[5]])
    };
    // 互卦以重卦去了初爻及第六爻…又云：乾坤無互，互其變卦。
    let nguon_ho = main.name == "乾爲天" || main.name == "坤爲地";
    let mb = mutual(if nguon_ho { changed_bits } else { bits });
    let mutual_lower = quai_theo_vach([mb[0], mb[1], mb[2]]);
    let mutual_upper = quai_theo_vach([mb[3], mb[4], mb[5]]);

    let rel = |other: &Quai| {
        let (r, xu_huong) = body_use(body, other);
        json!({"trigram": thong_tin_quai(other), "relation": r, "relation_vi": quan_he_vi(r),
               "engine_tendency": xu_huong})
    };
    let relations = json!({"use": rel(use_), "mutual_upper": rel(mutual_upper), "mutual_lower": rel(mutual_lower),
                           "changed": rel(changed_use)});
    let tap = [mutual_upper, mutual_lower, changed_use];
    let dem = |h: Hanh| tap.iter().filter(|t| t.hanh == h).count();
    let party = json!({"body_party": dem(body.hanh), "use_party": dem(use_.hanh)});

    let mut season = Value::Null;
    let mut qi_khong_xep = false;
    if let Some(f) = &fp {
        let chi = branch_index(f.pillars.month.branch).expect("trụ tháng có chi hợp lệ");
        let (m, m_vi, manh, suy) = mua(chi);
        let qi = if manh == body.hanh {
            "盛"
        } else if suy == body.hanh {
            "衰"
        } else {
            "NOT_LISTED"
        };
        qi_khong_xep = qi == "NOT_LISTED";
        season = json!({
            "month_branch": f.pillars.month.branch, "season": m, "season_vi": m_vi, "body_qi": qi,
            "basis": "nguyệt kiến theo tiết (khk-lich); sách chỉ nói xuân/hạ/thu/đông/tứ quý",
        });
    }

    let mut warnings: Vec<&str> = Vec::new();
    if method == "time" && !declared {
        warnings.push("LUNAR_CALENDAR_VN: ngày âm lịch tính theo lịch Việt Nam (UTC+7); ở vài năm, lịch Trung Quốc có thể lệch 1 ngày hoặc 1 tháng");
    }
    if nguon_ho {
        warnings.push("QIAN_KUN_NO_MUTUAL: sách nói quẻ Càn, quẻ Khôn không có quẻ hỗ (乾坤無互，互其變卦), nên quẻ hỗ lấy từ quẻ biến");
    }
    if qi_khong_xep {
        warnings.push("BODY_QI_NOT_LISTED: sách chỉ kể những trường hợp khí của Thể thịnh hoặc suy; hành của quẻ Thể trong mùa này không thuộc hai nhóm đó");
    }

    let thoi_gian = fp.as_ref().map_or(Value::Null, |f| {
        json!({"cast_time": f.input.local, "day_ganzhi": f.pillars.day.han, "month_ganzhi": f.pillars.month.han})
    });
    let profile = cast.json.get("profile").cloned().unwrap_or(Value::Null);
    Ok(json!({
        "ok": true, "schema": SCHEMA, "question": question, "method": method,
        "cast": cast.json, "time": thoi_gian,
        "main": {"name": main.name, "name_vi": main.name_vi, "bits": bits,
                 "upper": thong_tin_quai(upper), "lower": thong_tin_quai(lower)},
        "moving_line": mv,
        "mutual": {"upper": thong_tin_quai(mutual_upper), "lower": thong_tin_quai(mutual_lower),
                   "from": if nguon_ho { "changed" } else { "main" }, "name": hexagram(mb).name},
        "changed": {"name": changed.name, "name_vi": changed.name_vi, "bits": changed_bits},
        "body": thong_tin_quai(body), "use": thong_tin_quai(use_), "relations": relations, "party": party,
        "season": season,
        "ruleset": {"source_id": "meihua_yishu", "cast": profile, "body_use": "MEIHUA_BODY_USE_WUXING_V1",
                    "body_rule": "凡上下二卦無動爻者為體，有動爻者為用",
                    "mutual_rule": "互卦以重卦去了初爻及第六爻；乾坤無互，互其變卦"},
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "auto_verdict": false, "predictive_claim": false,
                       "empirical_claim": false, "authorship_claim": false},
        "warnings": warnings,
    }))
}

/// Chạy một yêu cầu (`--input`, `--jsonl`).
pub(crate) fn run_tho(dau_vao: Result<&str, String>) -> Value {
    chay_tho(SCHEMA, dau_vao, build)
}

/// `QI_VI` của Python.
fn qi_vi(k: &str) -> String {
    match k {
        "盛" => "thịnh (盛)".into(),
        "衰" => "suy (衰)".into(),
        "NOT_LISTED" => "sách không xếp vào thịnh hay suy".into(),
        x => x.into(),
    }
}

/// Bản chữ của kết quả (`render_text` của `mai_hoa_cli.py`), không kể dòng xuống cuối do `print`.
pub(crate) fn ve_chu(r: &Value) -> String {
    if !dung(r.get("ok")) {
        return chu_loi(r);
    }
    let (m, c, mu) = (&r["main"], &r["changed"], &r["mutual"]);
    let mut out = vec![
        format!("Hỏi: {}", chu(&r["question"])),
        format!(
            "Quẻ chủ {} ({}), động hào {} → quẻ biến {} ({}); hỗ {}{} ({})",
            chu(&m["name"]),
            chu(&m["name_vi"]),
            chu(&r["moving_line"]),
            chu(&c["name"]),
            chu(&c["name_vi"]),
            chu(&mu["upper"]["han"]),
            chu(&mu["lower"]["han"]),
            chu(&mu["name"]),
        ),
        format!(
            "Thể: {} {} ({}); Dụng: {} {} ({})",
            chu(&r["body"]["han"]),
            chu(&r["body"]["vi"]),
            chu(&r["body"]["element_vi"]),
            chu(&r["use"]["han"]),
            chu(&r["use"]["vi"]),
            chu(&r["use"]["element_vi"]),
        ),
    ];
    for (k, nhan) in [
        ("use", "Dụng"),
        ("mutual_upper", "Hỗ trên"),
        ("mutual_lower", "Hỗ dưới"),
        ("changed", "Biến"),
    ] {
        let x = &r["relations"][k];
        out.push(format!(
            "  {nhan}: {} → {}: {}",
            chu(&x["trigram"]["han"]),
            chu(&x["relation"]),
            chu(&x["relation_vi"]),
        ));
    }
    let s = &r["season"];
    if dung(Some(s)) {
        out.push(format!(
            "Mùa: {}. Khí của quẻ Thể: {}",
            chu(&s["season_vi"]),
            qi_vi(&chu(&s["body_qi"])),
        ));
    }
    if let Some(ws) = r["warnings"].as_array() {
        for w in ws {
            out.push(format!("Ghi chú: {}", noi_dung_ghi_chu(&chu(w))));
        }
    }
    out.push(String::new());
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::run_tho;

    #[test]
    fn que_mau() {
        let v = run_tho(Ok(
            r#"{"question":"Hỏi việc","method":"time","cast_time":"2026-11-22 09:30"}"#,
        ));
        assert_eq!(v["ok"], true);
        let v = run_tho(Ok(r#"{"question":"x","method":"numbers","numbers":[3,5]}"#));
        assert_eq!(v["cast"]["numbers"]["total"], 8);
    }
}
