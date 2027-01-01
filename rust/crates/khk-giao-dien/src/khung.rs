//! Khung trang dùng chung cho mọi trang (bản D2): `<head>` (chỉ liên kết tệp, hợp CSP), thanh trên (logo,
//! `QMystic`, thanh điều hướng kính lỏng hiện từ 1024 px, cụm nút theo chuẩn chung của `QHome`), trời sao,
//! cực quang, `<main>`, thanh dưới kính lỏng (dưới 1024 px, bốn mục và "Thêm") và popover giải nghĩa.
//! Mọi bảng sổ xuống do `menu.js` mở: rê chuột, chạm hoặc bàn phím. Giọt kính nằm trong mục đang mở; chuyển trang trượt nó sang mục mới.

use crate::html::{Html, ThuocTinh};
use crate::tim_kiem::{self, Dau};

/// Một trang ngoài các mục của [`Man`] (không có trong menu và `sitemap.xml`).
#[derive(Debug)]
pub(crate) struct TrangPhu {
    /// Đường dẫn, không có `/` đầu.
    pub(crate) duong_dan: &'static str,
    /// `data-man` của `<body>`.
    pub(crate) ma: &'static str,
    pub(crate) css: &'static str,
    pub(crate) js: Option<&'static str>,
}

/// Trang báo lỗi: đăng nhập xong về Trang chủ.
const TRANG_LOI: TrangPhu = TrangPhu {
    duong_dan: "",
    ma: "loi",
    css: "css/man.css",
    js: None,
};

/// Bảng tên tài sản: tên logic (đường dẫn trong `web/giao-dien`, ví dụ `css/nen.css`) → tên băm
/// mà máy chủ phục vụ dưới `/a/` (ví dụ `nen.3f9c0a1b2d.css`).
pub trait TaiSan {
    /// Tên băm của tài sản `ten`, `None` khi không có.
    fn ten_bam(&self, ten: &str) -> Option<&str>;
}

/// Bảng tài sản cố định (dùng trong test hoặc khi đã có sẵn danh sách).
impl<const N: usize> TaiSan for [(&str, &str); N] {
    fn ten_bam(&self, ten: &str) -> Option<&str> {
        self.iter().find(|(t, _)| *t == ten).map(|(_, b)| *b)
    }
}

/// Phần đăng nhập trên thanh trên. HTML giống nhau với mọi người xem; `/auth/qid.js` đặt
/// `<html data-qid="in|out">` và CSS chọn phần được hiện.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DangNhap {
    /// Máy chủ không khai báo đăng nhập: trang không có gì thêm.
    #[default]
    Tat,
    /// Người đã đăng nhập thấy nút tài khoản, khách không thấy gì.
    NguoiDaCo,
    /// Khách thấy nút Đăng nhập, người đã đăng nhập thấy nút tài khoản.
    MoiNguoi,
}

/// Bối cảnh dựng trang: tiền tố đường dẫn (`KHK_BASE_PATH`) và bảng tài sản.
pub struct BoiCanh<'a> {
    goc: String,
    tai_san: &'a dyn TaiSan,
    dia_chi: Option<&'a str>,
    dang_nhap: DangNhap,
}

impl std::fmt::Debug for BoiCanh<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoiCanh")
            .field("goc", &self.goc)
            .finish_non_exhaustive()
    }
}

/// Số phiên bản ở chân trang, lấy lúc build từ cùng tệp mà bản phát hành và `/api/health` dùng.
const PHIEN_BAN: &str = include_str!("../../../../skills/khao-huyen-kinh/VERSION");

impl<'a> BoiCanh<'a> {
    /// `goc` là `KHK_BASE_PATH` (`""`, `"/khk"`, `"/khk/"` đều được; dấu `/` thừa bị bỏ).
    pub fn new(goc: &str, tai_san: &'a dyn TaiSan) -> Self {
        let goc = goc.trim_matches('/');
        let goc = if goc.is_empty() {
            String::new()
        } else {
            format!("/{goc}")
        };
        Self {
            goc,
            tai_san,
            dia_chi: None,
            dang_nhap: DangNhap::Tat,
        }
    }

    /// Thêm địa chỉ công khai của trang (có `/` cuối), cho nội dung mở ngoài trang như tệp lịch.
    #[must_use]
    pub fn voi_dia_chi(mut self, dia_chi: Option<&'a str>) -> Self {
        self.dia_chi = dia_chi;
        self
    }

    /// Đặt phần đăng nhập trên thanh trên.
    #[must_use]
    pub fn voi_dang_nhap(mut self, dang_nhap: DangNhap) -> Self {
        self.dang_nhap = dang_nhap;
        self
    }

    /// Phần đăng nhập của trang.
    pub fn dang_nhap(&self) -> DangNhap {
        self.dang_nhap
    }

    /// Địa chỉ công khai của trang, có `/` cuối; `None` khi máy chủ không khai báo.
    pub fn dia_chi(&self) -> Option<&str> {
        self.dia_chi
    }

    /// Tiền tố đường dẫn, không có `/` cuối (`""` hoặc `"/khk"`).
    pub fn goc(&self) -> &str {
        &self.goc
    }

    /// Liên kết tới một đường dẫn trong ứng dụng (`""` là trang đầu, `"la-so"`, `"phan/x"`).
    pub fn lien_ket(&self, duong_dan: &str) -> String {
        format!("{}/{}", self.goc, duong_dan.trim_start_matches('/'))
    }

    /// URL của một tài sản (`css/nen.css` → `/khk/a/nen.3f9c0a1b2d.css`). Tài sản không có trong
    /// bảng thì trả đường dẫn chưa băm (máy chủ trả 404, công cụ chụp ảnh báo lỗi).
    pub fn tai_san(&self, ten: &str) -> String {
        let bam = self.tai_san.ten_bam(ten).map_or_else(
            || ten.rsplit('/').next().unwrap_or(ten).to_owned(),
            str::to_owned,
        );
        format!("{}/a/{bam}", self.goc)
    }
}

