//! Xử lý một yêu cầu HTTP như `Handler` của `server.py`: định tuyến theo đường dẫn thô (không
//! giải mã `%`), mã truy cập, giới hạn tần suất, CORS, header bảo mật, tệp tĩnh và API tính.
//! Các trang ở mô-đun con [`giao_dien`].

mod giao_dien;
mod hom_nay_cua_toi;
mod so_cua_toi;
mod tim_kiem;

use std::io::Write as _;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::{HeaderMap, HeaderName, HeaderValue};
use axum::http::request::Parts;
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use crate::api::{self, ApiError, CLI_FAILED_MESSAGE, Loi, MAX_INPUT_BYTES};
use crate::bo_dem::BoDem;
#[cfg(feature = "test-hooks")]
use crate::cau_hinh::doc_gio_thu;
use crate::cau_hinh::{CauHinh, strip_py};
use crate::ghep::{self, Chay, hom_nay, lich_ngay};
use crate::ket_noi::KetNoi;
use crate::phong_ve::{GioiHan, KhoaChung, KhoaSaiMa, ip_key};
use crate::tinh::{self, TepTinh};

const API_VERSION: &str = "1";
const ASSETS_PREFIX: &str = "/assets/";
const ASSET_CACHE: &str = "public, max-age=31536000, immutable";
const JSON_CTYPE: &str = "application/json; charset=utf-8";
/// Phiên bản phát hành, như `release()` của `khk_api.py` (đọc lúc build).
const RELEASE: &str = include_str!("../../../../skills/khao-huyen-kinh/VERSION");

/// Trạng thái chung của máy chủ.
#[derive(Debug)]
pub struct May {
    cfg: CauHinh,
    goc: Instant,
    cong_tinh: Arc<Semaphore>,
    khoa_sai: KhoaSaiMa,
    khoa_chung: KhoaChung,
    gioi_han: GioiHan,
    gioi_han_tinh: GioiHan,
    gioi_han_chung: GioiHan,
    bo_dem: BoDem,
    tep: TepTinh,
    ghep: ghep::BoNho,
    hom_nay: hom_nay::BoNho,
}

impl May {
    /// Dựng trạng thái từ cấu hình (như `make_server`).
    pub fn new(cfg: CauHinh) -> Self {
        Self {
            goc: Instant::now(),
            cong_tinh: Arc::new(Semaphore::new(
                cfg.so_tinh_cung_luc.min(Semaphore::MAX_PERMITS),
            )),
            khoa_sai: KhoaSaiMa::new(cfg.sai_ma_toi_da, cfg.thoi_gian_khoa),
            khoa_chung: KhoaChung::new(cfg.sai_ma_chung_toi_da, cfg.thoi_gian_khoa),
            gioi_han: GioiHan::new(cfg.yeu_cau_moi_phut),
            gioi_han_tinh: GioiHan::new(cfg.phep_tinh_moi_phut),
            gioi_han_chung: GioiHan::new(cfg.phep_tinh_chung_moi_phut),
            bo_dem: BoDem::new(cfg.bo_dem, cfg.bo_dem_giay),
            tep: TepTinh::default(),
            ghep: ghep::BoNho::default(),
            hom_nay: hom_nay::BoNho::new(cfg.tep_hom_nay.clone()),
            cfg,
        }
    }

    /// Cấu hình đang dùng.
    pub fn cau_hinh(&self) -> &CauHinh {
        &self.cfg
    }

    fn now(&self) -> f64 {
        self.goc.elapsed().as_secs_f64()
    }
}

/// Ngày giờ cho log, dạng `log_date_time_string()` của Python (`19/Dec/2026 08:30:00`, UTC).
fn gio_log() -> String {
    const THANG: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let giay = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let ngay = i64::try_from(giay / 86400).unwrap_or(0);
    let trong_ngay = giay % 86400;
    // Ngày dương lịch từ số ngày kể từ 1970-01-01 (thuật toán civil_from_days).
    let z = ngay + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let ten_thang = THANG[usize::try_from(m - 1).unwrap_or(0)];
    format!(
        "{d:02}/{ten_thang}/{y:04} {:02}:{:02}:{:02}",
        trong_ngay / 3600,
        trong_ngay / 60 % 60,
        trong_ngay % 60
    )
}

pub(crate) fn log(dong: &str) {
    let mut err = std::io::stderr().lock();
    // Không ghi được log thì cũng không có cách báo nào khác.
    let _ = writeln!(err, "{} {dong}", gio_log());
}

/// Byte → chuỗi theo Latin-1 (cách `http.server` của Python đọc header).
fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| char::from(c)).collect()
}

