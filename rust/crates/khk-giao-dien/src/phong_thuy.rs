//! Màn Phong thủy (`/phong-thuy`, bản D2): toàn bộ phần phong thủy của bản cũ (`web/static/phong-thuy.js`)
//! theo thứ tự cũ, năm bước từ trên xuống cho việc mua nhà, xem hướng nhà, sửa nhà:
//!
//! 1. Người ở: năm sinh âm lịch, nam nữ, cung mệnh, Bát Trạch tám phương, ngũ hành tám phương.
//! 2. Hướng nhà: nhà đất hay chung cư (theo cửa căn hộ hoặc ban công), vòng 24 sơn, tọa hướng.
//! 3. Trong và ngoài nhà: cửa, bếp, phòng ngủ; thế đất, trong nhà, sông rạch; bồi bổ và giữ mạch
//!    (trấn yểm, khai mở long mạch có nhãn tục lệ); Thước Lỗ Ban; cửa, phòng chính, bếp.
//! 4. Thời vận: vận 20 năm và giải thích, sao năm, phi tinh Huyền Không của căn nhà (vận bàn, sơn tinh,
//!    hướng tinh, thủy pháp, sao tháng, các cách như hợp thập, tam ban, đả kiếp).
//! 5. Tổng hợp và cách sửa: điều sách nói kỵ, hợp, ghi lại, tục lệ; so 2–3 căn; tải .md, in.
//!
//! Trang (`GET`) chỉ có biểu mẫu và danh mục không có dữ liệu cá nhân ([`trang`]); kết quả đi bằng
//! `POST /phan/phong-thuy` ([`doan`]) , `POST /phan/phong-thuy-thuoc` ([`doan_thuoc`])
//! và `POST /phan/phong-thuy-bep` ([`doan_bep`]).
//! [`vao`] đọc biểu mẫu và lập thân yêu cầu cho các phép tính; `khk-web` gọi phép tính rồi gọi các hàm
//! dựng ở đây. Chỉ kể điều sách nói, không chấm nhà, không cộng điểm.

mod bep;
mod chung;
mod doan;
mod quet;
mod thuoc;
mod trang;
pub mod vao;
mod xuat;

pub use bep::{VaoBep, doan as doan_bep};
pub use doan::{KetQua, NgayLap, doan};
pub use thuoc::doan as doan_thuoc;
pub use trang::{DanhMuc, trang};

#[cfg(test)]
mod tests;
