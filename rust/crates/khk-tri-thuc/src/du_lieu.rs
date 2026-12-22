//! Dữ liệu nhúng: JSON sinh từ YAML bởi `rust/tools/sinh_tri_thuc.py` (CI kiểm bằng `--check`).

use std::sync::OnceLock;

use serde_json::Value;

const PHONG_THUY: &str = include_str!("../du_lieu/phong_thuy.json");
const VAN_KHAN: &str = include_str!("../du_lieu/van_khan.json");
const LUC_NHAM: &str = include_str!("../du_lieu/luc_nham.json");
const TAP_CHIEM: &str = include_str!("../du_lieu/tap_chiem.json");
const LUC_HAO: &str = include_str!("../du_lieu/luc_hao.json");
const THE_CO_THU: &str = include_str!("../du_lieu/the_co_thu.json");

fn doc(o: &'static OnceLock<Value>, s: &'static str) -> &'static Value {
    o.get_or_init(|| {
        serde_json::from_str(s).expect("JSON nhúng do sinh_tri_thuc.py sinh, luôn đọc được")
    })
}

/// Các tệp `knowledge/phong_thuy/*.yaml`, mỗi tệp một khóa (tên tệp bỏ đuôi).
pub(crate) fn phong_thuy() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, PHONG_THUY)
}

/// `nguon`, `hanh_khien`, `bai` (danh sách lễ theo tên tệp) của `knowledge/van_khan/`.
pub(crate) fn van_khan() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, VAN_KHAN)
}

/// `thien_tuong`, `nguyet_tuong`, `khoa_the`, `cach_doc` của `knowledge/luc_nham/`.
pub fn luc_nham() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, LUC_NHAM)
}

/// `giai_mong`, `diem_theo_gio`, `tieu_luc_nham` của `knowledge/tap_chiem/`.
pub(crate) fn tap_chiem() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, TAP_CHIEM)
}

/// `quy_tac` (15 luật) và `que_mau` (14 quẻ có kết quả) của `knowledge/luc_hao/`.
pub fn luc_hao() -> &'static Value {
    static O: OnceLock<Value> = OnceLock::new();
    doc(&O, LUC_HAO)
}

/// `doc` (`knowledge/cards.yaml`) và `works` (mã sách của `sources/works.yaml`).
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
