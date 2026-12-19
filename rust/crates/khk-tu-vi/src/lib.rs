//! Tử Vi Đẩu Số KHK: lá số gốc tất định, bản Rust của `skills/khk-tu-vi/scripts/tuvi_cli.py`.
//!
//! - Toán tử Tử Vi của engine niêm phong (Run4304-4554, Run6404) chuyển nguyên logic ở [`dong_co`];
//!   không đọc `artifact/` lúc chạy, nhưng vẫn báo đúng tên module và tệp checksum như bản Python.
//! - Tạp diệu, vòng Bác Sĩ, Tuần Triệt ở [`sao_phu`], độ sáng sao ở [`do_sang`].
//! - Âm lịch dùng [`khk_lich::am_lich`] (profile `VN_AMLICH_UTC7_V1`, 1968-2100). Ngoài phạm vi thì
//!   ngày dương bị chặn, ngày âm người xem tự nhập được chở nguyên, gắn nhãn chưa kiểm.
//! - Không đoán thay người dùng: thiếu dữ kiện thì trả lỗi có mã và câu hỏi `ask_user`.
//!
//! Đầu vào đã chuẩn hóa ([`DauVao`]); việc đọc JSON thô theo đúng cách Python làm ở lệnh `khk tu-vi`.

pub mod can_chi;
pub mod do_sang;
pub mod dong_co;
mod la_so;
pub mod sao_phu;
pub mod ten;

pub use la_so::lap_la_so;

/// Mã schema đầu ra.
pub const SCHEMA: &str = "KHK_TUVI_CLI_V1";
/// Bản phát hành của engine.
pub const RELEASE: &str = "V0.26.0-RC1";
/// Lượt engine có tệp checksum.
pub const ENGINE_RUN: i64 = 42854;
/// Các module engine bản Python kiểm checksum rồi nạp; Rust báo lại nguyên văn.
pub const ENGINE_MODULES: [&str; 7] = [
    "CURRENT_RUN4304/ZIWEI/ziwei_core.py",
    "CURRENT_RUN4354/ZIWEI/ziwei_birth_input.py",
    "CURRENT_RUN4404/ZIWEI/ziwei_natal_core.py",
    "CURRENT_RUN4454/ZIWEI/ziwei_auxiliary.py",
    "CURRENT_RUN4504/ZIWEI/ziwei_dynamic.py",
    "CURRENT_RUN4554/ZIWEI/natal_chart_engine.py",
    "CURRENT_RUN6404/ZIWEI/auxiliary_hardened.py",
];

/// Ngày sinh đưa vào là dương lịch hay âm lịch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaiLich {
    /// `solar`.
    Duong,
    /// `lunar`.
    Am,
}

impl LoaiLich {
    /// Tên trong JSON.
    pub fn ten(self) -> &'static str {
        match self {
            Self::Duong => "solar",
            Self::Am => "lunar",
        }
    }
}

/// Sinh 23:00-23:59 thì tính sang hôm sau hay giữ ngày cũ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GioTyMuon {
    /// `next_day`.
    SangHomSau,
    /// `same_day`.
    GiuNgay,
}

impl GioTyMuon {
    /// Tên trong JSON.
    pub fn ten(self) -> &'static str {
        match self {
            Self::SangHomSau => "next_day",
            Self::GiuNgay => "same_day",
        }
    }
}

/// Giới tính khi sinh (định chiều đại hạn).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GioiTinh {
    /// `M`.
    Nam,
    /// `F`.
    Nu,
}

/// Đầu vào đã chuẩn hóa (kết quả `normalize` của bản Python).
#[derive(Debug, Clone, PartialEq)]
pub struct DauVao {
    /// Loại lịch của ngày sinh.
    pub lich: LoaiLich,
    /// Năm (4 chữ số).
    pub nam: i64,
    /// Tháng (dương hoặc âm).
    pub thang: i64,
    /// Ngày.
    pub ngay: i64,
    /// Giờ 0..=23.
    pub gio: i64,
    /// Phút 0..=59.
    pub phut: i64,
    /// Tháng nhuận (chỉ với âm lịch).
    pub thang_nhuan: bool,
    /// Giới tính.
    pub gioi_tinh: GioiTinh,
    /// Quy tắc giờ Tý muộn; chỉ có khi sinh lúc 23 giờ.
    pub gio_ty_muon: Option<GioTyMuon>,
    /// Múi giờ, -12..=14.
    pub utc_offset: f64,
    /// Năm âm lịch cần xem hạn.
    pub nam_xem: Option<i128>,
    /// Sai số giờ sinh (phút).
    pub sai_so_phut: i64,
    /// Các tùy chọn bật thêm.
    pub tuy_chon: TuyChon,
}

/// Tùy chọn an thêm sao.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TuyChon {
    /// `secondary_aux_profiles`: đặt Khôi, Việt, Hỏa, Linh theo cách của người đời sau.
    pub phu_tinh_thu_cap: bool,
    /// `vn_stars`: an thêm lớp sao sách Việt.
    pub sao_sach_viet: bool,
}

/// Lỗi có mã, như `InputError` của bản Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loi {
    /// Mã lỗi.
    pub code: &'static str,
    /// Lời báo.
    pub message: String,
    /// Câu hỏi gợi ý cho người dùng.
    pub ask_user: Vec<&'static str>,
}

impl Loi {
    /// Lỗi có câu hỏi kèm theo.
    pub fn new(code: &'static str, message: impl Into<String>, ask_user: &[&'static str]) -> Self {
        Self {
            code,
            message: message.into(),
            ask_user: ask_user.to_vec(),
        }
    }
}

/// Lỗi khi lập lá số.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoiTuVi {
    /// Lỗi có mã, bản Python trả `{"ok": false, ...}`.
    CoMa(Loi),
    /// Bản Python sập với ngoại lệ chưa bắt (ví dụ ngày dân sự không có thật khi chở ngày âm
    /// ngoài phạm vi); lệnh `khk` báo `INPUT_INVALID`.
    Sap(String),
}

impl From<Loi> for LoiTuVi {
    fn from(l: Loi) -> Self {
        Self::CoMa(l)
    }
}

impl std::fmt::Display for LoiTuVi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CoMa(l) => write!(f, "{}: {}", l.code, l.message),
            Self::Sap(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for LoiTuVi {}