/// Các trang của giao diện mới, theo thứ tự mục từ trái sang phải (hướng chuyển cảnh theo thứ tự này).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Man {
    /// `/`: Trang chủ (huy hiệu, thẻ Hôm nay, sáu ô, Trong ngày).
    TrangChu,
    /// `/la-so`: Tử Vi, Bát Tự, Sổ vận mệnh.
    LaSo,
    /// `/chon-ngay`: chọn ngày theo việc.
    ChonNgay,
    /// `/lich`: lịch tháng, lịch năm.
    Lich,
    /// `/van-khan`: văn khấn, sắm lễ.
    VanKhan,
    /// `/phong-thuy`: phong thủy.
    PhongThuy,
    /// `/tu-dien`: từ điển thuật ngữ, chữ Hán.
    TuDien,
    /// `/hoi`: Hỏi một việc.
    Hoi,
    /// `/hop-tuoi`: so tuổi hai người.
    HopTuoi,
    /// `/nhac-ngay`: nhắc rằm, lễ, giỗ bằng lịch điện thoại.
    NhacNgay,
    /// `/mong-diem`: giải mộng, điềm lạ theo giờ.
    MongDiem,
    /// `/khuon-mat`: vùng trên mặt theo tuổi và mười hai cung.
    KhuonMat,
    /// `/khoa-hoc`: nắng gió theo hướng, phiếu xem nhà, nghiên cứu nói gì, thử mù lá số.
    KhoaHoc,
    /// `/cong-cu`: Lục Hào, Mai Hoa, Tam Thức, thẻ cổ thư, các môn khác.
    CongCu,
    /// `/ve`: Về `QMystic`.
    Ve,
}

impl Man {
    /// Mọi trang, theo thứ tự mục từ trái sang phải.
    pub const TAT_CA: [Self; 15] = [
        Self::TrangChu,
        Self::LaSo,
        Self::Lich,
        Self::ChonNgay,
        Self::PhongThuy,
        Self::VanKhan,
        Self::HopTuoi,
        Self::KhuonMat,
        Self::Hoi,
        Self::MongDiem,
        Self::NhacNgay,
        Self::CongCu,
        Self::TuDien,
        Self::KhoaHoc,
        Self::Ve,
    ];

    /// Sáu mục luôn có trên thanh trên (từ 1024 px), rồi tới nút "Thêm".
    pub const TREN: [Self; 6] = [
        Self::TrangChu,
        Self::LaSo,
        Self::Lich,
        Self::ChonNgay,
        Self::PhongThuy,
        Self::VanKhan,
    ];

    /// Bốn mục đầu của thanh dưới (dưới 1024 px); mục thứ năm là "Thêm".
    pub const DOCK: [Self; 4] = [Self::TrangChu, Self::LaSo, Self::Lich, Self::ChonNgay];

    /// Các nhóm trong bảng "Thêm". Nhóm đầu đã có trên thanh trên nên chỉ hiện dưới 1024 px; dưới 1024 px
    /// bảng là một lưới liền, không ghi tên nhóm.
    pub const THEM: [(&'static str, &'static [Self]); 5] = [
        ("Mục chính", &[Self::PhongThuy, Self::VanKhan]),
        ("Xem cho người", &[Self::HopTuoi, Self::KhuonMat]),
        ("Hỏi và điềm", &[Self::Hoi, Self::MongDiem]),
        ("Tiện ích", &[Self::NhacNgay, Self::CongCu]),
        ("Tìm hiểu", &[Self::TuDien, Self::KhoaHoc, Self::Ve]),
    ];

    /// Vị trí trong thứ tự mục (0–14).
    pub fn thu_tu(self) -> usize {
        Self::TAT_CA
            .iter()
            .position(|m| *m == self)
            .unwrap_or_default()
    }

