//! Các trang: dựng ở máy chủ bằng `khk-giao-dien`, tài sản băm tên ở
//! `/a/*`, đoạn HTML ở `POST /phan/<ten>`.
//!
//! - `GET /` và các trang khác của [`Man::TAT_CA`] (`/la-so`, `/chon-ngay`, `/lich`...): trang HTML, `ETag` theo nội dung,
//!   `Cache-Control: no-cache`. Thẻ Hôm nay của Trang chủ tính như `GET /api/hom-nay` và `GET /api/lich-ngay`.
//! - `GET /a/<tên băm>`: tài sản nén sẵn (xem [`crate::tai_san`]).
//! - `POST /phan/<ten>`: thân `application/x-www-form-urlencoded`; đi qua cùng các lớp phòng vệ với
//!   `POST /api/*` (mã truy cập, giới hạn theo IP và trần chung, giới hạn thân, thời gian chờ, bộ đệm
//!   kết quả). Có header `X-KHK-Phan: 1` (biểu mẫu gửi bằng `fetch`) thì trả đoạn HTML; không có
//!   (biểu mẫu gửi thẳng, không JavaScript) thì trả cả trang của màn có đoạn đó ở chỗ kết quả.
//!   Phép tính báo lỗi thì trả 422 như `/api/*` và không giữ trong bộ đệm.
//! - Trang và đoạn HTML nén lúc gửi theo `Accept-Encoding` (brotli mức 5 hoặc gzip mức 6, thân từ
//!   1 KB), kèm `Vary: Accept-Encoding`.
//! - Đường dẫn của trang có `/` cuối: 308 sang đường dẫn chuẩn. `GET /phan/<ten>`: 303 về trang của
//!   màn. Trang không có và lỗi (429...) khi trình duyệt xin HTML: trang báo lỗi trong khung chung.

mod ngay_lich;

use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::response::Response;
use khk_giao_dien::phan as doan;
use khk_giao_dien::trang_chu::{self, TrangChu};
use khk_giao_dien::{BoiCanh, DangNhap, Man, hom_nay_cua_toi, khung, man_cho, so_cua_toi};
use khk_lich::thoi_gian::{Moc, Ngay};
use khk_ngon_ngu::Ngu;
use serde_json::Value;

use super::{ASSET_CACHE, BoDem, GioiHanLoai, US_PER_HOUR, YeuCau, chan, log, unquote};
use crate::api::{ApiError, Loi};
use crate::ghep::{Chay, lich_ngay, xem_ngay};
use crate::tai_san::{self, BangTaiSan, MaHoa};
use crate::tinh;

mod tra_cuu;

const HTML_CTYPE: &str = "text/html; charset=utf-8";
const FORM_CTYPE: &str = "application/x-www-form-urlencoded";
/// Số ngày tính trước cho mục "Sắp tới" của Hôm nay.
const SAP_TOI_NGAY: i64 = 45;

/// Một biểu mẫu đã đọc: các cặp (tên, giá trị) theo thứ tự gửi.
pub(crate) type BieuMau = Vec<(String, String)>;

/// Đoạn đã tính: HTML và mã trạng thái.
#[derive(Debug)]
pub(crate) struct Doan {
    /// 200, hoặc 422 khi phép tính báo lỗi mà đoạn vẫn có phần để hiện (lời báo lỗi dựng riêng của
    /// màn, các phần khác của Phong thủy). Chỉ đoạn 200 vào bộ đệm.
    pub(crate) ma: u16,
    pub(crate) html: String,
}

impl Doan {
    /// Đoạn tính xong.
    pub(crate) fn ok(html: String) -> Self {
        Self { ma: 200, html }
    }

    /// Đoạn có lời báo lỗi của phép tính (422 như `/api/*`).
    pub(crate) fn loi(html: String) -> Self {
        Self { ma: 422, html }
    }
}

