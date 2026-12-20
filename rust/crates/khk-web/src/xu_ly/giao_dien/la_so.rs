//! Đoạn của trang Lá số: `POST /phan/la-so` (Tử Vi, Bát Tự, chỗ tải Sổ, thanh xuất Markdown) và
//! `POST /phan/so` (Sổ vận mệnh). Tính như `submitLaSo` của bản cũ: Tử Vi trước, Bát Tự lấy ngày dương
//! mà Tử Vi đã đổi; cùng `run_mon` với `/api/tu-vi`, `/api/bat-tu`, `/api/van-menh?format=md`.

use khk_giao_dien::la_so::{self as trang, Nhap};
use khk_giao_dien::{BoiCanh, Man};
use khk_lich::thoi_gian::Ngay;
use serde_json::Value;

use super::{BieuMau, Phan};
use crate::api::{self, ApiError, Loi};

/// `POST /phan/la-so`.
pub(super) const LA_SO: Phan = Phan {
    ten: "la-so",
    man: Man::LaSo,
    tinh: la_so,
};

/// `POST /phan/so`.
pub(super) const SO: Phan = Phan {
    ten: "so",
    man: Man::LaSo,
    tinh: so,
};

fn doc(f: &BieuMau, hom_nay: Ngay) -> Result<Nhap, Loi> {
    Nhap::doc(f, hom_nay.nam).map_err(|m| ApiError::new(422, "INPUT_INVALID", m).into())
}

fn la_so(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let nhap = doc(f, hom_nay)?;
    let tv = Value::Object(api::run_mon("tu-vi", &nhap.tu_vi(), "json", None)?);
    if !api::dung_py(tv.get("ok")) {
        return Ok(trang::loi(&tv));
    }
    let ngay_duong = tv["calendar"]["solar_date_used"]
        .as_str()
        .unwrap_or_default();
    let bt = Value::Object(api::run_mon(
        "bat-tu",
        &nhap.bat_tu(ngay_duong),
        "json",
        None,
    )?);
    Ok(trang::ket_qua(bc, &nhap, &tv, &bt))
}

fn so(f: &BieuMau, _: &BoiCanh<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let nhap = doc(f, hom_nay)?;
    let r = api::run_mon("van-menh", &nhap.van_menh(), "md", None)?;
    Ok(trang::so(&Value::Object(r)))
}
