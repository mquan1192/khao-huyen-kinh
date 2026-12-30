//! `khk bat-tu`: cùng hợp đồng với `bat_tu_cli.py`.
//!
//! Phần này chỉ đọc đầu vào theo đúng thứ tự kiểm của hàm `normalize` bản Python; phần tính
//! nằm ở crate `khk-bat-tu`.

use khk_bat_tu::engine::{CuongNhuoc, HyKy, TapToken};
use khk_bat_tu::{DauVao, LoiBatTu, SCHEMA, lap};
use khk_lich::thoi_gian::Moc;
use khk_lich::{DEFAULT_TZ_FROM_YEAR, LateZiRule, MAX_YEAR, MIN_YEAR, Sex};
use serde_json::{Map, Value, json};

use crate::py;
use crate::{CliError, KetQua};

const HOI_NGAY_SINH: &str = "Anh/chị sinh ngày giờ nào (dương lịch, giờ đồng hồ nơi sinh)?";
const HOI_GIOI: &str = "Giới tính để tính chiều đại vận: nam hay nữ?";

/// Giá trị thật / giả theo Python (`if x`).
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// `str.strip()` của Python: bỏ cả các ký tự 0x1C-0x1F mà Rust không coi là khoảng trắng.
fn py_strip(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\x1c'..='\x1f').contains(&c))
}

fn gioi_tinh(v: &Value) -> Option<Sex> {
    // `str(v)` của giá trị không phải chuỗi không bao giờ trùng khóa của SEX_MAP.
    let Value::String(s) = v else {
        return None;
    };
    match py_strip(s).to_lowercase().as_str() {
        "nam" | "male" | "m" => Some(Sex::Male),
        "nữ" | "nu" | "female" | "f" => Some(Sex::Female),
        _ => None,
    }
}

fn khong_rong(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !x.is_null())
}

/// `int(query_year)` rồi kiểm phạm vi. Số quá lớn so với `i128` vẫn là ngoài phạm vi.
fn nam_xem(v: &Value) -> Result<i32, LoiBatTu> {
    let ngoai = || {
        LoiBatTu::ma(
            "QUERY_YEAR_OUT_OF_RANGE",
            format!("query_year trong {MIN_YEAR}-{}", MAX_YEAR - 1),
            Vec::new(),
        )
    };
    let n = match py::int(v) {
        Ok(n) => n,
        Err(e) => {
            let so_lon = match v {
                Value::Number(n) => n.as_f64().is_some_and(f64::is_finite),
                Value::String(s) => so_nguyen_lon(py_strip(s)),
                _ => false,
            };
            return Err(if so_lon {
                ngoai()
            } else {
                LoiBatTu::DauVaoHong(e.0)
            });
        }
    };
    i32::try_from(n)
        .ok()
        .filter(|y| (MIN_YEAR..MAX_YEAR).contains(y))
        .ok_or_else(ngoai)
}

/// Chuỗi đúng cú pháp số nguyên của Python nhưng quá 38 chữ số (ngoài `i128`, tới giới hạn
/// 4.300 chữ số của `int()`).
fn so_nguyen_lon(s: &str) -> bool {
    let so = s.strip_prefix(['+', '-']).unwrap_or(s);
    let c: Vec<char> = so.chars().collect();
    let dung = !c.is_empty()
        && c.iter().enumerate().all(|(i, ch)| {
            ch.is_ascii_digit()
                || (*ch == '_'
                    && i > 0
                    && c[i - 1].is_ascii_digit()
                    && c.get(i + 1).is_some_and(char::is_ascii_digit))
        });
    let chu_so = c.iter().filter(|ch| ch.is_ascii_digit()).count();
    dung && chu_so > 38 && chu_so <= 4300
}

/// Tập token như `set(map(str, x))`; `None` khi Python báo `TypeError` (không lặp được).
fn tap_token(v: Option<&Value>) -> Option<TapToken> {
    let mut t = TapToken::default();
    match v {
        None => {}
        Some(Value::Array(a)) => {
            for x in a {
                if let Value::String(s) = x {
                    t.chuoi.insert(s.clone());
                } else {
                    t.co_khac = true;
                }
            }
        }
        Some(Value::String(s)) => t.chuoi.extend(s.chars().map(String::from)),
        Some(Value::Object(o)) => t.chuoi.extend(o.keys().cloned()),
        Some(_) => return None,
    }
    Some(t)
}

/// `strength_state`: một trong bốn giá trị; list, dict làm `x in set` của Python sập.
fn cuong_nhuoc(raw: &Map<String, Value>) -> Result<Option<CuongNhuoc>, LoiBatTu> {
    match khong_rong(raw.get("strength_state")) {
        None => Ok(None),
        // `x in set` với list, dict: TypeError (không băm được).
        Some(Value::Array(_) | Value::Object(_)) => {
            Err(LoiBatTu::DauVaoHong("unhashable type".into()))
        }
        Some(v) => Ok(Some(v.as_str().and_then(CuongNhuoc::parse).ok_or_else(|| {
            LoiBatTu::ma(
                "STRENGTH_STATE_INVALID",
                "strength_state là một trong ['EXTREME_STRONG', 'EXTREME_WEAK', 'STRONG', 'WEAK']",
                Vec::new(),
            )
        })?)),
    }
}

