//! Giao diện mới của `QMystic` (bản D2: kính lỏng dưới trời sao, bố cục gần bản cũ), dựng sẵn ở máy chủ.
//!
//! Thư viện thuần: nhận dữ liệu đã tính (`serde_json::Value` của các API), trả chuỗi HTML. Không phụ
//! thuộc axum; `khk-web` định tuyến rồi gọi các hàm ở đây. Đặc tả: `docs/rust/GIAO_DIEN.md`.
//!
//! - [`html`]: bộ dựng HTML thoát chữ mặc định.
//! - [`khung`]: khung trang chung ([`khung::trang`]), [`BoiCanh`] (tiền tố `KHK_BASE_PATH`, tên tài
//!   sản đã băm), [`Man`] (mười lăm trang theo thứ tự mục).
//! - [`trang_chu`]: Trang chủ (gồm thẻ Hôm nay và mục Trong ngày).
//! - [`la_so`]: Lá số (Tử Vi, Bát Tự, Sổ vận mệnh, hướng dẫn đọc, xuất Markdown).
//! - [`man_cho`]: khung chờ của các trang chưa dựng.
//! - [`phan`]: đoạn HTML trả cho `POST /phan/<ten>` (thông báo lỗi, khung chèn kết quả).

pub mod chon_ngay;
pub mod cong_cu;
mod dung_chung;
mod giai_nghia;
pub mod hoi;
pub mod hom_nay_cua_toi;
pub mod hop_tuoi;
pub mod html;
pub mod khoa_hoc;
pub mod khung;
pub mod khuon_mat;
pub mod la_so;
pub mod lich;
pub mod luc_nham;
pub mod man_cho;
pub mod mong_diem;
pub mod ngay;
pub mod nhac_ngay;
mod o_ngay;
pub mod phan;
pub mod phong_thuy;
pub mod so_cua_toi;
pub mod tieu_luc_nham;
mod tim_kiem;
pub mod trang_chu;
pub mod tu_dien;
pub mod ve;

pub mod bieu_mau;
mod huong_dan;
pub mod que;
pub mod tam_thuc;
pub mod van_khan;

pub use dung_chung::bo_ma_may;
pub use html::Html;
pub use khung::{BoiCanh, DangNhap, Man, TaiSan};
