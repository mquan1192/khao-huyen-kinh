//! `khk am-lich`: lệnh dò dùng cho bộ ca mẫu, gọi thẳng các hàm âm lịch.
//!
//! Không có CLI Python tương ứng; `rust/tools/golden.py` gọi `vn_lunar.py` qua một hàm nối.
//! Đầu vào: `{"op": "s2l" | "s2l_pre1968" | "l2s" | "add", "d", "m", "y", "leap", "n"}`.

use khk_lich::am_lich::{self, AmLichError, LunarDate};
use serde_json::{Map, Value, json};

use crate::{CliError, KetQua};

fn so(raw: &Map<String, Value>, k: &str) -> Result<i64, CliError> {
    raw.get(k)
        .and_then(Value::as_i64)
        .ok_or_else(|| CliError::input(format!("thiếu số nguyên {k}")))
}

fn loi(e: &AmLichError) -> CliError {
    let code = match e {
        AmLichError::NgoaiPhamVi(_) => "CALENDAR_RANGE",
        AmLichError::KhongTonTai(_) => "VALUE_ERROR",
    };
    CliError {
        code: code.into(),
        message: e.to_string(),
    }
}

fn am(l: LunarDate) -> KetQua {
    json!({"ok": true, "year": l.year, "month": l.month, "day": l.day, "is_leap": l.is_leap,
           "year_stem": l.year_stem(), "year_branch": l.year_branch()})
}

/// Chạy một yêu cầu.
pub(crate) fn run(raw: &Map<String, Value>) -> Result<KetQua, CliError> {
    let (d, m, y) = (so(raw, "d")?, so(raw, "m")?, so(raw, "y")?);
    match raw.get("op").and_then(Value::as_str) {
        Some("s2l") => am_lich::solar_to_lunar(d, m, y)
            .map(am)
            .map_err(|e| loi(&e)),
        Some("s2l_pre1968") => am_lich::solar_to_lunar_pre1968(d, m, y)
            .map(am)
            .map_err(|e| loi(&e)),
        Some("l2s") => {
            let leap = raw.get("leap").and_then(Value::as_bool).unwrap_or(false);
            am_lich::lunar_to_solar(LunarDate {
                year: y,
                month: m,
                day: d,
                is_leap: leap,
            })
            .map(|(dd, mm, yy)| json!({"ok": true, "solar": [dd, mm, yy]}))
            .map_err(|e| loi(&e))
        }
        Some("add") => {
            let (dd, mm, yy) = am_lich::add_days(d, m, y, so(raw, "n")?);
            Ok(json!({"ok": true, "solar": [dd, mm, yy]}))
        }
        _ => Err(CliError::input("op không hợp lệ")),
    }
}
