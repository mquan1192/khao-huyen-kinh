//! Tam Thức KHK: Kỳ Môn Độn Giáp (siêu thần tiếp khí), Đại Lục Nhâm, Thái Ất 歲計, Thất Chính Tứ Dư.
//!
//! Bản Rust của `skills/khk-tam-thuc/scripts/khk_qimen.py`, `khk_qimen_ju.py`, `khk_taiyi.py`,
//! `khk_qizheng.py` và các operator engine mà `tam_thuc_cli.py` nạp (QIMEN Run9604/13254/13304,
//! TAIYI Run16654, QIZHENG Run17004). Lớp CLI (kiểm đầu vào, lời cảnh báo) nằm ở `khk-cli`.

pub mod ky_mon;
pub mod ky_mon_cuc;
pub mod luc_nham;
pub mod luc_nham_hoan_canh;
pub mod so;
pub mod thai_at;
pub mod that_chinh;