/// Một đoạn HTML trả cho `POST /phan/<ten>`.
#[derive(Debug)]
pub(crate) struct Phan {
    /// Tên trong đường dẫn.
    pub(crate) ten: &'static str,
    /// Màn chứa đoạn (trang trả về khi biểu mẫu gửi không có JavaScript).
    pub(crate) man: Man,
    /// Phép tính: biểu mẫu, bối cảnh dựng trang, ngày hiện tại (giờ Việt Nam) → đoạn HTML.
    pub(crate) tinh: fn(&BieuMau, &BoiCanh<'_>, Ngay) -> Result<Doan, Loi>,
}

pub(super) mod hop_nhac;
mod khoa_hoc;
mod la_so;
mod phong_thuy;

/// Các đoạn của giao diện mới. R4b–R4e thêm đoạn của màn mình vào đây.
const PHAN: &[Phan] = &[
    // R4b: Lá số.
    la_so::LA_SO,
    la_so::SO,
    // R4d: Phong thủy.
    Phan {
        ten: "phong-thuy",
        man: Man::PhongThuy,
        tinh: |f, bc, ngay| Ok(phong_thuy::tinh(f, bc, ngay)),
    },
    Phan {
        ten: "phong-thuy-thuoc",
        man: Man::PhongThuy,
        tinh: |f, bc, ngay| Ok(phong_thuy::tinh_thuoc(f, bc, ngay)),
    },
    Phan {
        ten: "phong-thuy-bep",
        man: Man::PhongThuy,
        tinh: |f, bc, ngay| Ok(phong_thuy::tinh_bep(f, bc, ngay)),
    },
];

#[cfg(test)]
const PHAN_THU: &[Phan] = &[Phan {
    ten: "thu",
    man: Man::Hoi,
    tinh: |f, _, _| {
        let x = f
            .iter()
            .find(|(k, _)| k == "x")
            .map_or("", |(_, v)| v.as_str());
        if x == "loi" {
            return Err(ApiError::new(422, "THU", "lỗi <thử>").into());
        }
        let mut h = khk_giao_dien::Html::new();
        h.the_chu("p", &[("class", "thu")], x);
        Ok(Doan::ok(h.xong()))
    },
}];
#[cfg(not(test))]
const PHAN_THU: &[Phan] = &[];

fn tim_phan(ten: &str) -> Option<&'static Phan> {
    PHAN.iter()
        .chain(ngay_lich::PHAN)
        .chain(PHAN_THU)
        .chain(tra_cuu::PHAN_TRA_CUU)
        .chain(hop_nhac::PHAN)
        .chain(khoa_hoc::PHAN)
        .find(|p| p.ten == ten)
}

/// Đọc thân `application/x-www-form-urlencoded`.
pub(crate) fn doc_bieu_mau(raw: &[u8]) -> BieuMau {
    let s = String::from_utf8_lossy(raw);
    s.split('&')
        .filter(|c| !c.is_empty())
        .map(|cap| {
            let (k, v) = cap.split_once('=').unwrap_or((cap, ""));
            (unquote(&k.replace('+', " ")), unquote(&v.replace('+', " ")))
        })
        .collect()
}

fn ngay_iso(s: &str) -> Option<Ngay> {
    let so = |a: usize, b: usize| s.get(a..b)?.parse::<u32>().ok();
    (s.len() == 10).then_some(())?;
    Some(Ngay {
        nam: i32::try_from(so(0, 4)?).ok()?,
        thang: so(5, 7)?,
        ngay: so(8, 10)?,
    })
}

/// Dữ liệu và HTML của màn Hôm nay cho canh giờ chứa `t` (giờ Việt Nam, đã bỏ giây).
fn dung_trang_chu(
    may: &super::May,
    t: Moc,
    goc: &str,
    dia_chi: Option<&str>,
    dang_nhap: DangNhap,
) -> Result<String, Loi> {
    let the = may.hom_nay.lay(t, Chay)?;
    let ngay = the["slot"]["date"]
        .as_str()
        .and_then(ngay_iso)
        .ok_or(Loi::NoiBo("KeyError"))?;
    // Ô Ngày và mục "Sắp tới" là phần thêm: tính lỗi (ngoài khoảng năm) thì màn vẫn hiện, bỏ ô đó.
    let lich = lich_ngay::lay(ngay, Chay, &may.ghep.lich_ngay, &may.ghep.lich_thang).ok();
    let chi: String = the["ganzhi"]["day"]["han"]
        .as_str()
        .and_then(|h| h.chars().nth(1))
        .map(String::from)
        .ok_or(Loi::NoiBo("KeyError"))?;
    let gio = xem_ngay::gio_trong_ngay(&chi);
    let sap_toi = khk_tri_thuc::van_khan::sap_toi(ngay, SAP_TOI_NGAY).unwrap_or_default();
    let bc = BoiCanh::new(goc, &BangTaiSan)
        .voi_dia_chi(dia_chi)
        .voi_dang_nhap(dang_nhap);
    Ok(trang_chu::trang(
        &bc,
        &TrangChu {
            the: &the,
            lich: lich
                .as_ref()
                .filter(|l| l.get("ok") == Some(&Value::Bool(true))),
            gio: &gio,
            sap_toi: &sap_toi,
        },
    ))
}