    /// Đường dẫn trong ứng dụng, không có `/` đầu (`""` cho Trang chủ).
    pub fn duong_dan(self) -> &'static str {
        match self {
            Self::TrangChu => "",
            Self::LaSo => "la-so",
            Self::ChonNgay => "chon-ngay",
            Self::Lich => "lich",
            Self::VanKhan => "van-khan",
            Self::PhongThuy => "phong-thuy",
            Self::TuDien => "tu-dien",
            Self::Hoi => "hoi",
            Self::HopTuoi => "hop-tuoi",
            Self::NhacNgay => "nhac-ngay",
            Self::MongDiem => "mong-diem",
            Self::KhuonMat => "khuon-mat",
            Self::KhoaHoc => "khoa-hoc",
            Self::CongCu => "cong-cu",
            Self::Ve => "ve",
        }
    }

    /// Trang ứng với đường dẫn (đã bỏ tiền tố, có `/` đầu): `/`, `/la-so`...
    pub fn tu_duong_dan(duong_dan: &str) -> Option<Self> {
        let d = duong_dan.strip_prefix('/')?;
        Self::TAT_CA.into_iter().find(|m| m.duong_dan() == d)
    }

    /// Mã ngắn (thuộc tính `data-man`).
    pub fn ma(self) -> &'static str {
        match self {
            Self::TrangChu => "trang-chu",
            other => other.duong_dan(),
        }
    }

    /// Tên trên thanh điều hướng và trong tiêu đề.
    pub fn ten(self) -> &'static str {
        match self {
            Self::TrangChu => "Trang chủ",
            Self::LaSo => "Lá số",
            Self::ChonNgay => "Chọn ngày",
            Self::Lich => "Lịch",
            Self::VanKhan => "Văn khấn",
            Self::PhongThuy => "Phong thủy",
            Self::TuDien => "Từ điển",
            Self::Hoi => "Hỏi một việc",
            Self::HopTuoi => "Hợp tuổi",
            Self::NhacNgay => "Nhắc ngày",
            Self::MongDiem => "Mộng và điềm",
            Self::KhuonMat => "Khuôn mặt",
            Self::KhoaHoc => "Khoa học",
            Self::CongCu => "Công cụ khác",
            Self::Ve => "Về QMystic",
        }
    }

    /// Mã biểu tượng nét trong sprite (không dùng chữ Hán làm icon).
    pub fn bieu_tuong(self) -> &'static str {
        match self {
            Self::TrangChu => "i-trangchu",
            Self::LaSo => "i-laso",
            Self::ChonNgay => "i-chonngay",
            Self::Lich => "i-lich",
            Self::VanKhan => "i-khan",
            Self::PhongThuy => "i-laban",
            Self::TuDien => "i-tracuu",
            Self::Hoi => "i-hoi",
            Self::HopTuoi => "i-hoptuoi",
            Self::NhacNgay => "i-nhac",
            Self::MongDiem => "i-mong",
            Self::KhuonMat => "i-mat",
            Self::KhoaHoc => "i-khoahoc",
            Self::CongCu => "i-congcu",
            Self::Ve => "i-ve",
        }
    }

    /// Trang nằm trong bảng "Thêm" của thanh dưới.
    pub fn trong_them_duoi(self) -> bool {
        !Self::DOCK.contains(&self)
    }

    /// Trang nằm trong bảng "Thêm" của thanh trên.
    pub fn trong_them_tren(self) -> bool {
        !Self::TREN.contains(&self)
    }

    /// Tệp CSS riêng của trang (ngoài `css/nen.css`).
    pub fn css(self) -> &'static str {
        match self {
            Self::TrangChu => "css/trang-chu.css",
            Self::LaSo => "css/la-so.css",
            Self::TuDien => "css/tu-dien.css",
            Self::Hoi | Self::MongDiem | Self::CongCu => "css/tra-cuu.css",
            Self::HopTuoi | Self::NhacNgay => "css/hop-nhac.css",
            Self::KhuonMat => "css/khuon-mat.css",
            Self::KhoaHoc => "css/khoa-hoc.css",
            Self::Ve => "css/ve.css",
            Self::ChonNgay | Self::Lich => "css/lich.css",
            Self::VanKhan => "css/van-khan.css",
            Self::PhongThuy => "css/phong-thuy.css",
        }
    }

    /// Trang có ô nhập ngày hoặc giờ (tải thêm [`JS_NGAY`]).
    fn co_o_ngay(self) -> bool {
        matches!(
            self,
            Self::LaSo
                | Self::ChonNgay
                | Self::VanKhan
                | Self::Hoi
                | Self::HopTuoi
                | Self::NhacNgay
                | Self::KhoaHoc
                | Self::CongCu
        )
    }

    /// Tệp JavaScript riêng của trang (ngoài [`JS`]), nếu có.
    pub fn js(self) -> Option<&'static str> {
        match self {
            Self::TrangChu => Some("trang-chu.js"),
            Self::LaSo => Some("la-so.js"),
            Self::TuDien => Some("tu-dien.js"),
            Self::Hoi | Self::MongDiem | Self::CongCu => Some("tra-cuu.js"),
            Self::HopTuoi | Self::NhacNgay => Some("hop-nhac.js"),
            Self::KhuonMat => Some("khuon-mat.js"),
            Self::KhoaHoc => Some("khoa-hoc.js"),
            Self::Ve => Some("ve.js"),
            Self::ChonNgay => Some("chon-ngay.js"),
            Self::Lich => Some("lich.js"),
            Self::VanKhan => Some("van-khan.js"),
            Self::PhongThuy => Some("phong-thuy.js"),
        }
    }
}

/// Sprite SVG (logo và biểu tượng nét), lấy từ bản mẫu D2.
const SPRITE: &str = include_str!("sprite.svg");

/// Icon của trang ở cỡ nhỏ (tab trình duyệt, đầu trang): âm dương không có tám quẻ, vẽ cho cỡ dưới 64 px.
const LOGO: &str = "anh/favicon.svg";

/// Icon trên iPhone, iPad (`web/static`). Đường dẫn cố định nên kèm mã phiên bản: 10 ký tự đầu của
/// SHA-256, để trình duyệt và Cloudflare không giữ hình cũ. Test `trang_chu` của `khk-web` so mã này với tệp.
const ICON_IOS: &str = "apple-touch-icon.png?v=ceac568275";

/// Tệp JavaScript của mọi trang, theo thứ tự chạy (`defer`). [`JS_DAU`] chạy riêng trong `<head>`.
pub const JS: [&str; 5] = ["menu.js", "lg.js", "core.js", "fx.js", "sky.js"];
/// Chạy trong `<head>` trước lần vẽ đầu: lựa chọn chung của các trang `QHome` rồi tới phần đặt giao diện.
/// `menu.js` và `qhome-ui.js` chép nguyên từ `qhome-network`, `contracts/header/`.
const JS_DAU: [&str; 2] = ["qhome-ui.js", "boot.js"];
/// Ô ngày, giờ dùng chung; chạy trước tệp riêng của trang.
const JS_NGAY: &str = "ngay.js";
/// Kinh luân ở hai mép: chỉ Trang chủ có (anh Quân chọn ngày 23/12/2026).
const JS_KINH_LUAN: &str = "kinh-luan.js";
/// Dữ liệu giải nghĩa tải khi người dùng chạm thuật ngữ hoặc chữ Hán đầu tiên.
pub const DU_LIEU: [(&str, &str); 2] = [
    ("data-tu-dien", "du-lieu/tu-dien.json"),
    ("data-chu-han", "du-lieu/chu-han.json"),
];

/// Biểu tượng từ sprite.
pub fn bieu_tuong(h: &mut Html, ma: &str) {
    // `href` của `<use>` là tham chiếu trong trang, mã viết sẵn.
    h.the(
        "svg",
        &[
            ("class", "ic"),
            ("aria-hidden", "true"),
            ("focusable", "false"),
        ],
        |h| {
            let href = format!("#{ma}");
            h.the("use", &[("href", &href)], |_| {});
        },
    );
}

