//! Hai API mỏng của web: `POST /api/phong-thuy` (`web/phong_thuy_api.py`) và
//! `POST /api/van-khan` (`web/van_khan_api.py`). Kiểm trường, gọi hàm tri thức, đổi lỗi.

use khk_lich::thoi_gian::Ngay;
use serde_json::{Map, Value, json};

use crate::{Loi, phong_thuy as pt, van_khan as vk};

/// Lỗi trả cho trình duyệt, như `ApiError` của `web/khk_api.py`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiLoi {
    /// Lỗi có mã và mã HTTP.
    Api {
        /// Mã HTTP (400, 422).
        status: u16,
        /// Mã lỗi.
        code: &'static str,
        /// Lời báo.
        message: String,
    },
    /// Bản Python ném ngoại lệ không bắt (máy chủ Python trả 500).
    Sap(String),
}

impl ApiLoi {
    fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Self::Api {
            status,
            code,
            message: message.into(),
        }
    }

    /// Thân JSON của lỗi (`ApiError.body()`); `None` với [`ApiLoi::Sap`].
    pub fn body(&self) -> Option<Value> {
        match self {
            Self::Api { code, message, .. } => Some(
                json!({"ok": false, "error": {"code": code, "message": message}, "ask_user": []}),
            ),
            Self::Sap(_) => None,
        }
    }
}

impl From<Loi> for ApiLoi {
    fn from(e: Loi) -> Self {
        match e {
            Loi::Ma { code, message } => Self::new(422, code, message),
            Loi::Sap(m) => Self::Sap(m),
        }
    }
}

impl std::fmt::Display for ApiLoi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Api {
                status,
                code,
                message,
            } => write!(f, "{status} {code}: {message}"),
            Self::Sap(m) => write!(f, "500: {m}"),
        }
    }
}

impl std::error::Error for ApiLoi {}

fn khong_phai_object() -> ApiLoi {
    ApiLoi::new(
        400,
        "INPUT_NOT_OBJECT",
        "thân yêu cầu phải là một JSON object",
    )
}

fn truong_thua(payload: &Map<String, Value>, cho_phep: &[&str]) -> Result<(), ApiLoi> {
    let mut extra: Vec<&str> = payload
        .keys()
        .map(String::as_str)
        .filter(|k| !cho_phep.contains(k))
        .collect();
    if extra.is_empty() {
        return Ok(());
    }
    extra.sort_unstable();
    Err(ApiLoi::new(
        422,
        "FIELD_UNKNOWN",
        format!("trường không dùng: {}", extra.join(", ")),
    ))
}

/// Các trường được dùng của từng `action` (bảng `FIELDS` của `phong_thuy_api.py`).
fn fields(action: &str) -> Option<&'static [&'static str]> {
    Some(match action {
        "toa_huong" => &["huong"],
        "van" => &["nam"],
        "son" => &[],
        "the_dat" | "noi_hinh" | "the_nuoc" => &["chon"],
        "bo_tri" | "ngu_hanh" => &["cung"],
        "boi_mach" => &["chon", "nuoc"],
        "thuoc_lo_ban" => &["tac", "cm", "thuoc_tho_cm"],
        "phi_tinh" => &["huong", "nam", "van", "the", "nam_xem", "thang_xem"],
        "xem_nha" => &[
            "nguoi", "huong", "cua", "bep", "phong", "the_dat", "noi_hinh", "the_nuoc", "ban_cong",
            "lay",
        ],
        _ => return None,
    })
}