/// Lời của trang báo lỗi: 404 có lời riêng (lời của `ApiError` trùng tiêu đề); mã khác dùng lời báo.
fn loi_trang(ma: u16, thong_bao: &str) -> String {
    if ma == 404 {
        "Địa chỉ này không có trên QMystic. Chọn một mục ở thanh điều hướng.".to_owned()
    } else {
        thanh_cau(thong_bao)
    }
}

/// Tiêu đề trang báo lỗi theo mã trạng thái.
fn tieu_de_loi(ma: u16) -> &'static str {
    match ma {
        404 => "Không có trang này",
        429 => "Gửi quá nhiều yêu cầu",
        503 => "Máy chủ đang bận",
        _ => "Chưa mở được trang",
    }
}

/// Chữ đầu viết hoa, thêm dấu chấm cuối (lời báo của `ApiError` viết thường, không chấm).
fn thanh_cau(s: &str) -> String {
    let mut c = s.chars();
    let mut ra: String = c
        .next()
        .map_or_else(String::new, |d| d.to_uppercase().chain(c).collect());
    if !ra.ends_with('.') {
        ra.push('.');
    }
    ra
}

impl YeuCau<'_> {
    pub(super) fn boi_canh(&self) -> BoiCanh<'_> {
        BoiCanh::new(&self.cfg().base_path, &BangTaiSan)
            .voi_dia_chi(self.dia_chi_mo())
            .voi_dang_nhap(self.kieu_dang_nhap())
    }

    pub(super) fn kieu_dang_nhap(&self) -> DangNhap {
        match &self.cfg().dang_nhap {
            None => DangNhap::Tat,
            Some(d) if d.nut_khach => DangNhap::MoiNguoi,
            Some(_) => DangNhap::NguoiDaCo,
        }
    }

    /// Địa chỉ công khai để dựng trang trên luồng khác.
    fn dia_chi_rieng(&self) -> Option<String> {
        self.dia_chi_mo().map(str::to_owned)
    }

    /// Trình duyệt xin HTML (điều hướng thường, không phải `fetch` lấy JSON).
    pub(super) fn xin_html(&self) -> bool {
        self.header("accept")
            .is_some_and(|a| a.to_ascii_lowercase().contains("text/html"))
    }

    /// Gửi HTML dựng lúc chạy: nén theo `Accept-Encoding`; `Vary` có `Cookie` vì ngôn ngữ
    /// chọn bằng cookie. `etag` (của bản gốc) có thì thêm hậu tố theo mã hóa như tài sản, và `If-None-Match` khớp bản nào cũng trả 304.
    fn gui_html(
        &self,
        status: u16,
        html: String,
        cache: &'static str,
        etag: Option<String>,
    ) -> (u16, Response) {
        let ma = tai_san::chon_dong(self.header("accept-encoding").as_deref(), html.len());
        let mut them = vec![
            ("cache-control", cache.to_owned()),
            ("vary", "Accept-Encoding, Cookie".to_owned()),
        ];
        if let Some(etag) = etag {
            let goc = etag.trim_matches('"');
            let the = |m: MaHoa| format!("\"{goc}{}\"", m.hau_to());
            let inm = self.header("if-none-match");
            them.push(("etag", the(ma)));
            if status == 200
                && [MaHoa::Goc, MaHoa::Gzip, MaHoa::Brotli]
                    .into_iter()
                    .any(|m| tinh::etag_khop(inm.as_deref(), &the(m)))
            {
                return (304, self.khong_doi(&them));
            }
        }
        let (ma, than) = tai_san::nen(ma, html.into_bytes());
        if let Some(enc) = ma.ten() {
            them.push(("content-encoding", enc.to_owned()));
        }
        (
            status,
            self.gui(status, Bytes::from(than), HTML_CTYPE, &them),
        )
    }

    /// Ngôn ngữ người xem chọn (cookie `qm_lang` do `core.js` ghi); `None` là tiếng Việt.
    fn ngu(&self) -> Option<Ngu> {
        self.header("cookie")?
            .split(';')
            .find_map(|c| c.trim().strip_prefix("qm_lang="))
            .and_then(Ngu::tu_ma)
    }

    /// HTML theo ngôn ngữ người xem chọn. Bản dịch giữ trong bộ đệm kết quả theo nội dung gốc.
    fn dich(&self, html: String) -> String {
        let Some(ngu) = self.ngu() else { return html };
        let dem = &self.may.bo_dem;
        let khoa = BoDem::khoa("ngon-ngu", ngu.ma(), html.as_bytes());
        if let Some((_, than)) = khoa.as_ref().and_then(|k| dem.lay(k, self.may.now())) {
            return String::from_utf8_lossy(&than).into_owned();
        }
        let ra = khk_ngon_ngu::dich_html(&html, ngu);
        if let Some(k) = &khoa {
            dem.dat(k, 200, Bytes::from(ra.clone()), self.may.now());
        }
        ra
    }

    /// Trang HTML: `ETag` theo nội dung, `If-None-Match` khớp thì 304.
    fn gui_trang(&self, status: u16, html: String) -> (u16, Response) {
        let html = self.dich(html);
        let etag = tinh::etag_cua(html.as_bytes());
        self.gui_html(status, html, "no-cache", Some(etag))
    }

    /// Đoạn HTML cho `fetch` và trang có kết quả: không giữ ở trình duyệt.
    fn gui_doan(&self, status: u16, html: String) -> (u16, Response) {
        self.gui_html(status, self.dich(html), "no-store", None)
    }

    /// Đoạn HTML riêng của người đang đăng nhập: như [`Self::gui_doan`] nhưng bản dịch không vào bộ đệm chung.
    pub(super) fn gui_doan_rieng(&self, html: String) -> (u16, Response) {
        let html = match self.ngu() {
            Some(ngu) => khk_ngon_ngu::dich_html(&html, ngu),
            None => html,
        };
        self.gui_html(200, html, "no-store", None)
    }

    /// Trang báo lỗi (404, 429...) cho trình duyệt xin HTML ở giao diện mới.
    pub(super) fn trang_loi(&self, e: Loi) -> (u16, Response) {
        let (status, thong_bao) = match e {
            Loi::Api(a) => (a.status, a.message),
            Loi::NoiBo(ten) => {
                log(&format!("ERROR {} {} {ten}", self.method, self.duong_dan));
                (500, "máy chủ gặp lỗi, thử lại sau".to_owned())
            }
        };
        let html = khung::trang_loi(
            &self.boi_canh(),
            tieu_de_loi(status),
            &loi_trang(status, &thong_bao),
        );
        self.gui_doan(status, html)
    }

    /// Chuyển hướng tới `duong_dan` (đã bỏ tiền tố), giữ query string.
    fn chuyen(&self, status: u16, duong_dan: &str) -> (u16, Response) {
        let mut loc = self.boi_canh().lien_ket(duong_dan);
        if !self.query.is_empty() {
            loc = format!("{loc}?{}", self.query);
        }
        (
            status,
            self.gui(
                status,
                Bytes::new(),
                "text/plain; charset=utf-8",
                &[("location", loc)],
            ),
        )
    }

    /// `GET` ngoài `/api/*`; `duong_dan` đã bỏ tiền tố `KHK_BASE_PATH`.
    pub(super) async fn giao_dien_get(&self, duong_dan: &str) -> Result<(u16, Response), Loi> {
        let khong_co = || Loi::from(ApiError::new(404, "NOT_FOUND", "không có trang này"));
        if let Some(ten) = duong_dan.strip_prefix("/a/") {
            return self.tai_san(ten).ok_or_else(khong_co);
        }
        if let Some(r) = self.tep_tim_kiem(duong_dan) {
            return r.map(|r| (200, r));
        }
        let Some(man) = Man::tu_duong_dan(duong_dan) else {
            // `/la-so/` → `/la-so` (308 giữ phương thức); `/` cuối của Trang chủ đã là đường dẫn chuẩn.
            if let Some(m) = duong_dan
                .strip_suffix('/')
                .filter(|d| d.len() > 1)
                .and_then(Man::tu_duong_dan)
            {
                return Ok(self.chuyen(308, m.duong_dan()));
            }
            // Địa chỉ của kết quả vừa gửi không có JavaScript (tải lại, quay lại): về trang của màn.
            if let Some(p) = duong_dan.strip_prefix("/phan/").and_then(tim_phan) {
                return Ok(self.chuyen(303, p.man.duong_dan()));
            }
            if self.cfg().dang_nhap.is_some()
                && duong_dan.strip_prefix('/') == Some(so_cua_toi::DUONG_DAN)
            {
                return Ok(self.gui_trang(200, so_cua_toi::trang(&self.boi_canh())));
            }
            if self.cfg().dang_nhap.is_some()
                && duong_dan.strip_prefix('/') == Some(hom_nay_cua_toi::DUONG_DAN)
            {
                return Ok(self.gui_trang(200, self.trang_hom_nay_cua_toi().await?));
            }
            // Trang của giao diện cũ (`/index.html`, thẻ nhúng `/hom-nay.html`) → Trang chủ. `web/static` còn
            // favicon và `/assets/*` (font, logo cho dashboard qhome.cloud, có CORS).
            if matches!(duong_dan, "/index.html" | "/hom-nay.html") {
                return Ok(self.chuyen(308, Man::TrangChu.duong_dan()));
            }
            return self.tinh(duong_dan).map_err(|_| khong_co());
        };
        let html = match man {
            Man::TrangChu => self.trang_chu().await?,
            Man::PhongThuy => phong_thuy::trang(&self.boi_canh(), self.hom_nay().nam, None)?,
            Man::ChonNgay | Man::Lich | Man::VanKhan => {
                let (ma, html) = self.trang_ngay_lich(man).await?;
                return Ok(self.gui_trang(ma, html));
            }
            m => self
                .trang_tra_cuu(m, "", None)
                .unwrap_or_else(|| self.trang_man(m, None)),
        };
        Ok(self.gui_trang(200, html))
    }

    /// Trang của một màn (trừ Trang chủ); `ket_qua` là đoạn chèn vào chỗ kết quả (biểu mẫu gửi không có
    /// JavaScript).
    fn trang_man(&self, man: Man, ket_qua: Option<&str>) -> String {
        let bc = self.boi_canh();
        match man {
            Man::LaSo => khk_giao_dien::la_so::trang(&bc, self.hom_nay().nam, ket_qua),
            Man::HopTuoi => khk_giao_dien::hop_tuoi::trang(&bc, ket_qua),
            Man::NhacNgay => khk_giao_dien::nhac_ngay::trang(&bc, ket_qua),
            Man::PhongThuy => phong_thuy::trang(&bc, self.hom_nay().nam, ket_qua)
                .unwrap_or_else(|_| man_cho::trang(&bc, man, ket_qua)),
            m => man_cho::trang(&bc, m, ket_qua),
        }
    }

    async fn trang_chu(&self) -> Result<String, Loi> {
        let us = self.bay_gio() + 7 * US_PER_HOUR;
        let t = Moc::tu_micro(us - us.rem_euclid(60_000_000));
        let may = Arc::clone(&self.may_arc);
        let goc = self.cfg().base_path.clone();
        let dia_chi = self.dia_chi_rieng();
        let dang_nhap = self.kieu_dang_nhap();
        chan(move || dung_trang_chu(&may, t, &goc, dia_chi.as_deref(), dang_nhap)).await
    }

    fn tai_san(&self, ten_bam: &str) -> Option<(u16, Response)> {
        let t = tai_san::tim(ten_bam)?;
        // `?nn=en-<dấu bảng>`: tệp có chữ, trang tiếng Anh và tiếng Nhật gọi bản đã dịch.
        if let Some(ngu) = super::qs_dau(&self.query, "nn")
            .and_then(|n| Ngu::tu_ma(n.split('-').next().unwrap_or("")))
            && let Some(than) = tai_san::da_dich(t, ngu)
        {
            return Some(self.tai_san_dich(t, &than));
        }
        let (ma, than) = t.chon(self.header("accept-encoding").as_deref());
        let mut them = vec![
            ("cache-control", ASSET_CACHE.to_owned()),
            ("vary", "Accept-Encoding".to_owned()),
            ("etag", t.etag(ma)),
        ];
        let inm = self.header("if-none-match");
        if t.moi_etag()
            .iter()
            .any(|e| tinh::etag_khop(inm.as_deref(), e))
        {
            return Some((304, self.khong_doi(&them)));
        }
        if let Some(enc) = ma.ten() {
            them.push(("content-encoding", enc.to_owned()));
        }
        let ctype = tinh::content_type(t.ten_bam);
        Some((200, self.gui(200, Bytes::from_static(than), &ctype, &them)))
    }

    /// Bản đã dịch của một tài sản: nén lúc gửi, giữ một năm như bản gốc (địa chỉ có dấu của bảng dịch).
    fn tai_san_dich(&self, t: &tai_san::TaiSanNhung, than: &[u8]) -> (u16, Response) {
        let ma = tai_san::chon_dong(self.header("accept-encoding").as_deref(), than.len());
        let mut them = vec![
            ("cache-control", ASSET_CACHE.to_owned()),
            ("vary", "Accept-Encoding".to_owned()),
        ];
        let (ma, than) = tai_san::nen(ma, than.to_vec());
        if let Some(enc) = ma.ten() {
            them.push(("content-encoding", enc.to_owned()));
        }
        let ctype = tinh::content_type(t.ten_bam);
        (200, self.gui(200, Bytes::from(than), &ctype, &them))
    }

    /// `POST /phan/<ten>`.
    pub(super) async fn phan_post(&mut self, ten: &str, than: Body) -> (u16, Response) {
        let la_doan = self.header("x-khk-phan").as_deref() == Some("1");
        let man = tim_phan(ten).map(|p| p.man);
        // Biểu mẫu vừa gửi, giữ lại khi thiếu mã để ô nhập mã gửi lại đủ các ô (không có JS).
        let mut giu: Option<BieuMau> = None;
        let mut thong_bao_loi = None;
        let (status, html) = match self.phan_tinh(ten, than, &mut giu).await {
            // Tệp lịch tải về: trả thẳng nội dung, không bọc trang.
            Ok(Doan { ma: 200, html }) if ten == hop_nhac::TEP => {
                let them = [
                    ("cache-control", "no-store".to_owned()),
                    (
                        "content-disposition",
                        "inline; filename=\"qmystic-nhac-ngay.ics\"".to_owned(),
                    ),
                ];
                let r = self.gui(
                    200,
                    Bytes::from(html),
                    "text/calendar; charset=utf-8",
                    &them,
                );
                return (200, r);
            }
            Ok(Doan { ma, html }) => (ma, html),
            Err(e) => {
                let (status, thong_bao) = match e {
                    Loi::Api(a) => (a.status, a.message),
                    Loi::NoiBo(ten_loi) => {
                        log(&format!(
                            "ERROR {} {} {ten_loi}",
                            self.method, self.duong_dan
                        ));
                        (500, "máy chủ gặp lỗi, thử lại sau".to_owned())
                    }
                };
                let html = if status == 401 {
                    let action = self.boi_canh().lien_ket(&format!("phan/{ten}"));
                    let o_an = if la_doan {
                        Vec::new()
                    } else {
                        giu.unwrap_or_default()
                    };
                    doan::can_ma(&thong_bao, &action, &o_an)
                } else {
                    doan::loi(&thong_bao)
                };
                thong_bao_loi = Some(thong_bao);
                (status, html)
            }
        };
        match man {
            Some(m) if !la_doan => {
                let bc = self.boi_canh();
                let trang = ngay_lich::trang_voi_ket_qua(&bc, m, &html, self.hom_nay().nam)
                    .or_else(|| self.trang_tra_cuu(m, ten, Some(&html)))
                    .unwrap_or_else(|| self.trang_man(m, Some(&html)));
                self.gui_doan(status, trang)
            }
            // Tên lạ, gửi không có JS: trang báo lỗi thay vì một đoạn rời.
            None if !la_doan && self.xin_html() => {
                let thong_bao = thong_bao_loi.unwrap_or_default();
                let html = khung::trang_loi(
                    &self.boi_canh(),
                    tieu_de_loi(status),
                    &loi_trang(status, &thong_bao),
                );
                self.gui_doan(status, html)
            }
            _ => self.gui_doan(status, html),
        }
    }

    async fn phan_tinh(
        &mut self,
        ten: &str,
        than: Body,
        giu: &mut Option<BieuMau>,
    ) -> Result<Doan, Loi> {
        self.gioi_han(GioiHanLoai::YeuCau)?;
        let phan = tim_phan(ten)
            .ok_or_else(|| ApiError::new(404, "NOT_FOUND", "không có đường dẫn này"))?;
        let raw = self
            .doc_than_kieu(
                than,
                FORM_CTYPE,
                "Content-Type phải là application/x-www-form-urlencoded",
            )
            .await?;
        let mut bieu_mau = doc_bieu_mau(&raw);
        // Mã truy cập: header hoặc ?token như /api/*, hoặc ô "ma" của biểu mẫu (gửi không có JS).
        let ma_form = bieu_mau
            .iter()
            .position(|(k, _)| k == "ma")
            .map(|i| bieu_mau.remove(i).1);
        let ma = self.ma_gui();
        let ma = if ma.is_empty() {
            ma_form.unwrap_or_default()
        } else {
            ma
        };
        if !self.duoc_phep_ma(&ma)? {
            *giu = Some(bieu_mau);
            return Err(ApiError::new(401, "UNAUTHORIZED", "cần mã truy cập").into());
        }
        self.gioi_han(GioiHanLoai::PhepTinh)?;
        let may = self.may;
        let hom_nay = self.hom_nay();
        // Khóa bộ đệm: ngày hiện tại (đoạn có thể tính theo "hôm nay") rồi các ô của biểu mẫu.
        let mut khoa_raw = format!(
            "{:04}-{:02}-{:02}\0",
            hom_nay.nam, hom_nay.thang, hom_nay.ngay
        )
        .into_bytes();
        for (k, v) in &bieu_mau {
            khoa_raw.extend_from_slice(&[k.as_bytes(), b"=", v.as_bytes(), b"\0"].concat());
        }
        let khoa = BoDem::khoa(&format!("phan/{ten}"), "html", &khoa_raw);
        if let Some(k) = &khoa
            && let Some((200, than)) = may.bo_dem.lay(k, may.now())
        {
            return Ok(Doan::ok(String::from_utf8_lossy(&than).into_owned()));
        }
        if !may.gioi_han_chung.cho("*", may.now()) {
            Self::bao_an_ninh("RATE_LIMIT_GLOBAL", &self.ip());
            return Err(ApiError::new(503, "BUSY", "máy chủ đang bận, thử lại sau ít phút").into());
        }
        let goc = self.cfg().base_path.clone();
        let dia_chi = self.cfg().dia_chi_trang.clone();
        let dang_nhap = self.kieu_dang_nhap();
        let tinh = phan.tinh;
        let doan = self
            .tinh_gioi_han(move || {
                let bc = BoiCanh::new(&goc, &BangTaiSan)
                    .voi_dia_chi(dia_chi.as_deref())
                    .voi_dang_nhap(dang_nhap);
                tinh(&bieu_mau, &bc, hom_nay)
            })
            .await?;
        // Chỉ giữ kết quả tính xong; đoạn có lời báo lỗi (422) tính lại mỗi lần như `/api/*`.
        if let Some(k) = &khoa
            && doan.ma == 200
        {
            may.bo_dem
                .dat(k, 200, Bytes::from(doan.html.clone()), may.now());
        }
        Ok(doan)
    }
}