/// `urllib.parse.unquote(s, errors="replace")`.
fn unquote(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && let (Some(h), Some(l)) = (
                b.get(i + 1).and_then(|c| char::from(*c).to_digit(16)),
                b.get(i + 2).and_then(|c| char::from(*c).to_digit(16)),
            )
        {
            out.push(u8::try_from(h * 16 + l).unwrap_or(0));
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Giá trị đầu tiên của `ten` theo `parse_qs(query)` (bỏ giá trị rỗng, như mặc định Python).
fn qs_dau(query: &str, ten: &str) -> Option<String> {
    query.split('&').find_map(|cap| {
        let (k, v) = cap.split_once('=')?;
        if v.is_empty() || unquote(&k.replace('+', " ")) != ten {
            return None;
        }
        Some(unquote(&v.replace('+', " ")))
    })
}

/// So sánh hằng thời gian (`hmac.compare_digest`).
fn bang_nhau(a: &[u8], b: &[u8]) -> bool {
    let mut khac = u8::from(a.len() != b.len());
    for (i, x) in a.iter().enumerate() {
        khac |= x ^ b.get(i).copied().unwrap_or(!x);
    }
    khac == 0
}

/// Micro giây UTC kể từ 1970 của đồng hồ máy.
fn gio_he_thong() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_micros()).unwrap_or(i64::MAX))
}

/// Ngày theo giờ Việt Nam của một thời điểm (micro giây UTC).
pub(crate) fn ngay_luc(us: i64) -> khk_lich::thoi_gian::Ngay {
    khk_lich::thoi_gian::Moc::tu_micro(us + 7 * US_PER_HOUR).ngay()
}

/// Ngày hiện tại theo giờ Việt Nam của đồng hồ máy.
pub(crate) fn ngay_viet_nam() -> khk_lich::thoi_gian::Ngay {
    ngay_luc(gio_he_thong())
}

/// Chạy một phép tính chặn (đọc bảng, tính lịch) trên luồng riêng.
async fn chan<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, Loi> + Send + 'static,
) -> Result<T, Loi> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|_| Loi::NoiBo("RuntimeError"))?
}

/// Phép tính của một yêu cầu `POST`: một môn hoặc một API ghép.
enum PhepTinh {
    Mon {
        key: &'static str,
        fmt: String,
        payload: Value,
        van_ban: String,
    },
    Ghep {
        key: String,
        payload: Value,
        hom_nay: khk_lich::thoi_gian::Ngay,
    },
}

const US_PER_HOUR: i64 = 3_600_000_000;

struct YeuCau<'a> {
    may: &'a May,
    may_arc: Arc<May>,
    method: Method,
    duong_dan: String,
    query: String,
    headers: &'a HeaderMap,
    ip_noi: String,
    ket_noi: &'a KetNoi,
    da_doc_than: bool,
}

type Header = (HeaderName, HeaderValue);

/// Có gửi header CORS theo `Origin` hay không (tệp `/assets/` đã có `Access-Control-Allow-Origin: *`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cors {
    Co,
    Khong,
}

impl Cors {
    fn theo(them: &[(&'static str, String)]) -> Self {
        if them
            .iter()
            .any(|(k, _)| *k == "access-control-allow-origin")
        {
            Self::Khong
        } else {
            Self::Co
        }
    }
}

/// Giới hạn tần suất áp cho một yêu cầu.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GioiHanLoai {
    /// Mọi yêu cầu (`KHK_RATE_PER_MIN`).
    YeuCau,
    /// Thêm giới hạn phép tính (`KHK_COMPUTE_PER_MIN`).
    PhepTinh,
}

fn hv(s: &str) -> HeaderValue {
    HeaderValue::from_bytes(s.as_bytes()).unwrap_or_else(|_| HeaderValue::from_static(""))
}

impl<'a> YeuCau<'a> {
    fn new(may: &'a Arc<May>, parts: &'a Parts, ket_noi: &'a KetNoi) -> Self {
        let mut duong_dan = parts.uri.path().to_owned();
        // gh-87389 của Python: đường dẫn bắt đầu bằng `//` được rút về một `/`.
        if parts.uri.scheme().is_none() && duong_dan.starts_with("//") {
            duong_dan = format!("/{}", duong_dan.trim_start_matches('/'));
        }
        Self {
            may,
            may_arc: Arc::clone(may),
            method: parts.method.clone(),
            duong_dan,
            query: parts.uri.query().unwrap_or("").to_owned(),
            headers: &parts.headers,
            ip_noi: ket_noi.dia_chi.ip().to_canonical().to_string(),
            ket_noi,
            da_doc_than: false,
        }
    }

    fn header(&self, ten: &str) -> Option<String> {
        self.headers.get(ten).map(|v| latin1(v.as_bytes()))
    }

    fn cfg(&self) -> &CauHinh {
        &self.may.cfg
    }