fn bo_action(payload: &Map<String, Value>) -> Value {
    Value::Object(
        payload
            .iter()
            .filter(|(k, _)| *k != "action")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}

/// `POST /api/phong-thuy`.
///
/// # Errors
/// [`ApiLoi`] như bản Python: `INPUT_NOT_OBJECT` (400), `ACTION_UNKNOWN`, `FIELD_UNKNOWN` và
/// mọi mã lỗi của các hàm phong thủy (422).
pub fn phong_thuy(payload: &Value) -> Result<Value, ApiLoi> {
    let Value::Object(payload) = payload else {
        return Err(khong_phai_object());
    };
    let action = payload.get("action").unwrap_or(&Value::Null);
    if action.is_array() || action.is_object() {
        // `action not in FIELDS` với list / dict: Python báo TypeError (unhashable).
        return Err(ApiLoi::Sap("TypeError: unhashable type".into()));
    }
    let Some((action, cho_phep)) = action.as_str().and_then(|a| fields(a).map(|f| (a, f))) else {
        return Err(ApiLoi::new(
            422,
            "ACTION_UNKNOWN",
            "action là toa_huong, van, son, the_dat, bo_tri, ngu_hanh, noi_hinh, the_nuoc, boi_mach, thuoc_lo_ban, xem_nha hoặc phi_tinh",
        ));
    };
    let mut cho = cho_phep.to_vec();
    cho.push("action");
    truong_thua(payload, &cho)?;
    let get = |k: &str| payload.get(k);
    let r = match action {
        "son" => Ok(json!({"ok": true, "schema": pt::SCHEMA, "son": pt::son()})),
        "the_dat" => pt::the_dat(get("chon")),
        "ngu_hanh" => pt::ngu_hanh(get("cung").unwrap_or(&Value::Null)),
        "noi_hinh" => pt::noi_hinh(get("chon")),
        "boi_mach" => pt::boi_mach(get("chon"), get("nuoc")),
        "the_nuoc" => pt::the_nuoc(get("chon")),
        "thuoc_lo_ban" => {
            let p = bo_action(payload);
            if p.as_object().is_some_and(Map::is_empty) {
                Ok(pt::thuoc_lo_ban_bang())
            } else {
                pt::thuoc_lo_ban(&p)
            }
        }
        "phi_tinh" => pt::phi_tinh(&bo_action(payload)),
        "xem_nha" => pt::xem_nha(&bo_action(payload)),
        "bo_tri" => pt::bo_tri(get("cung").unwrap_or(&Value::Null)),
        "toa_huong" => pt::toa_huong(get("huong").unwrap_or(&Value::Null)),
        _ => pt::van_of(get("nam").unwrap_or(&Value::Null)),
    };
    r.map_err(ApiLoi::from)
}

/// Mã schema của danh sách lễ.
pub const SCHEMA_LIST: &str = "KHK_VAN_KHAN_LIST_V1";

/// `POST /api/van-khan`. `today` là ngày hôm nay của máy chủ (lễ không kèm `ngay` lấy ngày
/// gợi ý gần nhất tính từ hôm nay).
///
/// # Errors
/// [`ApiLoi`] như bản Python: `INPUT_NOT_OBJECT` (400), `FIELD_UNKNOWN`, `BAI_REQUIRED`,
/// `PHAT_INVALID`, `DATE_INVALID` và mã lỗi của `fill` (422).
pub fn van_khan(payload: &Value, today: Ngay) -> Result<Value, ApiLoi> {
    let Value::Object(payload) = payload else {
        return Err(khong_phai_object());
    };
    if payload.get("action").is_some_and(|a| a == "list") {
        let rows = vk::listing();
        let nhom: Vec<Value> = vk::NHOM
            .iter()
            .filter(|(k, _)| rows.iter().any(|r| r["nhom"] == *k))
            .map(|(k, v)| json!({"key": k, "ten": v}))
            .collect();
        return Ok(
            json!({"ok": true, "schema": SCHEMA_LIST, "nhom": nhom, "le": rows,
            "truong": vk::FIELDS.iter().map(|(k, v)| json!({"key": k, "vi": v})).collect::<Vec<_>>()}),
        );
    }
    truong_thua(payload, &["bai", "ngay", "phat"])?;
    let bai = payload
        .get("bai")
        .and_then(Value::as_str)
        .filter(|b| !b.is_empty())
        .ok_or_else(|| ApiLoi::new(422, "BAI_REQUIRED", "cần mã lễ (bai)"))?;
    let phat = match payload.get("phat") {
        None | Some(Value::Bool(true)) => vk::Phat::Co,
        Some(Value::Bool(false)) => vk::Phat::Khong,
        Some(_) => {
            return Err(ApiLoi::new(422, "PHAT_INVALID", "phat là true hoặc false"));
        }
    };
    let d = match payload.get("ngay").filter(|v| !v.is_null()) {
        None => None,
        Some(v) => Some(
            v.as_str()
                .filter(|s| s.chars().count() == 10)
                .and_then(vk::fromisoformat)
                .ok_or_else(|| ApiLoi::new(422, "DATE_INVALID", "ngay theo dạng YYYY-MM-DD"))?,
        ),
    };
    vk::fill(bai, d, &Map::new(), phat, today, vk::ChoTrong::GiuNguyen).map_err(ApiLoi::from)
}
