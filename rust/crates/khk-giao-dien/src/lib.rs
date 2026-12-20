//! Giao diện mới của `QMystic` (bản D2: kính lỏng dưới trời sao, bố cục gần bản cũ), dựng sẵn ở máy chủ.
//!
//! Thư viện thuần: nhận dữ liệu đã tính (`serde_json::Value` của các API), trả chuỗi HTML. Không phụ
//! thuộc axum; `khk-web` định tuyến rồi gọi các hàm ở đây. Đặc tả: `docs/rust/GIAO_DIEN.md`.
//!
//! - [`html`]: bộ dựng HTML thoát chữ mặc định.
//! - [`khung`]: khung trang chung ([`khung::trang`]), [`BoiCanh`] (tiền tố `KHK_BASE_PATH`, tên tài
//!   sản đã băm), [`Man`] (mười trang theo thứ tự mục).
//! - [`trang_chu`]: Trang chủ (gồm thẻ Hôm nay và mục Trong ngày).
//! - [`la_so`]: Lá số (Tử Vi, Bát Tự, Sổ vận mệnh, hướng dẫn đọc, xuất Markdown).
//! - [`man_cho`]: khung chờ của các trang chưa dựng.
//! - [`phan`]: đoạn HTML trả cho `POST /phan/<ten>` (thông báo lỗi, khung chèn kết quả).

pub mod html;
pub mod khung;
pub mod la_so;
pub mod man_cho;
pub mod ngay;
pub mod phan;
pub mod trang_chu;

pub use html::Html;
pub use khung::{BoiCanh, Man, TaiSan};