#[cfg(test)]
mod tests {
    use super::{doc_bieu_mau, ngay_iso, tim_phan};

    #[test]
    fn bieu_mau() {
        assert_eq!(
            doc_bieu_mau(b"x=a+b%26c&y=&z&ma=%31"),
            vec![
                ("x".to_owned(), "a b&c".to_owned()),
                ("y".to_owned(), String::new()),
                ("z".to_owned(), String::new()),
                ("ma".to_owned(), "1".to_owned()),
            ]
        );
        assert_eq!(doc_bieu_mau(b"").len(), 0);
    }

    #[test]
    fn ngay() {
        assert_eq!(
            ngay_iso("2026-12-19").map(|n| (n.nam, n.thang, n.ngay)),
            Some((2026, 12, 19))
        );
        assert!(ngay_iso("2026-12-1").is_none());
        assert!(tim_phan("thu").is_some());
        assert!(tim_phan("khong-co").is_none());
    }
}

/// `POST /phan/*` qua HTTP thật (đoạn thử `thu` chỉ có khi chạy test của crate).
#[cfg(test)]
mod tests_phan {
    use std::collections::HashMap;
    use std::io::{Read as _, Write as _};
    use std::net::TcpStream;
    use std::sync::Arc;

    use crate::{CauHinh, May};

