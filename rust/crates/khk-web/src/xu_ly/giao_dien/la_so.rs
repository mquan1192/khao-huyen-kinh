//! Đoạn của trang Lá số: `POST /phan/la-so` (Tử Vi, Bát Tự, chỗ tải Sổ, thanh xuất Markdown) và
//! `POST /phan/so` (Sổ vận mệnh). Tính như `submitLaSo` của bản cũ: Tử Vi trước (đổi ngày âm sang ngày
//! dương), rồi Bát Tự với ngày giờ sinh thật theo dương lịch; cùng `run_mon` với `/api/tu-vi`,
//! `/api/bat-tu`, `/api/van-menh?format=md`.

use khk_giao_dien::la_so::{self as trang, Nhap};
use khk_giao_dien::{BoiCanh, Man};
use khk_lich::thoi_gian::Ngay;
use serde_json::Value;

use super::{BieuMau, Doan, Phan, ngay_iso};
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

/// Ngày sinh thật theo dương lịch (`YYYY-MM-DD`) từ kết quả Tử Vi.
///
/// `solar_date_used` là ngày Tử Vi dùng để tính: khi sinh 23:00–23:59 và chọn "tính sang ngày hôm sau"
/// (`late_zi_applied`), ngày đó đã cộng một. Bát Tự tự áp quy tắc này với ngày giờ sinh thật, nên phải
/// nhận ngày trước khi cộng; gửi ngày đã cộng thì trụ ngày lệch hai lần.
fn ngay_sinh_duong(tv: &Value) -> Option<String> {
    let cal = &tv["calendar"];
    let dung = ngay_iso(cal["solar_date_used"].as_str()?)?;
    let that = if cal["late_zi_applied"].as_bool() == Some(true) {
        dung.cong(-1)
    } else {
        dung
    };
    Some(format!(
        "{:04}-{:02}-{:02}",
        that.nam, that.thang, that.ngay
    ))
}

fn la_so(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<Doan, Loi> {
    let nhap = doc(f, hom_nay)?;
    let tv = Value::Object(api::run_mon("tu-vi", &nhap.tu_vi(), "json", None)?);
    if !api::dung_py(tv.get("ok")) {
        // Như `/api/tu-vi`: lỗi của phép tính trả 422 (đoạn lỗi riêng của Lá số).
        return Ok(Doan::loi(trang::loi(&tv)));
    }
    let ngay_duong = ngay_sinh_duong(&tv).unwrap_or_default();
    let bt = Value::Object(api::run_mon(
        "bat-tu",
        &nhap.bat_tu(&ngay_duong),
        "json",
        None,
    )?);
    Ok(Doan::ok(trang::ket_qua(bc, &nhap, &tv, &bt)))
}

fn so(f: &BieuMau, _: &BoiCanh<'_>, hom_nay: Ngay) -> Result<Doan, Loi> {
    let nhap = doc(f, hom_nay)?;
    let r = Value::Object(api::run_mon("van-menh", &nhap.van_menh(), "md", None)?);
    let html = trang::so(&r);
    Ok(if api::dung_py(r.get("ok")) {
        Doan::ok(html)
    } else {
        Doan::loi(html)
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::ngay_sinh_duong;

    #[test]
    fn ngay_that_truoc_khi_sang_ngay() {
        let tv = |d: &str, sang: bool| json!({"calendar": {"solar_date_used": d, "late_zi_applied": sang}});
        assert_eq!(
            ngay_sinh_duong(&tv("2000-03-01", true)).as_deref(),
            Some("2000-02-29")
        );
        assert_eq!(
            ngay_sinh_duong(&tv("2001-01-01", true)).as_deref(),
            Some("2000-12-31")
        );
        assert_eq!(
            ngay_sinh_duong(&tv("2000-02-29", false)).as_deref(),
            Some("2000-02-29")
        );
        assert_eq!(ngay_sinh_duong(&json!({"calendar": {}})), None);
    }
}