    /// "Bây giờ" (micro giây UTC): đồng hồ máy, hoặc đồng hồ thử khi `KHK_DEBUG_CLOCK=1` (chỉ ở
    /// bản build với tính năng `test-hooks`).
    #[cfg_attr(
        not(feature = "test-hooks"),
        expect(
            clippy::unused_self,
            reason = "bản phát hành không đọc header đồng hồ thử của yêu cầu"
        )
    )]
    fn bay_gio(&self) -> i64 {
        #[cfg(feature = "test-hooks")]
        if let Some(d) = &self.cfg().dong_ho_thu {
            if let Some(t) = self.header("x-khk-test-now").and_then(|s| doc_gio_thu(&s)) {
                return t;
            }
            if let Some(t) = d.mac_dinh {
                return t;
            }
        }
        gio_he_thong()
    }

    /// Ngày hiện tại theo giờ Việt Nam.
    fn hom_nay(&self) -> khk_lich::thoi_gian::Ngay {
        ngay_luc(self.bay_gio())
    }

    // ---------- tiện ích ----------

    fn origin_duoc_phep(&self) -> Option<Vec<u8>> {
        let goc = self.headers.get("origin")?.as_bytes();
        let mut n = goc.len();
        while n > 0 && goc[n - 1] == b'/' {
            n -= 1;
        }
        let origin = &goc[..n];
        let s = latin1(origin);
        (!s.is_empty() && self.cfg().cors.iter().any(|o| o == "*" || *o == s))
            .then(|| origin.to_vec())
    }

    fn header_chung(&self, cors: Cors, h: &mut Vec<Header>) {
        if cors == Cors::Co
            && let Some(origin) = self.origin_duoc_phep()
        {
            if let Ok(v) = HeaderValue::from_bytes(&origin) {
                h.push((HeaderName::from_static("access-control-allow-origin"), v));
            }
            h.push((
                HeaderName::from_static("vary"),
                HeaderValue::from_static("Origin"),
            ));
        }
        h.push((
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ));
        h.push((
            HeaderName::from_static("referrer-policy"),
            // `no-referrer` làm biểu mẫu Đăng xuất gửi `Origin: null` và bị từ chối; `same-origin` cũng
            // không gửi địa chỉ trang ra ngoài.
            HeaderValue::from_static(if self.cfg().dang_nhap.is_some() {
                "same-origin"
            } else {
                "no-referrer"
            }),
        ));
        let khung = match &self.cfg().dang_nhap {
            Some(d) => format!("frame-src 'self' {}; ", d.goc),
            None => String::new(),
        };
        h.push((
            HeaderName::from_static("content-security-policy"),
            hv(&format!(
                "default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; \
                 connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; \
                 {khung}frame-ancestors {}",
                self.cfg().frame_ancestors
            )),
        ));
        h.push((
            HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static(
                "camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()",
            ),
        ));
        h.push((
            HeaderName::from_static("cross-origin-opener-policy"),
            HeaderValue::from_static("same-origin"),
        ));
        h.push((
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex, nofollow"),
        ));
        if self.cfg().tin_proxy
            && self
                .header("x-forwarded-proto")
                .is_some_and(|p| p.to_lowercase() == "https")
        {
            h.push((
                HeaderName::from_static("strict-transport-security"),
                HeaderValue::from_static("max-age=31536000"),
            ));
        }
    }

    /// Thân yêu cầu còn nằm trên socket: phải đóng kết nối sau khi trả lời.
    fn than_chua_doc(&self) -> bool {
        if self.da_doc_than {
            return false;
        }
        if self.headers.contains_key("transfer-encoding") {
            return true;
        }
        match self.header("content-length") {
            None => false,
            Some(s) if s.is_empty() => false,
            Some(s) => crate::cau_hinh::int_py(&s) != Some(0),
        }
    }

    fn dong_neu_chua_doc(&self, h: &mut Vec<Header>) {
        if self.than_chua_doc() {
            h.push((
                HeaderName::from_static("connection"),
                HeaderValue::from_static("close"),
            ));
        }
    }

    fn tao(status: u16, headers: Vec<Header>, than: Bytes) -> Response {
        let mut r = Response::new(Body::from(than));
        *r.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let map = r.headers_mut();
        map.insert("server", HeaderValue::from_static("KHK"));
        for (k, v) in headers {
            map.append(k, v);
        }
        r
    }

    fn gui(
        &self,
        status: u16,
        than: Bytes,
        ctype: &str,
        them: &[(&'static str, String)],
    ) -> Response {
        let mut h = Vec::new();
        self.dong_neu_chua_doc(&mut h);
        h.push((HeaderName::from_static("content-type"), hv(ctype)));
        h.push((
            HeaderName::from_static("content-length"),
            hv(&than.len().to_string()),
        ));
        for (k, v) in them {
            h.push((HeaderName::from_static(k), hv(v)));
        }
        self.header_chung(Cors::theo(them), &mut h);
        Self::tao(status, h, than)
    }

    fn gui_json_bytes(&self, status: u16, than: Bytes) -> Response {
        self.gui(
            status,
            than,
            JSON_CTYPE,
            &[("cache-control", "no-store".to_owned())],
        )
    }

    fn gui_json(&self, status: u16, v: &Value) -> Response {
        self.gui_json_bytes(
            status,
            Bytes::from(serde_json::to_vec(v).unwrap_or_default()),
        )
    }

    fn khong_doi(&self, them: &[(&'static str, String)]) -> Response {
        let mut h = Vec::new();
        self.dong_neu_chua_doc(&mut h);
        for (k, v) in them {
            h.push((HeaderName::from_static(k), hv(v)));
        }
        self.header_chung(Cors::theo(them), &mut h);
        Self::tao(304, h, Bytes::new())
    }

    fn ip(&self) -> String {
        if self.cfg().tin_proxy {
            let rieng = if self.cfg().header_ip.is_empty() {
                None
            } else {
                HeaderName::from_bytes(self.cfg().header_ip.as_bytes())
                    .ok()
                    .and_then(|n| self.headers.get(n))
                    .map(|v| latin1(v.as_bytes()))
            };
            let xff = self
                .header("x-forwarded-for")
                .unwrap_or_default()
                .rsplit(',')
                .next()
                .unwrap_or("")
                .to_owned();
            for v in [
                rieng.unwrap_or_default(),
                self.header("x-real-ip").unwrap_or_default(),
                xff,
            ] {
                let v = strip_py(&v);
                if !v.is_empty() {
                    return v.chars().take(64).collect();
                }
            }
        }
        self.ip_noi.clone()
    }

    fn bao_an_ninh(event: &str, ip: &str) {
        log(&format!("SECURITY {event} ip={ip}"));
    }

    /// Mã truy cập gửi kèm yêu cầu: header `Authorization: Bearer`, hoặc `?token=`.
    fn ma_gui(&self) -> String {
        let auth = self
            .headers
            .get("authorization")
            .map_or_else(Vec::new, |v| v.as_bytes().to_vec());
        if auth.len() >= 7 && auth[..7].eq_ignore_ascii_case(b"bearer ") {
            strip_py(&latin1(&auth[7..])).to_owned()
        } else if auth.eq_ignore_ascii_case(b"bearer") {
            // hyper bỏ khoảng trắng cuối header: `Bearer ` (mã rỗng) đến đây thành `Bearer`.
            String::new()
        } else {
            qs_dau(&self.query, "token").unwrap_or_default()
        }
    }

    fn duoc_phep(&self) -> Result<bool, ApiError> {
        self.duoc_phep_ma(&self.ma_gui())
    }

    /// Kiểm mã `given` (khóa khi dò mã, như `duoc_phep`).
    fn duoc_phep_ma(&self, given: &str) -> Result<bool, ApiError> {
        let Some(token) = &self.cfg().token else {
            return Ok(true);
        };
        let may = self.may;
        let ip = ip_key(&self.ip());
        let now = may.now();
        let con = may.khoa_sai.con_khoa(&ip, now);
        let con_chung = may.khoa_chung.con_khoa(&ip, now);
        let con = if con_chung > con { con_chung } else { con };
        if con > 0.0 {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "`int(left // 60)` của Python; thời gian khóa là số giây hữu hạn"
            )]
            let phut = (con / 60.0).floor() as i64 + 1;
            return Err(ApiError::new(
                429,
                "AUTH_LOCKED",
                format!("nhập sai mật mã nhiều lần, thử lại sau {phut} phút"),
            ));
        }
        if bang_nhau(given.as_bytes(), token.as_bytes()) {
            may.khoa_sai.dung(&ip);
            may.khoa_chung.dung(&ip, may.now());
            return Ok(true);
        }
        if !given.is_empty() {
            let now = may.now();
            may.khoa_sai.sai(&ip, now);
            Self::bao_an_ninh("AUTH_FAIL", &ip);
            if may.khoa_sai.con_khoa(&ip, may.now()) > 0.0 {
                Self::bao_an_ninh("AUTH_LOCK", &ip);
            }
            if may.khoa_chung.sai(may.now()) {
                Self::bao_an_ninh("AUTH_GLOBAL_LOCK", &ip);
            }
        }
        Ok(false)
    }

    fn can_ma(&self) -> Result<(), ApiError> {
        if self.duoc_phep()? {
            Ok(())
        } else {
            Err(ApiError::new(
                401,
                "UNAUTHORIZED",
                "thiếu hoặc sai mã truy cập (KHK_TOKEN)",
            ))
        }
    }

    fn gioi_han(&self, loai: GioiHanLoai) -> Result<(), ApiError> {
        let ip = self.ip();
        let k = ip_key(&ip);
        let may = self.may;
        if !may.gioi_han.cho(&k, may.now())
            || (loai == GioiHanLoai::PhepTinh && !may.gioi_han_tinh.cho(&k, may.now()))
        {
            Self::bao_an_ninh("RATE_LIMIT", &ip);
            return Err(ApiError::new(
                429,
                "RATE_LIMIT",
                "gửi quá nhiều yêu cầu, chờ một chút rồi thử lại",
            ));
        }
        Ok(())
    }

    /// Bỏ tiền tố `KHK_BASE_PATH`; `None` khi cần chuyển `/khk` sang `/khk/`.
    fn duong_dan_noi(&self) -> Option<String> {
        let base = &self.cfg().base_path;
        if !base.is_empty() {
            if self.duong_dan == *base {
                return None;
            }
            if let Some(con) = self.duong_dan.strip_prefix(base.as_str())
                && con.starts_with('/')
            {
                return Some(con.to_owned());
            }
        }
        Some(self.duong_dan.clone())
    }

    fn loi(&self, e: Loi) -> (u16, Response) {
        match e {
            Loi::Api(e) => (e.status, self.gui_json(e.status, &e.body())),
            Loi::NoiBo(ten) => {
                log(&format!("ERROR {} {} {ten}", self.method, self.duong_dan));
                (
                    500,
                    self.gui_json(
                        500,
                        &json!({"ok": false, "error": {"code": "INTERNAL",
                            "message": "máy chủ gặp lỗi, thử lại sau"}, "ask_user": []}),
                    ),
                )
            }
        }
    }

    // ---------- định tuyến ----------

    fn options(&self) -> (u16, Response) {
        let mut h = Vec::new();
        if self.origin_duoc_phep().is_some() {
            h.push((
                HeaderName::from_static("access-control-allow-methods"),
                HeaderValue::from_static("GET, POST, OPTIONS"),
            ));
            h.push((
                HeaderName::from_static("access-control-allow-headers"),
                HeaderValue::from_static("Content-Type, Authorization"),
            ));
            h.push((
                HeaderName::from_static("access-control-max-age"),
                HeaderValue::from_static("600"),
            ));
        }
        h.push((
            HeaderName::from_static("content-length"),
            HeaderValue::from_static("0"),
        ));
        self.dong_neu_chua_doc(&mut h);
        self.header_chung(Cors::Co, &mut h);
        (204, Self::tao(204, h, Bytes::new()))
    }

    async fn get(&self) -> (u16, Response) {
        let Some(duong_dan) = self.duong_dan_noi() else {
            let mut loc = format!("{}/", self.cfg().base_path);
            if !self.query.is_empty() {
                loc = format!("{loc}?{}", self.query);
            }
            return (
                301,
                self.gui(
                    301,
                    Bytes::new(),
                    "text/plain; charset=utf-8",
                    &[("location", loc)],
                ),
            );
        };
        // `GET /healthz` (hợp đồng trang của LXC web): Caddy hỏi mỗi 30 giây, không tính vào giới
        // hạn yêu cầu. Máy chủ đã nạp xong dữ liệu trước khi mở cổng nên có trả lời là sẵn sàng.
        if duong_dan == "/healthz" {
            return (
                200,
                self.gui(
                    200,
                    Bytes::from_static(b"ok\n"),
                    "text/plain; charset=utf-8",
                    &[("cache-control", "no-store".to_owned())],
                ),
            );
        }
        let kq = match self.gioi_han(GioiHanLoai::YeuCau) {
            Err(e) => Err(Loi::from(e)),
            Ok(()) if duong_dan.starts_with("/api/") => self.api_get(&duong_dan).await,
            Ok(()) => self.giao_dien_get(&duong_dan).await,
        };
        // Trình duyệt xin trang (không phải /api/*) thì lỗi cũng là trang HTML.
        let trang = !duong_dan.starts_with("/api/") && self.xin_html();
        let (status, mut r) = kq.unwrap_or_else(|e| {
            if trang {
                self.trang_loi(e)
            } else {
                self.loi(e)
            }
        });
        if matches!(status, 200 | 304) {
            self.cho_tim_kiem(&duong_dan, &mut r);
        }
        (status, r)
    }

    /// `GET /api/hom-nay`: canh giờ hiện tại (giờ Việt Nam), không cần mã.
    async fn hom_nay_api(&self) -> Result<(u16, Response), Loi> {
        let us = self.bay_gio() + 7 * US_PER_HOUR;
        let t = khk_lich::thoi_gian::Moc::tu_micro(us - us.rem_euclid(60_000_000));
        let may = Arc::clone(&self.may_arc);
        let v = chan(move || may.hom_nay.lay(t, Chay)).await?;
        Ok((200, self.gui_json(200, &v)))
    }

    /// `GET /api/lich-ngay`: lịch hôm nay, có `ETag`, trình duyệt giữ tối đa 5 phút nhưng không quá
    /// nửa đêm.
    async fn lich_ngay_api(&self) -> Result<(u16, Response), Loi> {
        let now = self.bay_gio();
        let d = self.hom_nay();
        let may = Arc::clone(&self.may_arc);
        let v = chan(move || lich_ngay::lay(d, Chay, &may.ghep.lich_ngay, &may.ghep.lich_thang))
            .await?;
        let than = lich_ngay::dumps(&v);
        let etag = tinh::etag_cua(than.as_bytes());
        let them = [
            (
                "cache-control",
                format!(
                    "public, max-age={}",
                    lich_ngay::seconds_to_midnight(now).min(300)
                ),
            ),
            ("etag", etag.clone()),
        ];
        if tinh::etag_khop(self.header("if-none-match").as_deref(), &etag) {
            return Ok((304, self.khong_doi(&them)));
        }
        Ok((200, self.gui(200, Bytes::from(than), JSON_CTYPE, &them)))
    }

    async fn api_get(&self, duong_dan: &str) -> Result<(u16, Response), Loi> {
        if duong_dan == "/api/health" {
            let v = json!({"ok": true, "api_version": API_VERSION, "release": RELEASE.trim(),
                           "auth_required": self.cfg().token.is_some()});
            return Ok((200, self.gui_json(200, &v)));
        }
        if duong_dan == "/api/hom-nay" {
            return self.hom_nay_api().await;
        }
        if duong_dan == "/api/lich-ngay" {
            return self.lich_ngay_api().await;
        }
        if duong_dan == so_cua_toi::DUONG_DAN
            && let Some(d) = &self.cfg().dang_nhap
        {
            return self.so_get(d).await;
        }
        if duong_dan == hom_nay_cua_toi::DUONG_DAN
            && let Some(d) = &self.cfg().dang_nhap
        {
            return self.hom_nay_cua_toi_get(d).await;
        }
        self.can_ma()?;
        if duong_dan == "/api/mon" {
            let mon: Vec<Value> = api::MON.iter().map(api::Mon::public).collect();
            return Ok((200, self.gui_json(200, &json!({"ok": true, "mon": mon}))));
        }
        if duong_dan == "/api/trach-nhat/actions" {
            let actions = chan(|| api::trach_nhat_actions().map_err(Loi::Api)).await?;
            return Ok((
                200,
                self.gui_json(200, &json!({"ok": true, "actions": actions})),
            ));
        }
        if duong_dan == "/api/xem-ngay/roles" {
            return Ok((200, self.gui_json(200, &ghep::xem_ngay::roles_api())));
        }
        if api::tim_mon(&duong_dan["/api/".len()..]).is_some() {
            return Err(ApiError::new(405, "METHOD_NOT_ALLOWED", "dùng POST với thân JSON").into());
        }
        Err(ApiError::new(404, "NOT_FOUND", "không có đường dẫn này; xem GET /api/mon").into())
    }

    fn tinh(&self, duong_dan: &str) -> Result<(u16, Response), Loi> {
        let khong_co = || Loi::from(ApiError::new(404, "NOT_FOUND", "không có trang này"));
        let (ten, than, etag) = if let Some(thu_muc) = &self.cfg().thu_muc_tinh {
            let tep = tinh::tim_tep(thu_muc, duong_dan).ok_or_else(khong_co)?;
            let ten = tep
                .file_name()
                .map_or_else(String::new, |t| t.to_string_lossy().into_owned());
            let (than, etag) = self.may.tep.lay(&tep).map_err(|_| Loi::NoiBo("OSError"))?;
            (ten, than, etag)
        } else {
            let t = tinh::tim_nhung(duong_dan).ok_or_else(khong_co)?;
            let ten = t.ten.rsplit('/').next().unwrap_or(t.ten).to_owned();
            (ten, Bytes::from_static(t.than), t.etag.to_owned())
        };
        let ctype = tinh::content_type(&ten);
        let mut them = vec![
            ("etag", etag.clone()),
            ("cache-control", "no-cache".to_owned()),
        ];
        if duong_dan.starts_with(ASSETS_PREFIX) {
            ASSET_CACHE.clone_into(&mut them[1].1);
            them.push(("access-control-allow-origin", "*".to_owned()));
            them.push(("cross-origin-resource-policy", "cross-origin".to_owned()));
        }
        if tinh::etag_khop(self.header("if-none-match").as_deref(), &etag) {
            return Ok((304, self.khong_doi(&them)));
        }
        Ok((200, self.gui(200, than, &ctype, &them)))
    }

    async fn post(&mut self, than: Body) -> (u16, Response) {
        if let Some(ten) = self
            .duong_dan_noi()
            .and_then(|d| d.strip_prefix("/phan/").map(str::to_owned))
        {
            // Giới hạn yêu cầu chung kiểm trong `phan_post`, để lỗi 429 cũng là đoạn hoặc trang HTML.
            return self.phan_post(&ten, than).await;
        }
        match self.api_post(than).await {
            Ok(x) => x,
            Err(e) => self.loi(e),
        }
    }

    async fn api_post(&mut self, than: Body) -> Result<(u16, Response), Loi> {
        self.gioi_han(GioiHanLoai::YeuCau)?;
        let duong_dan = self.duong_dan_noi().unwrap_or_default();
        if !duong_dan.starts_with("/api/") {
            return Err(ApiError::new(404, "NOT_FOUND", "không có đường dẫn này").into());
        }
        let may = self.may;
        if duong_dan == so_cua_toi::DUONG_DAN
            && let Some(d) = &may.cfg.dang_nhap
        {
            return self.so_post(d, than).await;
        }
        self.can_ma()?;
        let key = duong_dan["/api/".len()..].trim_matches('/').to_owned();
        let mon = api::tim_mon(&key);
        if mon.is_none() && !ghep::la_ghep(&key) {
            return Err(ApiError::khong_co_mon(&key).into());
        }
        self.gioi_han(GioiHanLoai::PhepTinh)?;
        let raw = self.doc_than(than).await?;
        let json_hong =
            || ApiError::new(400, "JSON_INVALID", "thân yêu cầu không phải JSON hợp lệ");
        let van_ban = std::str::from_utf8(&raw).map_err(|_| json_hong())?;
        let van_ban = if van_ban.is_empty() { "null" } else { van_ban };
        let payload: Value = serde_json::from_str(van_ban).map_err(|_| json_hong())?;
        let fmt = qs_dau(&self.query, "format").unwrap_or_else(|| "json".to_owned());
        let khoa = BoDem::khoa(&key, &fmt, &raw);
        if let Some(k) = &khoa
            && let Some((status, than)) = may.bo_dem.lay(k, may.now())
        {
            return Ok((status, self.gui_json_bytes(status, than)));
        }
        if !may.gioi_han_chung.cho("*", may.now()) {
            Self::bao_an_ninh("RATE_LIMIT_GLOBAL", &self.ip());
            return Err(ApiError::new(503, "BUSY", "máy chủ đang bận, thử lại sau ít phút").into());
        }
        let phep = match mon {
            Some(m) => PhepTinh::Mon {
                key: m.key,
                fmt,
                payload,
                van_ban: van_ban.to_owned(),
            },
            None => PhepTinh::Ghep {
                key,
                payload,
                hom_nay: self.hom_nay(),
            },
        };
        let (status, than) = self.tinh_mon(phep).await?;
        if let Some(k) = &khoa {
            may.bo_dem.dat(k, status, than.clone(), may.now());
        }
        Ok((status, self.gui_json_bytes(status, than)))
    }

    /// Kiểm `Content-Type`, `Content-Length` rồi đọc thân yêu cầu.
    async fn doc_than(&mut self, than: Body) -> Result<Bytes, Loi> {
        self.doc_than_kieu(
            than,
            "application/json",
            "Content-Type phải là application/json",
        )
        .await
    }

    /// Như [`Self::doc_than`] với kiểu nội dung `kieu`.
    async fn doc_than_kieu(
        &mut self,
        than: Body,
        kieu: &str,
        sai_kieu: &str,
    ) -> Result<Bytes, Loi> {
        let ctype = self.header("content-type").unwrap_or_default();
        let ctype = strip_py(ctype.split(';').next().unwrap_or("")).to_lowercase();
        if ctype != kieu {
            return Err(ApiError::new(415, "CONTENT_TYPE", sai_kieu).into());
        }
        let sai_do_dai = || ApiError::new(400, "BAD_LENGTH", "Content-Length không hợp lệ");
        let do_dai = match self.header("content-length").filter(|s| !s.is_empty()) {
            None => 0,
            Some(s) => crate::cau_hinh::int_py(&s).ok_or_else(sai_do_dai)?,
        };
        let do_dai = usize::try_from(do_dai).map_err(|_| sai_do_dai())?;
        if do_dai > MAX_INPUT_BYTES {
            return Err(ApiError::new(
                413,
                "INPUT_TOO_LARGE",
                format!("dữ liệu vượt {} KB", MAX_INPUT_BYTES / 1024),
            )
            .into());
        }
        let raw = if do_dai == 0 {
            Bytes::new()
        } else {
            // Đọc thân lỗi (thường là hết thời gian chờ socket): như bản Python, lỗi nội bộ.
            axum::body::to_bytes(than, do_dai)
                .await
                .map_err(|_| Loi::NoiBo("TimeoutError"))?
        };
        self.da_doc_than = true;
        Ok(raw)
    }

    /// Chờ chỗ tính rồi tính trong tiến trình (luồng riêng): một môn như `run_mon`, hoặc một API
    /// ghép như `COMPOSITE[key](payload, run)`.
    async fn tinh_mon(&self, phep: PhepTinh) -> Result<(u16, Bytes), Loi> {
        let may = Arc::clone(&self.may_arc);
        let kq = self
            .tinh_gioi_han(move || match phep {
                PhepTinh::Mon {
                    key,
                    fmt,
                    payload,
                    van_ban,
                } => api::run_mon(key, &payload, &fmt, Some(&van_ban))
                    .map(Value::Object)
                    .map_err(Loi::Api),
                PhepTinh::Ghep {
                    key,
                    payload,
                    hom_nay,
                } => ghep::build(&key, &payload, hom_nay, &may.ghep, RELEASE.trim()),
            })
            .await?;
        let status = if api::dung_py(kq.get("ok")) { 200 } else { 422 };
        Ok((
            status,
            Bytes::from(serde_json::to_vec(&kq).unwrap_or_default()),
        ))
    }

    /// Chờ chỗ tính (`KHK_MAX_CONCURRENCY`) rồi chạy `f` trên luồng riêng, dừng chờ sau
    /// `KHK_TIMEOUT_S`; dùng chung cho `POST /api/*`, `POST /phan/*` và trang Lịch.
    async fn tinh_gioi_han<T: Send + 'static>(
        &self,
        f: impl FnOnce() -> Result<T, Loi> + Send + 'static,
    ) -> Result<T, Loi> {
        // Bản Python không đọc socket trong lúc chờ chỗ tính và tính: thời gian chờ đọc tạm ngưng.
        let _ban = self.ket_noi.bat_dau();
        let cho = thoi_gian(self.cfg().thoi_gian_tinh);
        let cong = Arc::clone(&self.may.cong_tinh).acquire_owned();
        let giay_phep = match cho {
            Some(d) => tokio::time::timeout(d, cong)
                .await
                .ok()
                .and_then(Result::ok),
            None => cong.await.ok(),
        }
        .ok_or_else(|| ApiError::new(503, "BUSY", "máy chủ đang bận, thử lại sau"))?;
        // Giấy phép đi cùng phép tính: nếu quá giờ, chỗ tính chỉ được trả khi phép tính xong.
        let viec = tokio::task::spawn_blocking(move || {
            let kq = f();
            drop(giay_phep);
            kq
        });
        let xong = match cho {
            Some(d) => tokio::time::timeout(d, viec).await.map_err(|_| {
                ApiError::new(
                    504,
                    "TIMEOUT",
                    format!("tính quá {:.0} giây, đã dừng", self.cfg().thoi_gian_tinh),
                )
            })?,
            None => viec.await,
        };
        let Ok(kq) = xong else {
            log("khk_api: CLI lỗi: phép tính dừng bất thường");
            return Err(ApiError::new(500, "CLI_FAILED", CLI_FAILED_MESSAGE).into());
        };
        kq
    }

    /// Phương thức không có `do_<METHOD>`: trang lỗi 501 của `http.server` (`send_error`).
    fn khong_ho_tro(&self) -> Response {
        let ten = self.method.as_str();
        let repr = if ten.contains('\'') && !ten.contains('"') {
            format!("\"{ten}\"")
        } else {
            format!("'{}'", ten.replace('\'', "\\'"))
        };
        let thoat = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        };
        let than = format!(
            "<!DOCTYPE HTML>\n<html lang=\"en\">\n    <head>\n        <meta charset=\"utf-8\">\n        \
             <title>Error response</title>\n    </head>\n    <body>\n        <h1>Error response</h1>\n        \
             <p>Error code: 501</p>\n        <p>Message: {}.</p>\n        \
             <p>Error code explanation: 501 - Server does not support this operation.</p>\n    </body>\n</html>\n",
            thoat(&format!("Unsupported method ({repr})"))
        );
        let h = vec![
            (
                HeaderName::from_static("connection"),
                HeaderValue::from_static("close"),
            ),
            (
                HeaderName::from_static("content-type"),
                HeaderValue::from_static("text/html;charset=utf-8"),
            ),
            (
                HeaderName::from_static("content-length"),
                hv(&than.len().to_string()),
            ),
        ];
        Self::tao(501, h, Bytes::from(than))
    }
}

