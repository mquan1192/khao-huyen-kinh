//! Chỗ để các tệp nguồn và tệp sinh ra, tính từ gốc repo.

/// Sổ nguồn cổ thư.
pub(crate) const WORKS: &str = "du-lieu/so-nguon/works.yaml";
/// Thư mục kinh điển (sách nền, chưa trích vào phép tính).
pub(crate) const THU_MUC: &str = "du-lieu/so-nguon/thu_muc.yaml";
/// Bảng đối chiếu chéo giữa các sách.
pub(crate) const DOI_CHIEU: &str = "du-lieu/so-nguon/doi_chieu.yaml";
/// Sổ sách đã đọc, có phiếu.
pub(crate) const DOC_SACH: &str = "du-lieu/so-nguon/doc_sach_tong_hop.json";
/// Sổ phụ: sách đọc tay.
pub(crate) const DOC_TAY: &str = "du-lieu/so-nguon/doc_sach_bo_sung.yaml";
/// Nguồn ngoài cổ thư.
pub(crate) const NGUON_KHAC: &str = "du-lieu/so-nguon/nguon_khac.yaml";
/// Kho tri thức: thẻ, phong thủy, văn khấn, Lục Nhâm.
pub(crate) const TRI_THUC: &str = "du-lieu/tri-thuc";
/// Từ điển và bảng chữ Hán.
pub(crate) const TU_DIEN: &str = "du-lieu/tu-dien";

/// JSON nhúng vào `khk-tri-thuc`.
pub(crate) const RA_TRI_THUC: &str = "rust/crates/khk-tri-thuc/du_lieu";
/// Thẻ lời sách của Sổ vận mệnh.
pub(crate) const RA_THE: &str = "rust/crates/khk-van-menh/src/the_sach.rs";
/// JSON nhúng vào giao diện.
pub(crate) const RA_GIAO_DIEN: &str = "web/giao-dien/du-lieu";
/// KB của dự án.
pub(crate) const KB: &str = "kb/khk/du-an";
/// Số phiên bản phát hành.
pub(crate) const VERSION: &str = "skills/khao-huyen-kinh/VERSION";
/// Bản đọc được của bảng đối chiếu.
pub(crate) const RA_DOI_CHIEU: &str = "docs/DOI_CHIEU_SACH.md";