/// `natal_xiji`: object có `profile_id` khác rỗng.
fn hy_ky(raw: &Map<String, Value>) -> Result<Option<HyKy>, LoiBatTu> {
    match khong_rong(raw.get("natal_xiji")) {
        None => Ok(None),
        Some(Value::Object(o)) if o.get("profile_id").is_some_and(truthy) => Ok(Some(HyKy {
            profile_id: o.get("profile_id").cloned().unwrap_or(Value::Null),
            thuan: tap_token(o.get("favorable_tokens")),
            nghich: tap_token(o.get("unfavorable_tokens")),
        })),
        Some(_) => Err(LoiBatTu::ma(
            "NATAL_XIJI_INVALID",
            "natal_xiji cần profile_id, favorable_tokens, unfavorable_tokens",
            Vec::new(),
        )),
    }
}

/// Bước `normalize` của bản Python, đúng thứ tự kiểm.
fn chuan_hoa(raw: &Map<String, Value>) -> Result<DauVao, LoiBatTu> {
    let mut ask: Vec<&'static str> = Vec::new();
    let bt = raw.get("birth_time").filter(|v| truthy(v));
    let birth = match bt {
        None => None,
        Some(v) => {
            let doc = match v {
                Value::String(s) => py::strptime_ngay_gio(s)
                    .and_then(|n| Moc::tu_ngay_gio(n.nam, n.thang, n.ngay, n.gio, n.phut, 0)),
                _ => None,
            };
            Some(doc.ok_or_else(|| {
                LoiBatTu::ma(
                    "BIRTH_TIME_INVALID",
                    "birth_time phải dạng YYYY-MM-DD HH:MM (giờ đồng hồ nơi sinh)",
                    vec![HOI_NGAY_SINH],
                )
            })?)
        }
    };
    if birth.is_none() {
        ask.push(HOI_NGAY_SINH);
    }
    match raw.get("calendar_type") {
        None => {}
        Some(Value::String(s)) if s == "solar" => {}
        Some(_) => {
            return Err(LoiBatTu::ma(
                "SOLAR_DATE_REQUIRED",
                "Bát Tự cần ngày dương lịch; đổi âm sang dương bằng skill khk-tu-vi trước",
                vec!["Anh/chị có ngày dương lịch không? Nếu chỉ có ngày âm, em đổi trước rồi lập."],
            ));
        }
    }
    let sex = raw
        .get("sex")
        .or_else(|| raw.get("gender"))
        .and_then(gioi_tinh);
    if sex.is_none() {
        ask.push(HOI_GIOI);
    }
    let (Some(birth), Some(sex)) = (birth, sex) else {
        return Err(LoiBatTu::ma(
            "MISSING_REQUIRED_INPUT",
            "thiếu dữ kiện bắt buộc",
            ask,
        ));
    };
    let offset = khong_rong(raw.get("utc_offset"));
    if offset.is_none() && birth.ngay().nam < DEFAULT_TZ_FROM_YEAR {
        return Err(LoiBatTu::ma(
            "UTC_OFFSET_REQUIRED",
            "sinh trước 1976 cần khai múi giờ",
            vec![
                "Sinh ở đâu và khi đó dùng giờ nào? (miền Nam trước 6/1975 thường là UTC+8, miền Bắc UTC+7)",
            ],
        ));
    }
    let late_zi = birth.gio() == 23;
    let rule = raw
        .get("late_zi_rule")
        .and_then(Value::as_str)
        .and_then(LateZiRule::parse);
    if late_zi && rule.is_none() {
        return Err(LoiBatTu::ma(
            "LATE_ZI_RULE_REQUIRED",
            "sinh từ 23:00 tới 23:59 thì cần chọn cách tính ngày: sang hôm sau hay giữ ngày cũ",
            vec![
                "Sinh từ 23:00 tới 23:59: tính trụ ngày sang hôm sau (next_day) hay giữ ngày dương lịch đó (same_day)?",
            ],
        ));
    }
    let query_year = khong_rong(raw.get("query_year")).map(nam_xem).transpose()?;
    let strength_state = cuong_nhuoc(raw)?;
    let natal_xiji = hy_ky(raw)?;
    let utc_offset = offset
        .map(py::float)
        .transpose()
        .map_err(|e| LoiBatTu::DauVaoHong(e.0))?;
    Ok(DauVao {
        gio_sinh: birth,
        gioi: sex,
        utc_offset,
        late_zi_rule: if late_zi { rule } else { None },
        query_year,
        strength_state,
        natal_xiji,
    })
}

fn loi(code: &str, message: &str, ask_user: &[&str]) -> KetQua {
    json!({"ok": false, "schema": SCHEMA, "error": {"code": code, "message": message},
           "ask_user": ask_user})
}