    fn mo(bien: &[(&str, &str)]) -> u16 {
        let mut env: HashMap<String, String> = bien
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        env.insert("KHK_HOST".to_owned(), "127.0.0.1".to_owned());
        env.insert("KHK_PORT".to_owned(), "0".to_owned());
        let cfg = CauHinh::tu_env(&env).expect("cấu hình");
        let cong = crate::mo_cong(crate::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
        let port = cong.local_addr().expect("cổng").port();
        tokio::spawn(crate::chay(cong, Arc::new(May::new(cfg))));
        port
    }

    /// Gửi một yêu cầu thô; trả (mã, header viết thường, thân).
    async fn gui(port: u16, yc: String) -> (u16, String, String) {
        tokio::task::spawn_blocking(move || {
            let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
            s.write_all(yc.as_bytes()).expect("gửi");
            let mut tra = Vec::new();
            s.read_to_end(&mut tra).expect("nhận");
            let tra = String::from_utf8(tra).expect("UTF-8");
            let (dau, than) = tra.split_once("\r\n\r\n").expect("hết header");
            let ma = dau
                .split(' ')
                .nth(1)
                .and_then(|m| m.parse().ok())
                .expect("mã");
            (ma, dau.to_lowercase(), than.to_owned())
        })
        .await
        .expect("luồng")
    }

    async fn post(
        port: u16,
        duong_dan: &str,
        than: &str,
        them: &[(&str, &str)],
    ) -> (u16, String, String) {
        use std::fmt::Write as _;
        let mut yc = format!(
            "POST {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
             Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n",
            than.len()
        );
        for (k, v) in them {
            let _ = write!(yc, "{k}: {v}\r\n");
        }
        yc.push_str("\r\n");
        yc.push_str(than);
        gui(port, yc).await
    }

    const DOAN: (&str, &str) = ("X-KHK-Phan", "1");

    #[tokio::test(flavor = "multi_thread")]
    async fn doan_va_trang_day_du() {
        let port = mo(&[("KHK_BASE_PATH", "/khk/")]);
        // Có JS: chỉ đoạn, đã thoát.
        let (ma, dau, than) = post(port, "/khk/phan/thu", "x=%3Cb%3E", &[DOAN]).await;
        assert_eq!(ma, 200);
        assert!(dau.contains("content-type: text/html; charset=utf-8"));
        assert!(dau.contains("cache-control: no-store"));
        assert_eq!(than, "<p class=\"thu\">&lt;b&gt;</p>");
        // Không JS: cả trang của màn, đoạn ở chỗ kết quả.
        let (ma, _, than) = post(port, "/khk/phan/thu", "x=y", &[]).await;
        assert_eq!(ma, 200);
        assert!(than.starts_with("<!doctype html>"));
        assert!(than.contains("<p class=\"thu\">y</p>"));
        assert!(than.contains("href=\"/khk/la-so\""));
        // Lỗi của phép tính: mã lỗi giữ nguyên, thông báo đã thoát.
        let (ma, _, than) = post(port, "/khk/phan/thu", "x=loi", &[DOAN]).await;
        assert_eq!(ma, 422);
        assert!(than.contains("lỗi &lt;thử&gt;"));
        // Tên lạ, sai Content-Type.
        assert_eq!(post(port, "/khk/phan/khong-co", "", &[DOAN]).await.0, 404);
        let yc = "POST /khk/phan/thu HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
                  Content-Type: application/json\r\nX-KHK-Phan: 1\r\nContent-Length: 2\r\n\r\n{}"
            .to_owned();
        assert_eq!(gui(port, yc).await.0, 415);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ma_truy_cap() {
        let port = mo(&[("KHK_TOKEN", "bi-mat")]);
        let (ma, _, than) = post(port, "/phan/thu", "x=1", &[DOAN]).await;
        assert_eq!(ma, 401);
        assert!(than.contains("data-ma"), "biểu mẫu nhập mã: {than}");
        assert_eq!(post(port, "/phan/thu", "x=1&ma=sai", &[DOAN]).await.0, 401);
        let (ma, _, than) = post(port, "/phan/thu", "x=1&ma=bi-mat", &[DOAN]).await;
        assert_eq!((ma, than.as_str()), (200, "<p class=\"thu\">1</p>"));
        let auth = ("Authorization", "Bearer bi-mat");
        assert_eq!(post(port, "/phan/thu", "x=2", &[DOAN, auth]).await.0, 200);
        assert_eq!(
            post(port, "/phan/thu?token=bi-mat", "x=3", &[DOAN]).await.0,
            200
        );
    }
}