/// Nơi đặt công tắc sáng tối: trên thanh trên chỉ có hình, chữ nằm ở `aria-label`; trong bảng cài đặt có cả chữ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChoMau {
    ThanhTren,
    BangCaiDat,
}

/// Công tắc sáng tối ba nấc, núm trượt sang nút đang chọn.
fn cong_tac_mau(h: &mut Html, cho: ChoMau) {
    let (lop, co_chu) = match cho {
        ChoMau::ThanhTren => ("seg seg-dau qh-rong", false),
        ChoMau::BangCaiDat => ("seg seg-mau", true),
    };
    h.the(
        "div",
        &[
            ("class", lop),
            ("role", "group"),
            ("aria-label", "Giao diện"),
        ],
        |h| {
            for (gia_tri, chu, hinh) in GIAO_DIEN {
                let mut tt: Vec<ThuocTinh<'_>> = vec![
                    ("type", "button"),
                    ("data-set-theme", gia_tri),
                    ("aria-pressed", "false"),
                ];
                if !co_chu {
                    tt.extend([("aria-label", chu), ("title", chu)]);
                }
                h.the("button", &tt, |h| {
                    bieu_tuong(h, hinh);
                    if co_chu {
                        h.the_chu("span", &[], chu);
                    }
                });
            }
        },
    );
}

/// Các nút chọn ngôn ngữ, mỗi ngôn ngữ một nút.
fn chon_ngon_ngu(h: &mut Html, lop: &str) {
    h.the(
        "div",
        &[
            ("class", lop),
            ("role", "group"),
            ("aria-label", "Ngôn ngữ"),
            ("translate", "no"),
        ],
        |h| {
            for (ma, ten) in NGON_NGU {
                let tt = [
                    ("type", "button"),
                    ("data-set-lang", ma),
                    ("aria-pressed", "false"),
                    ("lang", ma),
                ];
                h.the_chu("button", &tt, ten);
            }
        },
    );
}

/// Một mục sổ xuống theo khuôn của `menu.js`: nút, rồi bảng `id` nằm trong cùng khối `.qh-m`.
fn so_xuong(
    h: &mut Html,
    lop: &str,
    id: &str,
    tt_nut: &[ThuocTinh<'_>],
    trong_nut: impl FnOnce(&mut Html),
    lop_bang: &str,
    trong_bang: impl FnOnce(&mut Html),
) {
    h.the("div", &[("class", lop)], |h| {
        let mut tt: Vec<ThuocTinh<'_>> = vec![
            ("type", "button"),
            ("aria-expanded", "false"),
            ("aria-controls", id),
        ];
        tt.extend_from_slice(tt_nut);
        h.the("button", &tt, trong_nut);
        h.the("div", &[("id", id), ("class", lop_bang)], trong_bang);
    });
}

/// Giá trị, chữ, biểu tượng.
const GIAO_DIEN: [(&str, &str, &str); 3] = [
    ("auto", "Tự động", "i-tudong"),
    ("light", "Sáng", "i-sang"),
    ("dark", "Tối", "i-toi"),
];

/// Giờ mặt trời mọc, lặn hôm nay ở TP.HCM, mốc đổi màu của lựa chọn Tự động; `core.js` điền giờ.
fn gio_troi(h: &mut Html) {
    h.the("p", &[("class", "set-troi"), ("hidden", "")], |h| {
        h.the_chu("span", &[], "Tự động theo mặt trời");
        for (ma, chu, hinh) in [("moc", "Sáng từ", "i-sang"), ("lan", "Tối từ", "i-toi")] {
            h.the("span", &[("class", "set-gio")], |h| {
                bieu_tuong(h, hinh);
                h.the_chu("span", &[("class", "vh")], chu);
                h.the_chu("time", &[("data-troi", ma)], "");
            });
        }
    });
}

/// Tên mỗi ngôn ngữ viết bằng chính ngôn ngữ đó, không dịch.
const NGON_NGU: [(&str, &str); 3] = [("vi", "Tiếng Việt"), ("en", "English"), ("ja", "日本語")];

/// Lớp kính của thanh điều hướng (thấu kính rỗng cho `lg.js`).
fn than_kinh(h: &mut Html) {
    h.the(
        "span",
        &[("class", "lg__lens"), ("aria-hidden", "true")],
        |_| {},
    );
}

/// Thanh điều hướng: thanh trên (từ 1024 px, chỉ chữ) hoặc thanh dưới (dưới 1024 px, icon và chữ).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Thanh {
    Tren,
    Duoi,
}

