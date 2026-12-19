//! Lớp API của `web/khk_api.py`: bảng môn, lỗi API và cách một yêu cầu tính đổi thành kết quả
//! (`run_mon`). Bản Rust gọi thẳng `khk_cli::chay_mon` trong tiến trình thay vì chạy CLI Python.

use serde_json::{Map, Value, json};

/// Cỡ tối đa của thân yêu cầu (byte).
pub(crate) const MAX_INPUT_BYTES: usize = 64 * 1024;
const NAM_XEM_MIN: i32 = 1900;
const NAM_XEM_MAX: i32 = 2100;
/// Câu cố định khi phần tính gặp lỗi (K-05: không gửi chi tiết ra ngoài).
pub(crate) const CLI_FAILED_MESSAGE: &str =
    "phần tính toán gặp lỗi; thử lại sau, nếu vẫn lỗi thì báo người quản trị";

/// Một môn trong bảng `MON` của `web/khk_api.py`.
#[derive(Debug)]
pub(crate) struct Mon {
    pub(crate) key: &'static str,
    ten: &'static str,
    mo_ta: &'static str,
    pub(crate) formats: &'static [&'static str],
    vi_du: fn() -> Value,
}

impl Mon {
    pub(crate) fn public(&self) -> Value {
        json!({
            "key": self.key,
            "ten": self.ten,
            "mo_ta": self.mo_ta,
            "formats": self.formats,
            "vi_du": (self.vi_du)(),
            "endpoint": format!("/api/{}", self.key),
        })
    }
}

