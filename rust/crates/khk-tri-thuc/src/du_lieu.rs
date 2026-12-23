//! Dữ liệu nhúng: JSON sinh từ YAML bởi `khk-cong-cu -- sinh` (`cargo test` kiểm khớp).

use std::sync::OnceLock;

use serde_json::Value;

const PHONG_THUY: &str = include_str!("../du_lieu/phong_thuy.json");
const VAN_KHAN: &str = include_str!("../du_lieu/van_khan.json");
const LUC_NHAM: &str = include_str!("../du_lieu/luc_nham.json");
const TAP_CHIEM: &str = include_str!("../du_lieu/tap_chiem.json");
const KHUON_MAT: &str = include_str!("../du_lieu/khuon_mat.json");
const KHOA_HOC: &str = include_str!("../du_lieu/khoa_hoc.json");
const LUC_HAO: &str = include_str!("../du_lieu/luc_hao.json");
const THE_CO_THU: &str = include_str!("../du_lieu/the_co_thu.json");

fn doc(o: &'static OnceLock<Value>, s: &'static str) -> &'static Value {
    o.get_or_init(|| {
        serde_json::from_str(s).expect("JSON nhúng do khk-cong-cu sinh, luôn đọc được")
    })
}

/// Các tệp `du-lieu/tri-thuc/phong_thuy/*.yaml`, mỗi tệp một khóa (tên tệp bỏ đuôi).
pub(crate) fn phong_thuy() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, PHONG_THUY)
}

/// `nguon`, `hanh_khien`, `bai` (danh sách lễ theo tên tệp) của `du-lieu/tri-thuc/van_khan/`.
pub(crate) fn van_khan() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, VAN_KHAN)
}

/// `thien_tuong`, `nguyet_tuong`, `khoa_the`, `cach_doc` của `du-lieu/tri-thuc/luc_nham/`.
pub fn luc_nham() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, LUC_NHAM)
}

/// `giai_mong`, `diem_theo_gio`, `tieu_luc_nham` của `du-lieu/tri-thuc/tap_chiem/`.
pub(crate) fn tap_chiem() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, TAP_CHIEM)
}

/// `vung` (vùng trên mặt theo tuổi) và `cung` (mười hai cung) của `du-lieu/tri-thuc/tuong_phap/`.
pub fn khuon_mat() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, KHUON_MAT)
}

/// `nang_gio`, `nghien_cuu`, `phieu_nha`, `thu_mu` của `du-lieu/tri-thuc/khoa_hoc/`.
pub fn khoa_hoc() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, KHOA_HOC)
}

/// Lời dịch câu sách của các mục trong phiếu xem nhà: (mã mục, lời dịch).
pub fn sach_phieu_nha() -> Vec<(&'static str, &'static str)> {
    fn tim(v: &'static Value, ma: &str) -> Option<&'static str> {
        match v {
            Value::Object(o) if o.get("id").is_some_and(|x| x == ma) => o.get("dich")?.as_str(),
            Value::Object(o) => o.values().find_map(|x| tim(x, ma)),
            Value::Array(a) => a.iter().find_map(|x| tim(x, ma)),
            _ => None,
        }
    }
    let muc = khoa_hoc()["phieu_nha"]["muc"].as_array();
    muc.into_iter()
        .flatten()
        .filter_map(|m| {
            let (tep, ma) = (m["sach"][0].as_str()?, m["sach"][1].as_str()?);
            Some((m["id"].as_str()?, tim(&phong_thuy()[tep], ma)?))
        })
        .collect()
}

/// `quy_tac` (15 luật) và `que_mau` (14 quẻ có kết quả) của `du-lieu/tri-thuc/luc_hao/`.
pub fn luc_hao() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, LUC_HAO)
}

/// `doc` (`du-lieu/tri-thuc/cards.yaml`) và `works` (mã sách của `du-lieu/so-nguon/works.yaml`).
pub(crate) fn the_co_thu() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, THE_CO_THU)
}

#[cfg(test)]
mod tests {
    #[test]
    fn doc_duoc_du_lieu() {
        assert_eq!(
            super::phong_thuy()["son24"]["son"].as_array().map(Vec::len),
            Some(24)
        );
        assert_eq!(super::van_khan()["bai"].as_array().map(Vec::len), Some(20));
        assert_eq!(
            super::luc_nham()["thien_tuong"]["tuong"]
                .as_array()
                .map(Vec::len),
            Some(12)
        );
        assert!(super::the_co_thu()["doc"]["cards"].is_array());
    }
}