impl Thanh {
    fn lop_muc(self) -> &'static str {
        match self {
            Self::Tren => "nt",
            Self::Duoi => "nv",
        }
    }

    fn giot(self) -> &'static str {
        match self {
            Self::Tren => "giot-tren",
            Self::Duoi => "giot",
        }
    }

    fn giot_vao(self, h: &mut Html) {
        h.the(
            "span",
            &[("class", self.giot()), ("aria-hidden", "true")],
            |_| {},
        );
    }

    /// Một mục: liên kết tới `m`; mục đang mở có `aria-current` và giọt kính.
    fn muc(self, h: &mut Html, bc: &BoiCanh<'_>, m: Man, dang_mo: Option<Man>) {
        let href = bc.lien_ket(m.duong_dan());
        let mut tt: Vec<ThuocTinh<'_>> = vec![("href", &href), ("class", self.lop_muc())];
        if Some(m) == dang_mo {
            tt.push(("aria-current", "page"));
        }
        h.the("a", &tt, |h| {
            if Some(m) == dang_mo {
                self.giot_vao(h);
            }
            match self {
                Self::Tren => {
                    h.chu(m.ten());
                }
                Self::Duoi => {
                    bieu_tuong(h, m.bieu_tuong());
                    h.the_chu("span", &[], m.ten());
                }
            }
        });
    }

    /// Nút "Thêm" và bảng của nó; nút sáng lên và mang giọt kính khi trang đang mở nằm trong bảng.
    fn them(self, h: &mut Html, bc: &BoiCanh<'_>, dang_mo: Option<Man>) {
        let (sang, lop, id) = match self {
            Self::Tren => (
                dang_mo.is_some_and(Man::trong_them_tren),
                "nt nt-them",
                "them-tren",
            ),
            Self::Duoi => (
                dang_mo.is_some_and(Man::trong_them_duoi),
                "nv nv-them",
                "them-duoi",
            ),
        };
        let lop = if sang {
            format!("{lop} is-on")
        } else {
            lop.to_owned()
        };
        so_xuong(
            h,
            "qh-m",
            id,
            &[("class", &lop)],
            |h| {
                if sang {
                    self.giot_vao(h);
                }
                match self {
                    Self::Tren => {
                        h.chu("Thêm");
                        bieu_tuong(h, "i-xuong");
                    }
                    Self::Duoi => {
                        bieu_tuong(h, "i-them");
                        h.the_chu("span", &[], "Thêm");
                    }
                }
            },
            "qh-bang pop-them",
            |h| self.bang_them(h, bc, dang_mo),
        );
    }

    /// Bảng "Thêm": thanh trên chia cột theo nhóm, có tên nhóm; thanh dưới là lưới 3 cột (icon và tên).
    fn bang_them(self, h: &mut Html, bc: &BoiCanh<'_>, dang_mo: Option<Man>) {
        let nhom = match self {
            Self::Tren => &Man::THEM[1..],
            Self::Duoi => &Man::THEM[..],
        };
        h.the("div", &[("class", "them-l")], |h| {
            for (ten, cac) in nhom {
                h.the("div", &[("class", "them-n")], |h| {
                    if self == Self::Tren {
                        h.the_chu("p", &[("class", "them-t"), ("aria-hidden", "true")], ten);
                    }
                    h.the("ul", &[("aria-label", ten)], |h| {
                        for m in *cac {
                            h.the("li", &[], |h| muc_them(h, bc, *m, dang_mo));
                        }
                    });
                });
            }
        });
    }
}

fn thanh_tren(h: &mut Html, bc: &BoiCanh<'_>, man: Option<Man>, duong_dan: &str) {
    h.the("header", &[("class", "top")], |h| {
        let ve_dau = bc.lien_ket("");
        h.the("a", &[("class", "brand"), ("href", &ve_dau)], |h| {
            let logo = bc.tai_san(LOGO);
            h.the_rong(
                "img",
                &[
                    ("class", "logo"),
                    ("src", &logo),
                    ("alt", ""),
                    ("width", "34"),
                    ("height", "34"),
                ],
            );
            h.the_chu("span", &[], "QMystic");
        });
        h.the(
            "nav",
            &[("class", "lg nav-tren"), ("aria-label", "Mục chính")],
            |h| {
                than_kinh(h);
                for m in Man::TREN {
                    Thanh::Tren.muc(h, bc, m, man);
                }
                Thanh::Tren.them(h, bc, man);
            },
        );
        h.the("div", &[("class", "qh-cum")], |h| {
            cum_bay_san(h);
            so_xuong(
                h,
                "qh-m qh-hep",
                "cai-dat",
                &[
                    ("class", "nut-tron"),
                    ("aria-label", "Cài đặt: giao diện, cỡ chữ, ngôn ngữ"),
                    ("title", "Cài đặt"),
                ],
                |h| bieu_tuong(h, "i-caidat"),
                "qh-bang pop-set",
                bang_cai_dat,
            );
            tai_khoan(h, bc, duong_dan);
        });
    });
}

/// Chữ to, sáng tối, ngôn ngữ bày sẵn khi thanh trên đủ chỗ (`.qh-rong`); hẹp hơn thì cả ba nằm trong
/// bảng cài đặt (`.qh-hep`).
fn cum_bay_san(h: &mut Html) {
    h.the_chu(
        "button",
        &[
            ("type", "button"),
            ("class", "nut-tron qh-rong"),
            ("data-chu-to", ""),
            ("aria-pressed", "false"),
            ("aria-label", "Chữ to"),
            ("title", "Chữ to"),
        ],
        "A+",
    );
    cong_tac_mau(h, ChoMau::ThanhTren);
    so_xuong(
        h,
        "qh-m qh-rong",
        "ngon-ngu",
        &[
            ("class", "nut-tron"),
            ("aria-label", "Ngôn ngữ: Tiếng Việt"),
            ("title", "Ngôn ngữ"),
        ],
        // Mã và tên ngôn ngữ đang dùng đổi theo bảng dịch.
        |h| {
            h.chu("VI");
        },
        "qh-bang pop-nn",
        |h| chon_ngon_ngu(h, "nn-ds"),
    );
}

fn bang_cai_dat(h: &mut Html) {
    h.the(
        "button",
        &[
            ("type", "button"),
            ("class", "gat"),
            ("data-chu-to", ""),
            ("aria-pressed", "false"),
        ],
        |h| {
            h.the_chu("span", &[], "Chữ to");
            h.the("i", &[("aria-hidden", "true")], |_| {});
        },
    );
    h.the_chu("p", &[("class", "lb")], "Giao diện");
    cong_tac_mau(h, ChoMau::BangCaiDat);
    gio_troi(h);
    h.the_chu("p", &[("class", "lb")], "Ngôn ngữ");
    chon_ngon_ngu(h, "seg");
}