/// Thời gian chờ từ số giây kiểu Python (`inf` là chờ mãi; âm hay NaN là không chờ).
fn thoi_gian(giay: f64) -> Option<Duration> {
    if giay.is_infinite() && giay > 0.0 {
        return None;
    }
    Some(Duration::try_from_secs_f64(giay).unwrap_or(Duration::ZERO))
}

/// Xử lý mọi yêu cầu (một hàm cho mọi đường dẫn, định tuyến trên đường dẫn thô như Python).
pub(crate) async fn xu_ly(
    State(may): State<Arc<May>>,
    ConnectInfo(kn): ConnectInfo<KetNoi>,
    req: Request,
) -> Response {
    let bat_dau = Instant::now();
    let (parts, than) = req.into_parts();
    let mut yc = YeuCau::new(&may, &parts, &kn);
    let (status, r) = match yc.method {
        Method::GET | Method::HEAD => yc.get().await,
        Method::POST => yc.post(than).await,
        Method::OPTIONS => yc.options(),
        _ => return yc.khong_ho_tro(),
    };
    // Log không có query string (có thể chứa mã) và không có thân yêu cầu. `/healthz` trả 200 thì
    // không ghi: Caddy hỏi mỗi 30 giây, ghi sẽ lấp journald.
    if status == 200 && yc.duong_dan.ends_with("/healthz") {
        return r;
    }
    log(&format!(
        "{} {} {status} {:.0}ms",
        yc.method,
        yc.duong_dan,
        bat_dau.elapsed().as_secs_f64() * 1000.0
    ));
    r
}

