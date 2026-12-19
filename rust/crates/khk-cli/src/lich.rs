//! `khk lich`: cùng hợp đồng với `skills/khk-lich/scripts/lich_cli.py`.

use khk_lich::thoi_gian::Moc;
use khk_lich::{LateZiRule, LichError, Sex, days_to_relevant_jie, four_pillars, terms_in_year};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::py;
use crate::{CliError, KetQua, ket_qua};

fn loi(e: LichError) -> CliError {
    if e.code == "OFFSET_INVALID" {
        // Python báo ValueError khi dựng múi giờ; CLI gói thành INPUT_INVALID.
        return CliError::input(e.detail);
    }
    CliError {
        code: e.code.to_string(),
        message: e.to_string(),
    }
}

fn ngay_gio(raw: &Map<String, Value>) -> Result<Moc, CliError> {
    let loi = || CliError {
        code: "BIRTH_TIME_INVALID".into(),
        message: "BIRTH_TIME_INVALID: cần birth_time dạng YYYY-MM-DD HH:MM (giờ địa phương)".into(),
    };
    let s = raw
        .get("birth_time")
        .and_then(Value::as_str)
        .ok_or_else(loi)?;
    let n = py::strptime_ngay_gio(s).ok_or_else(loi)?;
    Moc::tu_ngay_gio(n.nam, n.thang, n.ngay, n.gio, n.phut, 0).ok_or_else(loi)
}

#[derive(Serialize)]
struct DanhSachTiet<'a> {
    profile: &'static str,
    year: &'a Value,
    utc_offset: f64,
    terms: Vec<khk_lich::TermDict>,
}

/// Chạy một yêu cầu.
pub(crate) fn run(raw: &Map<String, Value>) -> Result<KetQua, CliError> {
    let action = raw.get("action").and_then(Value::as_str);
    let offset = match raw.get("utc_offset") {
        None | Some(Value::Null) => None,
        Some(v) => Some(py::float(v).map_err(|e| CliError::input(e.0))?),
    };
    match action {
        Some("pillars") => {
            let local = ngay_gio(raw)?;
            let rule = raw
                .get("late_zi_rule")
                .and_then(Value::as_str)
                .and_then(LateZiRule::parse);
            ket_qua(&four_pillars(local, offset, rule).map_err(loi)?)
        }
        Some("dayun_jie") => {
            let local = ngay_gio(raw)?;
            let sex = match raw.get("sex") {
                None => String::new(),
                Some(Value::String(s)) => s.to_uppercase(),
                Some(_) => String::from("?"),
            };
            let sex = match sex.as_str() {
                "MALE" => Sex::Male,
                "FEMALE" => Sex::Female,
                _ => {
                    return Err(CliError {
                        code: "SEX_INVALID".into(),
                        message: "SEX_INVALID: MALE hoặc FEMALE".into(),
                    });
                }
            };
            ket_qua(&days_to_relevant_jie(local, sex, offset).map_err(loi)?)
        }
        Some("terms") => {
            let tz = offset.unwrap_or(khk_lich::DEFAULT_UTC_OFFSET);
            let nam = match raw.get("year") {
                None => 0,
                Some(v) => py::int(v).map_err(|e| CliError::input(e.0))?,
            };
            let terms = terms_in_year(nam)
                .map_err(loi)?
                .into_iter()
                .map(|t| t.to_dict(tz))
                .collect::<Result<Vec<_>, _>>()
                .map_err(loi)?;
            ket_qua(&DanhSachTiet {
                profile: khk_lich::PROFILE_ID,
                year: raw.get("year").unwrap_or(&Value::Null),
                utc_offset: tz,
                terms,
            })
        }
        _ => Err(CliError {
            code: "ACTION_INVALID".into(),
            message: "ACTION_INVALID: action là pillars, dayun_jie hoặc terms".into(),
        }),
    }
}
