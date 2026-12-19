//! Trạch Nhật KHK: tìm ngày giờ cho một việc theo 欽定協紀辨方書.
//!
//! Bản Rust của chuỗi operator engine mà `skills/khk-trach-nhat/scripts/trach_nhat_cli.py` nạp qua gate
//! `CURRENT_RUN32354/ORCHESTRATION/practical_source_operator_gate_p1.py` (engine run 42854), cùng shim lịch
//! `swisseph_kh_shim.py` (bảng tiết khí JPL của `khk-lich`). Bảng YAML của engine được
//! `rust/tools/sinh_trach_nhat.py` đổi sang `data/xjbf.json` và nhúng vào tệp chạy. Lớp CLI (kiểm đầu vào,
//! dịch sang tiếng Việt, âm lịch, cảnh báo) nằm ở `khk-cli`.
//!
//! Thứ tự xếp hạng là mô hình hình thức (`FORMAL_MODEL`), không phải xác suất.

pub mod chon_ngay;
mod du_lieu;
pub mod mui_gio;
pub mod than_sat;
pub mod thien_van;

pub use chon_ngay::{Gio, KetQuaTim, LoiChonNgay, NgayXet, QuanHeNguoi, TrangThai, YeuCau, tim};
pub use mui_gio::{LoiMuiGio, MuiGio};

/// Profile của planner (`PlannerSearchJ3`), trả trong `ruleset.engine_profile`.
pub const ENGINE_PROFILE: &str = "MODERN_VIETNAM_FUTURE_DATE_XJBF_J3_V0_16_DEV";
