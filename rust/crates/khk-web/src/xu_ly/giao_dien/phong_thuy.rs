//! Màn Phong thủy của giao diện mới: danh mục tĩnh cho `GET /phong-thuy`, phép tính của
//! `POST /phan/phong-thuy` và `POST /phan/phong-thuy-thuoc`. Gọi đúng các hàm mà `POST /api/phong-thuy`
//! và `POST /api/bat-trach` gọi (cùng thân yêu cầu như bản cũ gửi), rồi đưa kết quả cho
//! `khk_giao_dien::phong_thuy` dựng HTML.

use std::sync::OnceLock;

use khk_giao_dien::BoiCanh;
use khk_giao_dien::phong_thuy::{self as pt, DanhMuc, KetQua, NgayLap, vao::Thuoc, vao::Vao};
use khk_lich::thoi_gian::Ngay;
use khk_tri_thuc::api::{self as tri_thuc, ApiLoi};
use serde_json::{Value, json};

use super::BieuMau;
use crate::api::Loi;
use crate::ghep::bat_trach;

/// `POST /api/phong-thuy` với một thân yêu cầu; lỗi thành lời báo.
fn goi(p: &Value) -> Result<Value, String> {
    tri_thuc::phong_thuy(p).map_err(|e| match e {
        ApiLoi::Api { message, .. } => message,
        ApiLoi::Sap(_) => "máy chủ gặp lỗi, thử lại sau".to_owned(),
    })
}

/// Sáu danh mục không đổi (24 sơn, thế đất, trong nhà, sông rạch, bồi bổ, Thước Lỗ Ban), tính một lần.
fn danh_muc() -> Result<&'static [Value; 6], Loi> {
    static DM: OnceLock<Option<[Value; 6]>> = OnceLock::new();
    DM.get_or_init(|| {
        let mot = |a: &str| goi(&json!({"action": a})).ok();
        Some([
            mot("son")?,
            mot("the_dat")?,
            mot("noi_hinh")?,
            mot("the_nuoc")?,
            mot("boi_mach")?,
            mot("thuoc_lo_ban")?,
        ])
    })
    .as_ref()
    .ok_or(Loi::NoiBo("phong_thuy danh_muc"))
}

/// Cả trang `/phong-thuy`; `ket_qua` là đoạn kết quả khi biểu mẫu gửi không có JavaScript.
pub(super) fn trang(bc: &BoiCanh<'_>, nam_nay: i32, ket_qua: Option<&str>) -> Result<String, Loi> {
    let [son, the_dat, noi_hinh, the_nuoc, boi_mach, thuoc] = danh_muc()?;
    Ok(pt::trang(
        bc,
        &DanhMuc {
            son,
            the_dat,
            noi_hinh,
            the_nuoc,
            boi_mach,
            thuoc,
            nam_nay,
        },
        ket_qua,
    ))
}

/// `POST /phan/phong-thuy`.
pub(super) fn tinh(f: &BieuMau, _bc: &BoiCanh<'_>, hom_nay: Ngay) -> String {
    let vao = Vao::doc(f, hom_nay.nam);
    let nguoi: Vec<Option<Value>> = (0..vao.nguoi.len())
        .map(|i| vao.bat_trach(i).and_then(|p| bat_trach::build(&p).ok()))
        .collect();
    let gua = |r: &Value| r["menh"]["gua"].as_str().unwrap_or_default().to_owned();
    let ngu_hanh = nguoi
        .first()
        .and_then(Option::as_ref)
        .and_then(|chu| goi(&Vao::ngu_hanh(&gua(chu))).ok());
    let toa = goi(&vao.toa_huong());
    let van = vao.van().map(|p| goi(&p));
    let van_ok = van.as_ref().and_then(|r| r.as_ref().ok());
    let phi = vao.phi_tinh(van_ok).map(|p| goi(&p));
    let xem = nguoi.first().and_then(Option::as_ref).map(|_| {
        let cung: Vec<String> = nguoi.iter().flatten().map(gua).collect();
        vao.cac_can()
            .iter()
            .map(|c| goi(&Vao::xem_nha(c, &cung)))
            .collect::<Result<Vec<_>, _>>()
    });
    pt::doan(&KetQua {
        vao: &vao,
        nguoi,
        ngu_hanh,
        toa,
        van,
        phi,
        xem,
        ngay: NgayLap {
            ngay: hom_nay.ngay,
            thang: hom_nay.thang,
            nam: hom_nay.nam,
        },
    })
}

/// `POST /phan/phong-thuy-thuoc`.
pub(super) fn tinh_thuoc(f: &BieuMau, _bc: &BoiCanh<'_>, _hom_nay: Ngay) -> String {
    let vao = Thuoc::doc(f);
    let kq = vao.yeu_cau().map(|p| goi(&p));
    pt::doan_thuoc(vao, kq.as_ref().map(|r| r.as_ref().map_err(String::as_str)))
}