/// Bảng môn, cùng thứ tự và nội dung với `MON` của `web/khk_api.py` (`GET /api/mon` in đủ 8 môn).
pub(crate) const MON: [Mon; 8] = [
    Mon {
        key: "tu-vi",
        ten: "Tử Vi Đẩu Số",
        mo_ta: "Lá số 12 cung, 14 chính tinh, độ sáng theo Toàn Thư, tứ hóa năm sinh, đại hạn, tiểu hạn, lưu niên.",
        formats: &["json"],
        vi_du: || json!({"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026}),
    },
    Mon {
        key: "bat-tu",
        ten: "Bát Tự (Tử Bình)",
        mo_ta: "Tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên. Không tự định vượng nhược, dụng thần.",
        formats: &["json"],
        vi_du: || json!({"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026}),
    },
    Mon {
        key: "lich",
        ten: "Lịch tiết khí",
        mo_ta: "Tứ trụ theo tiết khí JPL, 24 tiết khí của một năm, số ngày tới tiết để khởi đại vận.",
        formats: &["json"],
        vi_du: || json!({"action": "pillars", "birth_time": "1990-05-15 14:30", "utc_offset": 7}),
    },
    Mon {
        key: "luc-hao",
        ten: "Lục Hào",
        mo_ta: "An quẻ theo 增刪卜易: nạp giáp, thế ứng, lục thân, lục thần, tuần không, quẻ biến, phục thần.",
        formats: &["json", "text"],
        vi_du: || json!({"question": "Hỏi việc", "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8], "useful": "妻財"}),
    },
    Mon {
        key: "mai-hoa",
        ten: "Mai Hoa Dịch Số",
        mo_ta: "Khởi quẻ theo năm tháng ngày giờ hoặc theo số; thể dụng, hỗ, biến, thịnh suy theo mùa.",
        formats: &["json", "text"],
        vi_du: || json!({"question": "Hỏi việc", "method": "time", "cast_time": "2026-11-22 09:30"}),
    },
    Mon {
        key: "trach-nhat",
        ten: "Trạch Nhật",
        mo_ta: "Chọn ngày giờ cho một việc theo 協紀辨方書: thần sát, nghi kỵ, giờ, xung tuổi.",
        formats: &["json", "text"],
        vi_du: || json!({"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-31"}),
    },
    Mon {
        key: "tam-thuc",
        ten: "Tam Thức",
        mo_ta: "Kỳ Môn Độn Giáp (qimen), Thái Ất tuế kế (taiyi), Thất Chính Tứ Dư (qizheng).",
        formats: &["json"],
        vi_du: || json!({"system": "qimen", "time": "2026-11-22 09:30"}),
    },
    Mon {
        key: "van-menh",
        ten: "Sổ vận mệnh",
        mo_ta: "Gộp Tử Vi, Bát Tự, lời sách và nhật ký thành một sổ. Hồ sơ chỉ gửi kèm yêu cầu, máy chủ không lưu.",
        formats: &["json", "md"],
        vi_du: || {
            json!({"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": 7,
                   "query_year": 2026, "journal": []})
        },
    },
];

pub(crate) fn tim_mon(key: &str) -> Option<&'static Mon> {
    MON.iter().find(|m| m.key == key)
}

/// Lỗi API: mã trạng thái HTTP, mã lỗi và lời báo (`ApiError` của Python).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ApiError {
    pub(crate) status: u16,
    pub(crate) code: String,
    pub(crate) message: String,
}

impl ApiError {
    pub(crate) fn new(status: u16, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
        }
    }

    pub(crate) fn body(&self) -> Value {
        json!({"ok": false, "error": {"code": self.code, "message": self.message}, "ask_user": []})
    }

    /// `POST` tới môn không có (hoặc chưa có bản Rust).
    pub(crate) fn khong_co_mon(key: &str) -> Self {
        Self::new(
            404,
            "MON_NOT_FOUND",
            format!("không có môn '{key}'; xem GET /api/mon"),
        )
    }
}

/// Kiểm và chạy một môn như `run_mon` (format `json`). Trả kết quả (object, đã có `ok`).
///
/// `raw` là thân yêu cầu đã đọc được thành `payload`; nó được đưa thẳng cho `khk_cli` (cùng giá
/// trị với `json.dumps(payload)` mà bản Python gửi cho CLI).
///
/// # Errors
///
/// [`ApiError`] với cùng mã trạng thái, mã lỗi và lời như bản Python.
pub(crate) fn kiem_dau_vao(mon: &Mon, fmt: &str, payload: &Value) -> Result<(), ApiError> {
    if !mon.formats.contains(&fmt) {
        return Err(ApiError::new(
            400,
            "FORMAT_INVALID",
            format!(
                "môn {} chỉ hỗ trợ format: {}",
                mon.key,
                mon.formats.join(", ")
            ),
        ));
    }
    let Value::Object(obj) = payload else {
        return Err(ApiError::new(
            400,
            "INPUT_NOT_OBJECT",
            "thân yêu cầu phải là một JSON object",
        ));
    };
    if let Some(Value::Number(n)) = obj.get("query_year") {
        let trong = match (n.as_i64(), n.as_u64(), n.as_f64()) {
            (Some(i), _, _) => (i64::from(NAM_XEM_MIN)..=i64::from(NAM_XEM_MAX)).contains(&i),
            (None, None, Some(f)) => f64::from(NAM_XEM_MIN) <= f && f <= f64::from(NAM_XEM_MAX),
            _ => false,
        };
        if !trong {
            return Err(ApiError::new(
                422,
                "QUERY_YEAR_OUT_OF_RANGE",
                format!("năm xem phải từ {NAM_XEM_MIN} đến {NAM_XEM_MAX}"),
            ));
        }
    }
    if do_dai_dumps(payload) > MAX_INPUT_BYTES {
        return Err(ApiError::new(
            413,
            "INPUT_TOO_LARGE",
            format!("dữ liệu vượt {} KB", MAX_INPUT_BYTES / 1024),
        ));
    }
    Ok(())
}

/// Lỗi trong lúc xử lý: lỗi API có mã, hoặc lỗi nội bộ (bản Python ném ngoại lệ không bắt; chỉ ghi
/// tên lớp lỗi vào log, trình duyệt nhận 500 `INTERNAL`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Loi {
    Api(ApiError),
    NoiBo(&'static str),
}

impl From<ApiError> for Loi {
    fn from(e: ApiError) -> Self {
        Self::Api(e)
    }
}

fn cli_failed() -> ApiError {
    // Python: tiến trình con thoát mã lạ hoặc không in gì (CLI sập); lời cố định (K-05).
    ApiError::new(500, "CLI_FAILED", CLI_FAILED_MESSAGE)
}

/// `run_mon(key, payload, fmt)` của `web/khk_api.py`, tính trong tiến trình. `van_ban` là chuỗi
/// JSON gửi cho môn (`json.dumps(payload)`); `None` thì tự dựng từ `payload`.
///
/// # Errors
///
/// [`ApiError`] với cùng mã trạng thái, mã lỗi và lời như bản Python.
pub(crate) fn run_mon(
    key: &str,
    payload: &Value,
    fmt: &str,
    van_ban: Option<&str>,
) -> Result<Map<String, Value>, ApiError> {
    let mon = tim_mon(key).ok_or_else(|| ApiError::khong_co_mon(key))?;
    kiem_dau_vao(mon, fmt, payload)?;
    let dung_lai;
    let van_ban = if let Some(v) = van_ban {
        v
    } else {
        dung_lai = serde_json::to_string(payload).unwrap_or_default();
        &dung_lai
    };
    if fmt == "json" {
        let (kq, ma) = khk_cli::chay_mon(key, van_ban).ok_or_else(cli_failed)?;
        return ket_qua_mon(kq, ma);
    }
    let khk_cli::BanChu { text, ma, loi } =
        khk_cli::chay_dinh_dang(key, van_ban, fmt).ok_or_else(cli_failed)?;
    let out = crate::cau_hinh::strip_py(&text);
    if !(ma == 0 || ma == 2) || out.is_empty() {
        return Err(cli_failed());
    }
    let mut kq = Map::new();
    kq.insert("ok".into(), Value::Bool(ma == 0));
    kq.insert("format".into(), Value::from(fmt));
    kq.insert("text".into(), Value::from(out));
    if ma != 0 {
        // Lấy lại lỗi có cấu trúc (`ask_user`) bằng lần chạy JSON.
        let lai = match loi {
            Some(Value::Object(o)) => o,
            _ => run_mon(key, payload, "json", Some(van_ban))?,
        };
        for k in ["error", "ask_user"] {
            if let Some(v) = lai.get(k) {
                kq.insert(k.into(), v.clone());
            }
        }
    }
    Ok(kq)
}

/// `trach_nhat_actions()` của `web/khk_api.py`: danh sách việc của Trạch Nhật.
///
/// # Errors
///
/// `CLI_FAILED` khi danh sách không đọc được thành JSON.
pub(crate) fn trach_nhat_actions() -> Result<Value, ApiError> {
    serde_json::from_str(&khk_cli::trach_nhat_list_actions()).map_err(|_| cli_failed())
}

/// Đổi kết quả của `khk_cli::chay_mon` thành kết quả API (`result.setdefault("ok", ...)`).
///
/// # Errors
///
/// `CLI_FAILED` khi kết quả không phải object (như bản Python khi CLI in JSON không phải object).
pub(crate) fn ket_qua_mon(kq: Value, ma_thoat: u8) -> Result<Map<String, Value>, ApiError> {
    let Value::Object(mut obj) = kq else {
        return Err(ApiError::new(
            500,
            "CLI_FAILED",
            "CLI trả JSON không phải object",
        ));
    };
    obj.entry("ok").or_insert(Value::Bool(ma_thoat == 0));
    Ok(obj)
}

/// Giá trị đúng theo `bool()` của Python.
pub(crate) fn dung_py(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

/// `repr(float)` của Python.
pub(crate) fn repr_float(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0" } else { "0.0" }.into();
    }
    let khoa_hoc = format!("{:e}", x.abs());
    let (mant, mu) = khoa_hoc.split_once('e').unwrap_or((&khoa_hoc, "0"));
    let mu: i32 = mu.parse().unwrap_or(0);
    let so: String = mant.chars().filter(char::is_ascii_digit).collect();
    let dau = if x < 0.0 { "-" } else { "" };
    if !(-4..16).contains(&mu) {
        let (dau_so, con) = so.split_at(1);
        let phan = if con.is_empty() {
            String::new()
        } else {
            format!(".{con}")
        };
        let dau_mu = if mu < 0 { '-' } else { '+' };
        return format!("{dau}{dau_so}{phan}e{dau_mu}{:02}", mu.unsigned_abs());
    }
    let cham = mu + 1;
    let n = i32::try_from(so.len()).unwrap_or(i32::MAX);
    let than = if cham <= 0 {
        format!("0.{}{so}", "0".repeat(usize::try_from(-cham).unwrap_or(0)))
    } else if cham >= n {
        format!(
            "{so}{}.0",
            "0".repeat(usize::try_from(cham - n).unwrap_or(0))
        )
    } else {
        let (nguyen, le) = so.split_at(usize::try_from(cham).unwrap_or(0));
        format!("{nguyen}.{le}")
    };
    format!("{dau}{than}")
}

fn do_dai_chuoi(s: &str) -> usize {
    2 + s
        .chars()
        .map(|c| match c {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
            c if u32::from(c) < 0x20 => 6,
            c => c.len_utf8(),
        })
        .sum::<usize>()
}

/// Số byte UTF-8 của `json.dumps(v, ensure_ascii=False)` (dấu phân cách `", "` và `": "`).
pub(crate) fn do_dai_dumps(v: &Value) -> usize {
    match v {
        Value::Null | Value::Bool(true) => 4,
        Value::Bool(false) => 5,
        Value::Number(n) => {
            if n.is_f64() {
                n.as_f64().map_or(0, |f| repr_float(f).len())
            } else {
                n.to_string().len()
            }
        }
        Value::String(s) => do_dai_chuoi(s),
        Value::Array(a) => {
            2 + a.iter().map(do_dai_dumps).sum::<usize>() + 2 * a.len().saturating_sub(1)
        }
        Value::Object(o) => {
            2 + o
                .iter()
                .map(|(k, x)| do_dai_chuoi(k) + 2 + do_dai_dumps(x))
                .sum::<usize>()
                + 2 * o.len().saturating_sub(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repr_nhu_python() {
        for (x, s) in [
            (1.0, "1.0"),
            (0.1, "0.1"),
            (1e16, "1e+16"),
            (1.5e-5, "1.5e-05"),
            (0.0001, "0.0001"),
            (123_456.789, "123456.789"),
            (1e15, "1000000000000000.0"),
            (-2.5e-300, "-2.5e-300"),
            (-0.0, "-0.0"),
            (1.234_567_890_123_456_7e22, "1.2345678901234568e+22"),
        ] {
            assert_eq!(repr_float(x), s);
        }
    }

    #[test]
    fn do_dai_nhu_json_dumps() {
        // len(json.dumps({"a": [1, 2.5, "x\n"], "b": None, "c": "Đ"}, ensure_ascii=False).encode())
        let v = json!({"a": [1, 2.5, "x\n"], "b": null, "c": "Đ"});
        assert_eq!(do_dai_dumps(&v), 44);
        assert_eq!(do_dai_dumps(&json!({})), 2);
        assert_eq!(do_dai_dumps(&json!("\u{1}")), 8);
    }

    #[test]
    fn nam_xem() {
        let m = tim_mon("bat-tu").unwrap();
        assert!(kiem_dau_vao(m, "json", &json!({"query_year": 2100})).is_ok());
        assert_eq!(
            kiem_dau_vao(m, "json", &json!({"query_year": 1899.5}))
                .unwrap_err()
                .code,
            "QUERY_YEAR_OUT_OF_RANGE"
        );
        assert!(kiem_dau_vao(m, "json", &json!({"query_year": true})).is_ok());
        assert_eq!(
            kiem_dau_vao(m, "text", &json!({})).unwrap_err().code,
            "FORMAT_INVALID"
        );
        assert_eq!(
            kiem_dau_vao(m, "json", &json!([])).unwrap_err().code,
            "INPUT_NOT_OBJECT"
        );
    }
}