/// JSON gốc không phải object: bản Python trả `INVALID_INPUT` có vỏ, không sập.
pub(crate) fn khong_phai_object() -> KetQua {
    loi("INVALID_INPUT", "JSON đầu vào phải là object", &[])
}

/// Chạy một yêu cầu. Lỗi có mã trả `ok: false` kèm `schema`, `ask_user` như bản Python.
pub(crate) fn run(raw: &Map<String, Value>) -> Result<KetQua, CliError> {
    match chuan_hoa(raw).and_then(|dv| lap(&dv)) {
        Ok(v) => Ok(v),
        Err(LoiBatTu::Ma {
            code,
            message,
            ask_user,
        }) => Ok(loi(&code, &message, &ask_user)),
        Err(LoiBatTu::DauVaoHong(m)) => Err(CliError::input(m)),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::run;

    fn chay(v: &Value) -> Value {
        let Value::Object(m) = v else {
            panic!("đầu vào là object");
        };
        run(m).unwrap_or_else(|e| json!({"ok": false, "error": e}))
    }

    #[test]
    fn la_so_mau_1990() {
        let r = chay(&json!({"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026}));
        assert_eq!(r["ok"], true);
        let p = &r["pillars"];
        let tru: Vec<&str> = ["year", "month", "day", "hour"]
            .iter()
            .filter_map(|k| p[*k]["ganzhi"].as_str())
            .collect();
        assert_eq!(tru, ["庚午", "辛巳", "庚辰", "癸未"]);
        assert_eq!(r["month_command"]["month_ten_god"], "七殺");
        assert_eq!(r["dayun"]["direction"], "FORWARD");
        assert_eq!(r["liunian"]["ganzhi"], "丙午");
        assert_eq!(r["liunian"]["dayun_in_effect_mid_year"], "甲申");
    }

    #[test]
    fn dai_van_qua_tam_muoi_tuoi() {
        // Sinh 1930: vận thứ tám (Kỷ Sửu) hết năm 2017, năm 2026 đang ở vận thứ chín.
        let r = chay(
            &json!({"birth_time": "1930-05-15 14:30", "sex": "nam", "utc_offset": 8,
                             "query_year": 2026}),
        );
        assert_eq!(r["liunian"]["dayun_in_effect_mid_year"], "庚寅");
        assert_eq!(r["dayun"]["pillars"].as_array().map(Vec::len), Some(9));
        // Không có năm xem, hoặc năm xem trong tám vận đầu: vẫn in tám vận.
        for nam in [json!(null), json!(2016)] {
            let r = chay(
                &json!({"birth_time": "1930-05-15 14:30", "sex": "nam", "utc_offset": 8,
                                 "query_year": nam}),
            );
            assert_eq!(r["dayun"]["pillars"].as_array().map(Vec::len), Some(8));
        }
    }

    #[test]
    fn nu_dai_van_nghich() {
        let r = chay(&json!({"birth_time": "1990-05-15 14:30", "gender": " Nữ "}));
        assert_eq!(r["dayun"]["direction"], "REVERSE");
        assert_eq!(r["dayun"]["pillars"][0]["ganzhi"], "庚辰");
    }

    #[test]
    fn thieu_du_kien_thi_hoi_lai() {
        for (raw, code) in [
            (
                json!({"birth_time": "1990-05-15 14:30"}),
                "MISSING_REQUIRED_INPUT",
            ),
            (json!({"sex": "nam"}), "MISSING_REQUIRED_INPUT"),
            (
                json!({"birth_time": "1970-05-15 14:30", "sex": "nam"}),
                "UTC_OFFSET_REQUIRED",
            ),
            (
                json!({"birth_time": "1990-05-15 23:30", "sex": "nam"}),
                "LATE_ZI_RULE_REQUIRED",
            ),
            (
                json!({"birth_time": "1990-05-15 14:30", "sex": "nam", "calendar_type": "lunar"}),
                "SOLAR_DATE_REQUIRED",
            ),
            (
                json!({"birth_time": "1990-05-15 14:30", "sex": "nam", "strength_state": "AUTO"}),
                "STRENGTH_STATE_INVALID",
            ),
            (
                json!({"birth_time": "15/05/1990", "sex": "nam"}),
                "BIRTH_TIME_INVALID",
            ),
        ] {
            let r = chay(&raw);
            assert_eq!(r["ok"], false);
            assert_eq!(r["error"]["code"], code, "{raw}");
        }
    }

    #[test]
    fn hy_ky_nguoi_dung_khai() {
        let r = chay(
            &json!({"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026,
            "strength_state": "WEAK", "natal_xiji": {"profile_id": "USER_TEACHER_A",
            "favorable_tokens": ["EARTH"], "unfavorable_tokens": ["FIRE"]}}),
        );
        assert_eq!(r["strength"]["traditional_tendency"], "喜幫喜助");
        assert_eq!(
            r["liunian"]["xingyun"]["liunian"]["state"],
            "ACTIVATES_NATAL_UNFAVORABLE"
        );
    }
}
