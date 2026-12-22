//! Tri thức KHK: phong thủy, văn khấn, thẻ cổ thư.
//!
//! Bản Rust của `knowledge/tools/phong_thuy.py`, `knowledge/tools/van_khan.py`,
//! `knowledge/tools/cards.py` và hai lớp API mỏng `web/phong_thuy_api.py`, `web/van_khan_api.py`.
//!
//! - Dữ liệu YAML trong `knowledge/` được `rust/tools/sinh_tri_thuc.py` đổi sẵn sang JSON
//!   (`du_lieu/*.json`) và nhúng lúc build; không đọc tệp lúc chạy.
//! - Kết quả là `serde_json::Value` cùng nội dung với `dict` của bản Python.
//! - Lỗi có mã giữ nguyên mã và lời của bản Python; chỗ bản Python sập (ngoại lệ không bắt)
//!   thì trả [`Loi::Sap`].

pub mod api;
mod du_lieu;
pub mod nhac_ngay;
pub mod phong_thuy;
mod py;
pub mod tap_chiem;
pub mod the_co_thu;
pub mod van_khan;

pub use du_lieu::{luc_hao, luc_nham};

use std::fmt;

/// Lỗi của các hàm tri thức.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loi {
    /// Lỗi có mã, như `PhongThuyError` / `VanKhanError` của Python (`str(e)` là `message`).
    Ma {
        /// Mã lỗi, ví dụ `DEGREE_INVALID`.
        code: &'static str,
        /// Lời báo.
        message: String,
    },
    /// Bản Python ném ngoại lệ không bắt (ví dụ `CalendarRangeError` khi gợi ý ngày); lời chỉ để đọc.
    Sap(String),
}

impl Loi {
    pub(crate) fn ma(code: &'static str, message: impl Into<String>) -> Self {
        Self::Ma {
            code,
            message: message.into(),
        }
    }

    pub(crate) fn sap(message: impl Into<String>) -> Self {
        Self::Sap(message.into())
    }
}

impl fmt::Display for Loi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ma { code, message } => write!(f, "{code}: {message}"),
            Self::Sap(m) => write!(f, "lỗi không bắt: {m}"),
        }
    }
}

impl std::error::Error for Loi {}
