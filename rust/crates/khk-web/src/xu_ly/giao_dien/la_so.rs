//! Đoạn của trang Lá số: `POST /phan/la-so` (Tử Vi, Bát Tự, chỗ tải Sổ, thanh xuất Markdown) và
//! `POST /phan/so` (Sổ vận mệnh). Tính như `submitLaSo` của bản cũ: Tử Vi trước (đổi ngày âm sang ngày
//! dương), rồi Bát Tự với ngày giờ sinh thật theo dương lịch; cùng `run_mon` với `/api/tu-vi`,
//! `/api/bat-tu`, `/api/van-menh?format=md`.

use khk_bat_tu::can_chi::{CAN_VI, CHI_VI};
use khk_giao_dien::la_so::{self as trang, LuuSo, Nhap, NhapNgay};
use khk_giao_dien::{BoiCanh, Man};
use khk_lich::am_lich::{LunarDate, lunar_to_solar_1900, solar_to_lunar_1900};
use khk_lich::thoi_gian::Ngay;
use serde_json::Value;

use super::{BieuMau, Doan, Phan, ngay_iso};
use crate::api::{self, ApiError, Loi};
use crate::so::du_tuoi;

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

fn luu_so(ngay_duong: &str, hom_nay: Ngay) -> LuuSo {
    if ngay_iso(ngay_duong).is_some_and(|sinh| du_tuoi(sinh, hom_nay)) {
        LuuSo::Duoc
    } else {
        LuuSo::ChuaDuTuoi
    }
}

/// Một giờ trong mỗi canh, tăng dần; hai đầu chạm hai đầu ngày để bắt được ngày có giờ giao tiết.
const CAC_CANH: [&str; 13] = [
    "00:00", "02:00", "04:00", "06:00", "08:00", "10:00", "12:00", "14:00", "16:00", "18:00",
    "20:00", "22:00", "23:59",
];

/// Người nhập không rõ giờ sinh: Bát Tự ở từng canh trong ngày, trang chỉ in điều không đổi theo giờ.
fn khong_gio(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<Doan, Loi> {
    let sai = |m: String| ApiError::new(422, "INPUT_INVALID", m);
    let nhap = NhapNgay::doc(f, hom_nay.nam).map_err(sai)?;
    let (nam, thang, ngay) = nhap.ngay();
    let (y, m, d) = (i64::from(nam), i64::from(thang), i64::from(ngay));
    let (am, (d, m, y)) = if nhap.am_lich() {
        let am = LunarDate {
            year: y,
            month: m,
            day: d,
            is_leap: nhap.nhuan(),
        };
        (am, lunar_to_solar_1900(am).map_err(|e| sai(e.to_string()))?)
    } else {
        let (am, _) = solar_to_lunar_1900(d, m, y).map_err(|e| sai(e.to_string()))?;
        (am, (d, m, y))
    };
    let ngay_duong = format!("{y:04}-{m:02}-{d:02}");
    let mau = CAC_CANH
        .iter()
        .map(|gio| {
            api::run_mon("bat-tu", &nhap.bat_tu(&ngay_duong, gio), "json", None).map(Value::Object)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let dong_am = format!(
        "{}/{}{} {} {}",
        am.day,
        am.month,
        if am.is_leap { " nhuận" } else { "" },
        CAN_VI[usize::try_from((am.year - 4).rem_euclid(10)).unwrap_or(0)],
        CHI_VI[usize::try_from((am.year - 4).rem_euclid(12)).unwrap_or(0)],
    );
    Ok(Doan::ok(trang::ket_qua_khong_gio(
        bc,
        &nhap,
        &dong_am,
        &mau,
        luu_so(&ngay_duong, hom_nay),
    )))
}

fn la_so(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<Doan, Loi> {
    if NhapNgay::da_chon(f) {
        return khong_gio(f, bc, hom_nay);
    }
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
    Ok(Doan::ok(trang::ket_qua(
        bc,
        &nhap,
        &tv,
        &bt,
        luu_so(&ngay_duong, hom_nay),
    )))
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
