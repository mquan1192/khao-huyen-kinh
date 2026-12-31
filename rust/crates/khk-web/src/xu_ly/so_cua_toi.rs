//! `/api/so-cua-toi`: đọc và sửa sổ của người đang đăng nhập (xem [`crate::so`]). Chỉ có khi máy chủ khai báo
//! đăng nhập.
//!
//! - `GET`: cả sổ; `?tai=1` thì trả thành tệp tải về.
//! - `POST` thân JSON [`Viec`]: một thay đổi, trả sổ sau khi ghi. Chỉ nhận yêu cầu từ chính trang này.
//!
//! Người là ai do phiên ở máy chủ quyết định, không nhận từ yêu cầu. Mọi trả lời `no-store`.

use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::response::Response;
use qid_client::Refused;
use serde_json::json;

use super::{ApiError, JSON_CTYPE, Loi, YeuCau, chan, qs_dau};
use crate::cau_hinh::DangNhap;
use crate::so::{LA_SO_TOI_DA, So, Viec};

/// Đường dẫn của API.
pub(super) const DUONG_DAN: &str = "/api/so-cua-toi";

fn tu_choi(r: &Refused) -> Loi {
    match r {
        Refused::SignedOut => ApiError::new(401, "SIGNED_OUT", "cần đăng nhập để dùng sổ"),
        Refused::Denied => ApiError::new(403, "DENIED", "tài khoản này không dùng được QMystic"),
        Refused::CrossSite => ApiError::new(403, "CROSS_SITE", "yêu cầu không đến từ trang này"),
        Refused::Unavailable => ApiError::new(
            503,
            "LOGIN_UNAVAILABLE",
            "nơi đăng nhập chưa trả lời, thử lại sau",
        ),
    }
    .into()
}

impl YeuCau<'_> {
    /// Mã tài khoản của người đang đăng nhập.
    pub(super) async fn sub(&self, d: &DangNhap) -> Result<String, Loi> {
        // Người thử, cùng điều kiện với đồng hồ thử; bản phát hành không có đoạn này.
        #[cfg(feature = "test-hooks")]
        if self.cfg().dong_ho_thu.is_some()
            && let Some(ai) = self.header("x-khk-test-user")
        {
            return Ok(ai);
        }
        d.qid
            .user(self.headers)
            .await
            .map(|u| u.sub)
            .map_err(|r| tu_choi(&r))
    }

    fn gui_so(&self, so: &So) -> (u16, Response) {
        let v = json!({"ok": true, "so": so, "toi_da": LA_SO_TOI_DA});
        (200, self.gui_json(200, &v))
    }

    pub(super) async fn so_get(&self, d: &DangNhap) -> Result<(u16, Response), Loi> {
        let sub = self.sub(d).await?;
        let kho = Arc::clone(&d.so);
        let so = chan(move || kho.doc(&sub)).await?;
        if qs_dau(&self.query, "tai").is_none() {
            return Ok(self.gui_so(&so));
        }
        let than = serde_json::to_vec_pretty(&so).map_err(|_| Loi::NoiBo("ValueError"))?;
        let them = [
            ("cache-control", "no-store".to_owned()),
            (
                "content-disposition",
                "attachment; filename=\"qmystic-so-cua-toi.json\"".to_owned(),
            ),
        ];
        Ok((200, self.gui(200, Bytes::from(than), JSON_CTYPE, &them)))
    }

    pub(super) async fn so_post(
        &mut self,
        d: &DangNhap,
        than: Body,
    ) -> Result<(u16, Response), Loi> {
        if !d.qid.same_origin(self.headers) {
            return Err(tu_choi(&Refused::CrossSite));
        }
        let sub = self.sub(d).await?;
        let raw = self.doc_than(than).await?;
        let viec: Viec = serde_json::from_slice(&raw)
            .map_err(|_| ApiError::new(400, "JSON_INVALID", "yêu cầu không đúng dạng"))?;
        let us = self.bay_gio();
        let kho = Arc::clone(&d.so);
        let so = chan(move || kho.lam(&sub, viec, us)).await?;
        Ok(self.gui_so(&so))
    }
}
