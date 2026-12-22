//! Các API ghép nhiều môn của `web/server.py` (`COMPOSITE`): xem-ngay, lich-thang, bat-trach, xuat-md,
//! van-khan, phong-thuy; cùng hai thẻ không cần mã `GET /api/hom-nay`, `GET /api/lich-ngay`.
//!
//! Mỗi mô-đun là bản Rust của một tệp `web/*.py`; chỗ bản Python gọi `run(key, payload)` (chạy CLI của
//! một môn) thì gọi [`Chay::json`], tức `run_mon` tính ngay trong tiến trình, cùng cách kiểm đầu vào
//! và cùng lỗi.

pub(crate) mod bat_trach;
pub(crate) mod han_viet;
pub(crate) mod hom_nay;
pub(crate) mod hop_tuoi;
pub(crate) mod lich_ngay;
pub(crate) mod lich_thang;
pub(crate) mod luc_hao;
pub(crate) mod luc_nham;
pub(crate) mod py;
pub(crate) mod xem_ngay;
pub(crate) mod xuat_md;

use khk_lich::thoi_gian::Ngay;
use khk_tri_thuc::api::{self as tri_thuc, ApiLoi};
use serde_json::{Map, Value};

use crate::api::{self, ApiError, Loi};

/// Tên các API ghép.
pub(crate) const COMPOSITE: [&str; 6] = [
    "xem-ngay",
    "lich-thang",
    "bat-trach",
    "xuat-md",
    "van-khan",
    "phong-thuy",
];

/// Có API ghép `key` hay không.
pub(crate) fn la_ghep(key: &str) -> bool {
    COMPOSITE.contains(&key)
}

/// Cách gọi một môn từ API ghép (`run` mà máy chủ Python truyền vào `build`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Chay;

#[expect(
    clippy::unused_self,
    reason = "giữ dạng `run(...)` của Python; `Chay` không mang trạng thái"
)]
impl Chay {
    /// `A.run_mon(key, payload, "json")`.
    ///
    /// # Errors
    ///
    /// Lỗi API của `run_mon` (môn lạ, `query_year` ngoài khoảng, dữ liệu quá lớn...).
    pub(crate) fn json(self, key: &str, payload: &Value) -> Result<Map<String, Value>, Loi> {
        api::run_mon(key, payload, "json", None).map_err(Loi::Api)
    }

    /// `A.run_mon(key, payload, fmt)` với bản chữ (`text`, `md`).
    ///
    /// # Errors
    ///
    /// Như [`Chay::json`].
    pub(crate) fn dinh_dang(
        self,
        key: &str,
        payload: &Value,
        fmt: &str,
    ) -> Result<Map<String, Value>, Loi> {
        api::run_mon(key, payload, fmt, None).map_err(Loi::Api)
    }
}

/// Chuỗi của một giá trị JSON (rỗng nếu không phải chuỗi).
pub(crate) fn chuoi(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

pub(crate) fn khong_phai_object() -> ApiError {
    ApiError::new(
        400,
        "INPUT_NOT_OBJECT",
        "thân yêu cầu phải là một JSON object",
    )
}

fn tu_tri_thuc(e: ApiLoi) -> Loi {
    match e {
        ApiLoi::Api {
            status,
            code,
            message,
        } => Loi::Api(ApiError::new(status, code, message)),
        ApiLoi::Sap(_) => Loi::NoiBo("Exception"),
    }
}

/// Bộ nhớ dùng chung của các API ghép.
#[derive(Debug, Default)]
pub(crate) struct BoNho {
    pub(crate) lich_thang: lich_thang::BoNho,
    pub(crate) lich_ngay: lich_ngay::BoNho,
}

/// `COMPOSITE[key](payload, run)`; `hom_nay` là ngày hiện tại (giờ Việt Nam) cho Văn khấn.
///
/// # Errors
///
/// Lỗi API có mã, hoặc lỗi nội bộ khi bản Python ném ngoại lệ không bắt.
pub(crate) fn build(
    key: &str,
    payload: &Value,
    hom_nay: Ngay,
    nho: &BoNho,
    release: &str,
) -> Result<Value, Loi> {
    let run = Chay;
    match key {
        "xem-ngay" => xem_ngay::build(payload, run),
        "lich-thang" => lich_thang::build(payload, run, &nho.lich_thang),
        "bat-trach" => bat_trach::build(payload).map_err(Loi::Api),
        "xuat-md" => xuat_md::build(payload, run, release),
        "van-khan" => tri_thuc::van_khan(payload, hom_nay).map_err(tu_tri_thuc),
        "phong-thuy" => tri_thuc::phong_thuy(payload).map_err(tu_tri_thuc),
        _ => Err(ApiError::khong_co_mon(key).into()),
    }
}
