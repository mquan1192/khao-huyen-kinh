//! Màn Phong thủy của giao diện mới: danh mục tĩnh cho `GET /phong-thuy`, phép tính của
//! `POST /phan/phong-thuy` , `POST /phan/phong-thuy-thuoc` và `POST /phan/phong-thuy-bep`. Gọi đúng các hàm mà `POST /api/phong-thuy`
//! và `POST /api/bat-trach` gọi (cùng thân yêu cầu như bản cũ gửi), rồi đưa kết quả cho
//! `khk_giao_dien::phong_thuy` dựng HTML.

use std::sync::OnceLock;

use khk_giao_dien::BoiCanh;
use khk_giao_dien::phong_thuy::{self as pt, DanhMuc, KetQua, NgayLap, vao::Thuoc, vao::Vao};
use khk_lich::thoi_gian::Ngay;
use khk_tri_thuc::api::{self as tri_thuc, ApiLoi};
use khk_tri_thuc::phong_thuy::{CuaBep, cua_bep, the_nha_tranh};
use serde_json::{Value, json};

use super::{BieuMau, Doan};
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
            the_nha: the_nha_tranh(),
            nam_nay,
        },
        ket_qua,
    ))
}

/// `POST /phan/phong-thuy`: 422 khi một phép tính báo lỗi (các phần khác vẫn hiện).
pub(super) fn tinh(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Doan {
    let vao = Vao::doc(f, hom_nay.nam);
    let mut loi_nguoi = Vec::new();
    let nguoi: Vec<Option<Value>> = (0..vao.nguoi.len())
        .map(|i| {
            vao.bat_trach(i).and_then(|p| match bat_trach::build(&p) {
                Ok(r) => Some(r),
                Err(e) => {
                    loi_nguoi.push(e.message);
                    None
                }
            })
        })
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
    let kq = KetQua {
        vao: &vao,
        nguoi,
        loi_nguoi,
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
        do_duoc: (khk_tri_thuc::khoa_hoc(), bc.lien_ket("khoa-hoc")),
    };
    let html = pt::doan(&kq);
    if kq.co_loi() {
        Doan::loi(html)
    } else {
        Doan::ok(html)
    }
}

/// `POST /phan/phong-thuy-thuoc`: 422 khi số đo không tính được.
pub(super) fn tinh_thuoc(f: &BieuMau, _bc: &BoiCanh<'_>, _hom_nay: Ngay) -> Doan {
    let vao = Thuoc::doc(f);
    let kq = vao.yeu_cau().map(|p| goi(&p));
    let html = pt::doan_thuoc(vao, kq.as_ref().map(|r| r.as_ref().map_err(String::as_str)));
    if matches!(kq, Some(Err(_))) {
        Doan::loi(html)
    } else {
        Doan::ok(html)
    }
}

/// `POST /phan/phong-thuy-bep`: 422 khi giá trị ô không phải tên quẻ.
pub(super) fn tinh_bep(f: &BieuMau, _bc: &BoiCanh<'_>, _hom_nay: Ngay) -> Doan {
    let v = pt::VaoBep::doc(f);
    let co = |s| Some(s).filter(|s: &&str| !s.is_empty());
    let (Some(cua), Some(chu)) = (co(v.cua), co(v.chu)) else {
        return Doan::ok(pt::doan_bep(None));
    };
    match cua_bep(&CuaBep {
        cua,
        chu,
        bep: co(v.bep),
        menh: co(v.menh),
    }) {
        Ok(r) => Doan::ok(pt::doan_bep(Some(Ok(&r)))),
        Err(_) => Doan::loi(pt::doan_bep(Some(Err("Chọn phương trong danh sách")))),
    }
}