/// Nút ngoài cùng. Khách: liên kết "Đăng nhập" (điện thoại thay bằng hình người), đăng nhập xong quay lại
/// đúng trang này. Đã đăng nhập: chữ cái đầu của tên, mở bảng tài khoản; `core.js` điền chữ, tên và email.
fn tai_khoan(h: &mut Html, bc: &BoiCanh<'_>, duong_dan: &str) {
    if bc.dang_nhap() == DangNhap::Tat {
        return;
    }
    if bc.dang_nhap() == DangNhap::MoiNguoi {
        let href = format!("/auth/login?next={}", bc.lien_ket(duong_dan));
        h.the(
            "a",
            &[
                ("class", "nut-vao qid-out"),
                ("href", &href),
                ("rel", "nofollow"),
                ("aria-label", "Đăng nhập"),
            ],
            |h| {
                h.the_chu("span", &[], "Đăng nhập");
                bieu_tuong(h, "i-nguoi");
            },
        );
    }
    so_xuong(
        h,
        "qh-m qid-in",
        "tai-khoan",
        &[
            ("class", "nut-tron nut-tk"),
            ("aria-label", "Tài khoản"),
            ("title", "Tài khoản"),
        ],
        |h| {
            h.the("span", &[("id", "tk-chu"), ("translate", "no")], |h| {
                bieu_tuong(h, "i-nguoi");
            });
        },
        "qh-bang pop-set",
        |h| bang_tai_khoan(h, bc),
    );
}

/// Bảng tài khoản; `core.js` điền tên và email.
fn bang_tai_khoan(h: &mut Html, bc: &BoiCanh<'_>) {
    h.the("p", &[("class", "tk-ai"), ("translate", "no")], |h| {
        h.the_chu("b", &[("id", "tk-ten")], "");
        h.the_chu("small", &[("id", "tk-mail"), ("class", "mu")], "");
    });
    for (duong_dan, ten) in [
        (crate::hom_nay_cua_toi::DUONG_DAN, "Hôm nay của tôi"),
        (crate::so_cua_toi::DUONG_DAN, "Sổ của tôi"),
    ] {
        let href = bc.lien_ket(duong_dan);
        h.the_chu("a", &[("class", "tk-nut tk-so"), ("href", &href)], ten);
    }
    h.the(
        "form",
        &[("method", "post"), ("action", "/auth/logout")],
        |h| {
            h.the_chu(
                "button",
                &[("type", "submit"), ("class", "tk-nut")],
                "Đăng xuất",
            );
        },
    );
}

fn dock(h: &mut Html, bc: &BoiCanh<'_>, man: Option<Man>) {
    h.the(
        "nav",
        &[("class", "lg dock"), ("aria-label", "Mục chính")],
        |h| {
            than_kinh(h);
            for m in Man::DOCK {
                Thanh::Duoi.muc(h, bc, m, man);
            }
            Thanh::Duoi.them(h, bc, man);
        },
    );
}

fn muc_them(h: &mut Html, bc: &BoiCanh<'_>, m: Man, dang_mo: Option<Man>) {
    let href = bc.lien_ket(m.duong_dan());
    let mut tt: Vec<ThuocTinh<'_>> = vec![("href", &href)];
    if Some(m) == dang_mo {
        tt.push(("aria-current", "page"));
    }
    h.the("a", &tt, |h| {
        bieu_tuong(h, m.bieu_tuong());
        h.the_chu("span", &[], m.ten());
    });
}

/// Dựng cả trang của màn `man`: khung chung bọc `noi_dung` (nội dung của `<main>`).
pub fn trang(bc: &BoiCanh<'_>, man: Man, noi_dung: impl FnOnce(&mut Html)) -> String {
    trang_rieng(bc, man, &Dau::cua(man), noi_dung)
}

/// Như [`trang`], với tiêu đề, lời mô tả và địa chỉ riêng (một bài văn khấn, lịch một năm).
pub(crate) fn trang_rieng(
    bc: &BoiCanh<'_>,
    man: Man,
    dau: &Dau<'_>,
    noi_dung: impl FnOnce(&mut Html),
) -> String {
    dung_trang(bc, Ok(man), |h| tim_kiem::ghi(h, bc, man, dau), noi_dung)
}

/// Trang ngoài các mục của menu, trong khung chung.
pub(crate) fn trang_phu(
    bc: &BoiCanh<'_>,
    tieu_de: &str,
    phu: &TrangPhu,
    noi_dung: impl FnOnce(&mut Html),
) -> String {
    let tieu_de = format!("{tieu_de} · QMystic");
    let dau = |h: &mut Html| {
        h.the_chu("title", &[], &tieu_de);
    };
    dung_trang(bc, Err(phu), dau, noi_dung)
}

/// Trang báo lỗi trong khung chung (không mục nào đang mở): trang không có (404), gửi quá nhiều yêu cầu
/// (429)... `tieu_de` là dòng tiêu đề, `thong_bao` là lời giải thích; kèm liên kết về Trang chủ.
pub fn trang_loi(bc: &BoiCanh<'_>, tieu_de: &str, thong_bao: &str) -> String {
    trang_phu(bc, tieu_de, &TRANG_LOI, |h| {
        h.the(
            "section",
            &[
                ("class", "scr man-cho man-loi"),
                ("aria-labelledby", "h-man"),
            ],
            |h| {
                h.the("div", &[("class", "tieu")], |h| {
                    h.the_chu("h1", &[("id", "h-man")], tieu_de);
                    h.the_chu("p", &[("class", "mu")], thong_bao);
                });
                let ve = bc.lien_ket("");
                h.the_chu("a", &[("class", "nut"), ("href", &ve)], "Về Trang chủ");
            },
        );
    })
}