/// Lớp bọc các đường dẫn đăng nhập của `qid-client`: giới hạn tần suất, header bảo mật và log như mọi
/// đường dẫn khác. Header mà `qid-client` đã đặt (CSP của trang báo) thì giữ.
pub(crate) async fn xu_ly_dang_nhap(
    State(may): State<Arc<May>>,
    ConnectInfo(kn): ConnectInfo<KetNoi>,
    req: Request,
    next: Next,
) -> Response {
    let bat_dau = Instant::now();
    let (parts, than) = req.into_parts();
    let yc = YeuCau::new(&may, &parts, &kn);
    let r = match yc.gioi_han(GioiHanLoai::YeuCau) {
        Ok(()) => {
            let mut r = next.run(Request::from_parts(parts.clone(), than)).await;
            let mut chung = Vec::new();
            yc.dong_neu_chua_doc(&mut chung);
            yc.header_chung(Cors::Khong, &mut chung);
            chung.push((
                HeaderName::from_static("server"),
                HeaderValue::from_static("KHK"),
            ));
            for (k, v) in chung {
                r.headers_mut().entry(k).or_insert(v);
            }
            r
        }
        Err(e) if yc.xin_html() => yc.trang_loi(e.into()).1,
        Err(e) => yc.loi(e.into()).1,
    };
    log(&format!(
        "{} {} {} {:.0}ms",
        yc.method,
        yc.duong_dan,
        r.status().as_u16(),
        bat_dau.elapsed().as_secs_f64() * 1000.0
    ));
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qs_nhu_parse_qs() {
        assert_eq!(
            qs_dau("token=a%20b&token=c", "token").as_deref(),
            Some("a b")
        );
        assert_eq!(qs_dau("token=&token=x", "token").as_deref(), Some("x"));
        assert_eq!(qs_dau("token", "token"), None);
        assert_eq!(qs_dau("t%6Fken=a+b", "token").as_deref(), Some("a b"));
        assert_eq!(qs_dau("format=%zz", "format").as_deref(), Some("%zz"));
        assert_eq!(qs_dau("format=%C3", "format").as_deref(), Some("\u{fffd}"));
    }

    #[test]
    fn so_sanh_ma() {
        assert!(bang_nhau(b"abc", b"abc"));
        assert!(!bang_nhau(b"abc", b"abd"));
        assert!(!bang_nhau(b"abc", b"ab"));
        assert!(!bang_nhau(b"", b"a"));
        assert!(bang_nhau(b"", b""));
    }

    #[test]
    fn gio_log_dung_dang() {
        let s = gio_log();
        assert_eq!(s.len(), 20);
        assert_eq!(&s[2..3], "/");
    }
}