/// Khung chung; `trang` là mục đang mở, hoặc một trang ngoài menu.
fn dung_trang(
    bc: &BoiCanh<'_>,
    trang: Result<Man, &TrangPhu>,
    dau: impl FnOnce(&mut Html),
    noi_dung: impl FnOnce(&mut Html),
) -> String {
    let man = trang.ok();
    let mut h = Html::new();
    h.chen_html_khong_thoat("<!doctype html>");
    let goc = format!("{}/", bc.goc());
    let du_lieu: Vec<(&'static str, String)> =
        DU_LIEU.iter().map(|(k, t)| (*k, bc.tai_san(t))).collect();
    let thu_tu = man.map(|m| m.thu_tu().to_string());
    let mut tt_html: Vec<ThuocTinh<'_>> = vec![("lang", "vi"), ("data-goc", &goc)];
    if let Some(tt) = &thu_tu {
        tt_html.push(("data-tt", tt));
    }
    tt_html.extend(du_lieu.iter().map(|(k, v)| (*k, v.as_str())));
    h.the("html", &tt_html, |h| {
        h.the("head", &[], |h| {
            h.the_rong("meta", &[("charset", "utf-8")]);
            h.the_rong(
                "meta",
                &[("name", "viewport"), ("content", "width=device-width, initial-scale=1, viewport-fit=cover")],
            );
            // Giữ màu của trang: boot.js đổi thành "only light" hoặc "only dark" (docs/rust/GIAO_DIEN.md § 3.5).
            h.the_rong("meta", &[("name", "color-scheme"), ("content", "light dark")]);
            h.the_rong("meta", &[("name", "darkreader-lock")]);
            dau(h);
            let logo = bc.tai_san(LOGO);
            h.the_rong("link", &[("rel", "icon"), ("type", "image/svg+xml"), ("href", &logo)]);
            let icon_ios = bc.lien_ket(ICON_IOS);
            h.the_rong("link", &[("rel", "apple-touch-icon"), ("href", &icon_ios)]);
            for css in ["css/nen.css", trang.map_or_else(|p| p.css, Man::css)] {
                let href = bc.tai_san(css);
                h.the_rong("link", &[("rel", "stylesheet"), ("href", &href)]);
            }
            for js in JS_DAU {
                h.chen_html_khong_thoat("<script src=\"");
                h.chu(&bc.tai_san(js));
                h.chen_html_khong_thoat("\"></script>");
            }
            if bc.dang_nhap() != DangNhap::Tat {
                h.chen_html_khong_thoat("<script src=\"/auth/qid.js\" defer></script>");
            }
            let kinh_luan = (man == Some(Man::TrangChu)).then_some(JS_KINH_LUAN);
            let ngay = man.is_some_and(Man::co_o_ngay).then_some(JS_NGAY);
            for js in JS.into_iter().chain(kinh_luan).chain(ngay).chain(trang.map_or_else(|p| p.js, Man::js)) {
                h.chen_html_khong_thoat("<script src=\"");
                h.chu(&bc.tai_san(js));
                h.chen_html_khong_thoat("\" defer></script>");
            }
        });
        h.the("body", &[("data-man", trang.map_or_else(|p| p.ma, Man::ma))], |h| {
            h.chen_html_khong_thoat(SPRITE);
            h.chen_html_khong_thoat(
                "<canvas id=\"troi\" aria-hidden=\"true\"></canvas>\
                 <div class=\"cuc-quang\" aria-hidden=\"true\"><i class=\"o1\"></i><i class=\"o2\"></i><i class=\"o3\"></i></div>",
            );
            if man == Some(Man::TrangChu) {
                h.chen_html_khong_thoat(
                    "<canvas class=\"kinh-luan kl-t\" aria-hidden=\"true\"></canvas><canvas class=\"kinh-luan kl-p\" aria-hidden=\"true\"></canvas>",
                );
            }
            h.the_chu("a", &[("class", "skip"), ("href", "#noi-dung")], "Vào nội dung");
            thanh_tren(h, bc, man, trang.map_or_else(|p| p.duong_dan, Man::duong_dan));
            h.the("main", &[("id", "noi-dung")], noi_dung);
            h.the_chu("footer", &[("class", "chan")], &format!("QMystic v{}", PHIEN_BAN.trim()));
            // Lời báo ngắn sau khi gửi biểu mẫu ("Đã có kết quả" hoặc lời báo lỗi), do `core.js` ghi;
            // trình đọc màn hình đọc dòng này thay vì đọc cả phần kết quả.
            h.the(
                "p",
                &[
                    ("id", "qm-tt"),
                    ("class", "vh"),
                    ("role", "status"),
                    ("aria-live", "polite"),
                ],
                |_| {},
            );
            dock(h, bc, man);
            h.the(
                "div",
                &[("id", "giai"), ("class", "giai"), ("popover", "auto"), ("role", "dialog"), ("aria-label", "Giải nghĩa")],
                |_| {},
            );
        });
    });
    h.xong()
}

/// Nút thuật ngữ có gạch chấm: chạm để xem giải nghĩa (`data-t` là tên trong từ điển).
pub(crate) fn thuat_ngu(h: &mut Html, ten: &str, chu: &str) {
    h.the_chu(
        "button",
        &[("type", "button"), ("class", "term"), ("data-t", ten)],
        chu,
    );
}

/// Nút chữ Hán: chạm để xem âm Hán Việt và nghĩa.
pub(crate) fn chu_han(h: &mut Html, han: &str, lop: &'static str) {
    h.the_chu(
        "button",
        &[
            ("type", "button"),
            ("class", lop),
            ("data-h", han),
            ("lang", "zh-Hant"),
        ],
        han,
    );
}

#[cfg(test)]
mod tests {
    use super::{BoiCanh, Man};
    use crate::man_cho;

    const BANG: [(&str, &str); 3] = [
        ("css/nen.css", "nen.0123456789.css"),
        ("core.js", "core.0123456789.js"),
        ("anh/favicon.svg", "favicon.0123456789.svg"),
    ];

    fn dung(goc: &str, man: Man) -> String {
        man_cho::trang(&BoiCanh::new(goc, &BANG), man, None)
    }

    /// Giá trị của mọi thuộc tính `ten="..."` trong trang.
    fn gia_tri<'a>(html: &'a str, ten: &str) -> Vec<&'a str> {
        let mau = format!(" {ten}=\"");
        html.match_indices(&mau)
            .filter_map(|(i, _)| {
                let dau = i + mau.len();
                html[dau..].find('"').map(|j| &html[dau..dau + j])
            })
            .collect()
    }

    #[test]
    fn du_muc_dieu_huong() {
        for man in Man::TAT_CA {
            let html = dung("", man);
            let href = gia_tri(&html, "href");
            for m in Man::TAT_CA {
                let dich = format!("/{}", m.duong_dan());
                let so = href.iter().filter(|h| **h == dich).count();
                // Mỗi thanh cùng bảng Thêm của nó có mọi trang một lần; Trang chủ còn ở logo.
                let can = 2 + usize::from(m == Man::TrangChu);
                assert_eq!(so, can, "{man:?}: liên kết tới {dich}");
            }
            assert_eq!(
                html.matches("aria-controls=\"them-").count(),
                2,
                "{man:?}: hai nút Thêm"
            );
            // Mọi nút sổ xuống trỏ đúng một bảng có trong trang.
            for id in gia_tri(&html, "aria-controls") {
                let so = html.matches(&format!(" id=\"{id}\"")).count();
                assert_eq!(so, 1, "{man:?}: bảng {id}");
            }
            for ten in [
                "Trang chủ",
                "Lá số",
                "Chọn ngày",
                "Lịch",
                "Thêm",
                "Văn khấn",
                "Hỏi một việc",
                "Về QMystic",
            ] {
                assert!(html.contains(&format!(">{ten}<")), "{man:?}: thiếu {ten}");
            }
            // Mục đang mở: aria-current một lần trên mỗi thanh (kể cả bảng Thêm của thanh).
            let hien_tai = html.matches("aria-current=\"page\"").count();
            assert_eq!(hien_tai, 2, "{man:?}: aria-current");
            // Một giọt kính trên mỗi thanh: ở mục đang mở, hoặc ở nút Thêm nếu trang nằm trong bảng.
            assert_eq!(html.matches("class=\"giot\"").count(), 1, "{man:?}");
            assert_eq!(html.matches("class=\"giot-tren\"").count(), 1, "{man:?}");
            assert!(html.contains(&format!("data-tt=\"{}\"", man.thu_tu())));
        }
        assert!(dung("", Man::Hoi).contains("class=\"nv nv-them is-on\""));
        assert!(dung("", Man::KhuonMat).contains("class=\"nt nt-them is-on\""));
        assert!(dung("", Man::Ve).contains("class=\"nt nt-them is-on\""));
        assert!(dung("", Man::VanKhan).contains("class=\"nv nv-them is-on\""));
        assert!(!dung("", Man::VanKhan).contains("nt-them is-on"));
        assert!(!dung("", Man::Lich).contains("is-on"));
    }

    #[test]
    fn lien_ket_theo_tien_to() {
        for goc in ["/khk/", "/khk", "khk"] {
            for man in Man::TAT_CA {
                let html = dung(goc, man);
                for gt in gia_tri(&html, "href")
                    .into_iter()
                    .chain(gia_tri(&html, "src"))
                {
                    assert!(
                        gt.starts_with("/khk/") || gt.starts_with('#'),
                        "{man:?} {goc}: {gt}"
                    );
                }
                assert!(html.contains("data-goc=\"/khk/\""));
                assert!(html.contains("href=\"/khk/a/nen.0123456789.css\""));
                assert!(html.contains("src=\"/khk/a/core.0123456789.js\""));
            }
        }
        let html = dung("", Man::LaSo);
        assert!(html.contains("href=\"/\""));
        assert!(html.contains("href=\"/a/nen.0123456789.css\""));
    }

    #[test]
    fn khong_co_ma_noi_tuyen() {
        for man in Man::TAT_CA {
            let html = dung("/khk/", man);
            assert!(!html.contains("<style"), "{man:?}");
            assert!(!html.contains(" style="), "{man:?}");
            assert!(!html.contains("javascript:"), "{man:?}");
            for (i, _) in html.match_indices("<script") {
                assert!(
                    html[i..].starts_with("<script src=\""),
                    "{man:?}: script không có src"
                );
            }
            for ten in ["onclick", "onload", "onerror", "oninput", "onsubmit"] {
                assert!(!html.contains(&format!(" {ten}=")), "{man:?}: {ten}");
            }
        }
    }

    #[test]
    fn trang_loi_trong_khung() {
        let html = super::trang_loi(&BoiCanh::new("/khk/", &BANG), "Không có trang này", "<x>");
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("<title>Không có trang này · QMystic</title>"));
        assert!(html.contains("&lt;x&gt;"));
        assert!(!html.contains("aria-current"), "không mục nào đang mở");
        assert!(!html.contains("data-tt="));
        assert!(html.contains("<a class=\"nut\" href=\"/khk/\">Về Trang chủ</a>"));
        assert!(html.contains("id=\"qm-tt\""));
        assert!(html.contains(&format!(
            "<footer class=\"chan\">QMystic v{}</footer>",
            super::PHIEN_BAN.trim()
        )));
    }

    #[test]
    fn duong_dan_va_thu_tu() {
        for (i, m) in Man::TAT_CA.into_iter().enumerate() {
            assert_eq!(m.thu_tu(), i);
            assert_eq!(Man::tu_duong_dan(&format!("/{}", m.duong_dan())), Some(m));
        }
        assert_eq!(Man::tu_duong_dan("/nha-cua"), None);
        assert_eq!(Man::tu_duong_dan("la-so"), None);
        // Bảng Thêm có đủ các trang không nằm trên thanh, đúng thứ tự, mỗi trang một lần.
        let them = |k: usize| -> Vec<Man> {
            let nhom = Man::THEM[k..].iter();
            nhom.flat_map(|(_, cac)| cac.iter().copied()).collect()
        };
        let con = |loc: fn(Man) -> bool| -> Vec<Man> {
            Man::TAT_CA.into_iter().filter(|m| loc(*m)).collect()
        };
        assert_eq!(them(0), con(Man::trong_them_duoi));
        assert_eq!(them(1), con(Man::trong_them_tren));
    }
}
