//! Cấu hình từ biến môi trường `KHK_*`, cùng mặc định và cùng cách chặn giá trị với `Config`
//! của `server.py`.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;

use qid_client::{Access, Config, Qid};

use crate::so::KhoSo;

/// Thời gian tính tối đa mặc định (giây), như `DEFAULT_TIMEOUT_S` của `khk_api.py`.
const TIMEOUT_MAC_DINH: &str = "30";

/// Đăng nhập chung của `QHome` (thư viện `qid-client`).
#[derive(Clone)]
pub struct DangNhap {
    /// Phiên và các đường dẫn đăng nhập.
    pub(crate) qid: Qid,
    /// Gốc của nơi đăng nhập, cho `frame-src`: `qid.js` hỏi phiên có sẵn trong một khung ẩn.
    pub(crate) goc: String,
    /// `KHK_LOGIN_BUTTON=1`: khách thấy nút Đăng nhập. Tắt cho tới khi `QHome` mở đăng ký; khi tắt, người
    /// có tài khoản vào bằng `/auth/login`.
    pub(crate) nut_khach: bool,
    /// Sổ của từng người, trong `KHK_STATE_DIR`; không đặt thì `STATE_DIRECTORY` của systemd.
    pub(crate) so: Arc<KhoSo>,
}

impl std::fmt::Debug for DangNhap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Không in gì của `qid`: bên trong có mã bí mật.
        f.debug_struct("DangNhap")
            .field("nut_khach", &self.nut_khach)
            .finish_non_exhaustive()
    }
}

/// Đọc `QID_*`. Không có `QID_CLIENT_ID` thì trang không có đăng nhập; có mà thiếu biến khác hoặc sai địa
/// chỉ thì máy chủ dừng ngay lúc khởi động.
fn dang_nhap(
    env: &HashMap<String, String>,
    base_path: &str,
) -> Result<Option<DangNhap>, LoiCauHinh> {
    if env.get("QID_CLIENT_ID").is_none_or(|v| v.trim().is_empty()) {
        return Ok(None);
    }
    if !base_path.is_empty() {
        return Err(LoiCauHinh(
            "QID_CLIENT_ID chỉ dùng được khi KHK_BASE_PATH để trống".to_owned(),
        ));
    }
    let loi = |e| LoiCauHinh(format!("đăng nhập: {e}"));
    let noi =
        Config::from_lookup("khk", Access::OpenByDefault, |k| env.get(k).cloned()).map_err(loi)?;
    let goc = noi.issuer.split('/').take(3).collect::<Vec<_>>().join("/");
    let qid = Qid::new(noi).map_err(loi)?;
    let thu_muc = ["KHK_STATE_DIR", "STATE_DIRECTORY"]
        .iter()
        .find_map(|k| env.get(*k).filter(|v| !v.is_empty()))
        .ok_or_else(|| {
            LoiCauHinh("đăng nhập cần KHK_STATE_DIR: thư mục để lưu sổ của người dùng".to_owned())
        })?;
    let so = KhoSo::mo(PathBuf::from(thu_muc))
        .map_err(|e| LoiCauHinh(format!("không mở được thư mục {thu_muc}: {e}")))?;
    Ok(Some(DangNhap {
        qid,
        goc,
        so: Arc::new(so),
        nut_khach: env.get("KHK_LOGIN_BUTTON").map(String::as_str) == Some("1"),
    }))
}

/// Cấu hình máy chủ.
#[derive(Debug, Clone)]
pub struct CauHinh {
    /// `KHK_HOST`, mặc định `127.0.0.1`.
    pub host: String,
    /// `KHK_PORT`, mặc định 8787.
    pub port: u16,
    /// `KHK_TOKEN`; rỗng coi như không đặt.
    pub token: Option<String>,
    /// `KHK_ALLOW_NO_TOKEN=1`.
    pub cho_phep_khong_ma: bool,
    /// `KHK_CORS_ORIGINS`, đã bỏ khoảng trắng và dấu `/` cuối.
    pub cors: Vec<String>,
    /// `KHK_FRAME_ANCESTORS`, mặc định `'self'`.
    pub frame_ancestors: String,
    /// `KHK_MAX_CONCURRENCY`, ít nhất 1.
    pub so_tinh_cung_luc: usize,
    /// `KHK_TIMEOUT_S` (giây), có thể là `inf` như `float()` của Python.
    pub thoi_gian_tinh: f64,
    /// `KHK_BASE_PATH` dạng `/khk`, hoặc rỗng.
    pub base_path: String,
    /// `KHK_AUTH_MAX_FAILS`, ít nhất 1.
    pub sai_ma_toi_da: u64,
    /// `KHK_AUTH_LOCK_S`, ít nhất 1 giây.
    pub thoi_gian_khoa: f64,
    /// `KHK_AUTH_GLOBAL_MAX_FAILS`, ít nhất 1.
    pub sai_ma_chung_toi_da: u64,
    /// `KHK_TRUST_PROXY=1`.
    pub tin_proxy: bool,
    /// `KHK_CLIENT_IP_HEADER`.
    pub header_ip: String,
    /// `KHK_RATE_PER_MIN`, ít nhất 1.
    pub yeu_cau_moi_phut: u64,
    /// `KHK_COMPUTE_PER_MIN`, ít nhất 1.
    pub phep_tinh_moi_phut: u64,
    /// `KHK_COMPUTE_GLOBAL_PER_MIN`, ít nhất 1.
    pub phep_tinh_chung_moi_phut: u64,
    /// `KHK_RESULT_CACHE`, 0 là tắt.
    pub bo_dem: usize,
    /// `KHK_RESULT_CACHE_S`, ít nhất 1 giây.
    pub bo_dem_giay: f64,
    /// `KHK_MAX_CONNECTIONS`, ít nhất 1.
    pub ket_noi_toi_da: usize,
    /// `KHK_IO_TIMEOUT_S`, ít nhất 1 giây.
    pub cho_doc_ghi: f64,
    /// `KHK_STATIC_DIR`: thư mục trang tĩnh đọc từ đĩa (để sửa giao diện không cần build lại).
    /// `None` khi không đặt: dùng bản `web/static` nhúng trong tệp chạy lúc build.
    pub thu_muc_tinh: Option<PathBuf>,
    /// `KHK_HOM_NAY_FILE`: tệp JSON tính sẵn của thẻ "Hôm nay", nếu có.
    pub tep_hom_nay: Option<PathBuf>,
    /// Địa chỉ công khai của trang, luôn có `/` cuối: `KHK_SITE_URL`, không đặt thì
    /// `QHOME_URL_KHK` (`/etc/qhome/sites.env` của LXC web). Có thì trang HTML kèm
    /// `Link: <…>; rel="canonical"`. Chỉ nhận `https://` hoặc `http://`.
    pub dia_chi_trang: Option<String>,
    /// Đăng nhập chung (`QID_*`); `None` thì trang không có đăng nhập.
    pub dang_nhap: Option<DangNhap>,
    /// Đồng hồ thử, chỉ để so với bản Python (`golden_web.py`): bật khi
    /// `KHK_DEBUG_CLOCK=1`. Khi bật, "bây giờ" lấy từ header `X-KHK-Test-Now` của yêu cầu, rồi từ
    /// `KHK_TEST_NOW`, dạng giờ Việt Nam `YYYY-MM-DD HH:MM[:SS]`. Chỉ có khi build với tính năng
    /// `test-hooks`; bản phát hành không đọc các biến và header này.
    #[cfg(feature = "test-hooks")]
    pub dong_ho_thu: Option<DongHoThu>,
}

/// Đồng hồ thử (xem [`CauHinh::dong_ho_thu`]).
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DongHoThu {
    /// Giờ mặc định (micro giây UTC kể từ 1970), từ `KHK_TEST_NOW`.
    pub mac_dinh: Option<i64>,
}

/// Đọc giờ Việt Nam `YYYY-MM-DD HH:MM[:SS]` thành micro giây UTC kể từ 1970.
#[cfg(feature = "test-hooks")]
pub(crate) fn doc_gio_thu(s: &str) -> Option<i64> {
    let s = strip_py(s);
    let so = |a: usize, b: usize| s.get(a..b)?.parse::<u32>().ok();
    let giay = if s.len() == 19 && s.as_bytes()[16] == b':' {
        so(17, 19)?
    } else if s.len() == 16 {
        0
    } else {
        return None;
    };
    let b = s.as_bytes();
    if b[4] != b'-' || b[7] != b'-' || b[10] != b' ' || b[13] != b':' {
        return None;
    }
    let m = khk_lich::thoi_gian::Moc::tu_ngay_gio(
        i32::try_from(so(0, 4)?).ok()?,
        so(5, 7)?,
        so(8, 10)?,
        so(11, 13)?,
        so(14, 16)?,
        giay,
    )?;
    Some(m.micro() - 7 * 3_600_000_000)
}

/// Lỗi đọc cấu hình: tên biến và giá trị không đổi được sang số.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiCauHinh(pub String);

impl std::fmt::Display for LoiCauHinh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoiCauHinh {}

/// Khoảng trắng theo `str.strip()` của Python, trong phạm vi Latin-1.
pub(crate) fn la_khoang_trang_py(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0b}' | '\u{0c}' | '\r' | '\u{1c}'..='\u{1f}' | ' ' | '\u{85}' | '\u{a0}'
    ) || (c > '\u{ff}' && c.is_whitespace())
}

/// `str.strip()` của Python.
pub(crate) fn strip_py(s: &str) -> &str {
    s.trim_matches(la_khoang_trang_py)
}

/// Bỏ dấu `_` đặt đúng chỗ (giữa hai chữ số) như Python cho phép trong `int()` và `float()`.
fn bo_gach_duoi(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in b.iter().enumerate() {
        if c == b'_' {
            let truoc = i > 0 && b[i - 1].is_ascii_digit();
            let sau = b.get(i + 1).is_some_and(u8::is_ascii_digit);
            if !(truoc && sau) {
                return None;
            }
        } else {
            out.push(char::from(c));
        }
    }
    Some(out)
}

/// `int(s)` của Python cho chuỗi (chỉ chữ số ASCII).
pub(crate) fn int_py(s: &str) -> Option<i128> {
    let t = strip_py(s);
    if !t.is_ascii() {
        return None;
    }
    let (dau, so) = match t.as_bytes().first() {
        Some(b'-') => (-1, &t[1..]),
        Some(b'+') => (1, &t[1..]),
        _ => (1, t),
    };
    if so.is_empty() || !so.as_bytes()[0].is_ascii_digit() {
        return None;
    }
    let so = bo_gach_duoi(so)?;
    if !so.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    so.parse::<i128>().ok().map(|n| dau * n)
}

/// `float(s)` của Python cho chuỗi: số thập phân, `inf`, `infinity`, `nan`, có dấu.
pub(crate) fn float_py(s: &str) -> Option<f64> {
    let t = strip_py(s);
    if !t.is_ascii() || t.is_empty() {
        return None;
    }
    let khong_dau = t.trim_start_matches(['+', '-']);
    if t.len() - khong_dau.len() > 1 {
        return None;
    }
    let thap = khong_dau.to_ascii_lowercase();
    if matches!(thap.as_str(), "inf" | "infinity" | "nan") {
        return t.parse::<f64>().ok();
    }
    if !khong_dau
        .bytes()
        .all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-' | b'_'))
    {
        return None;
    }
    bo_gach_duoi(t)?.parse::<f64>().ok()
}

/// `max(a, b)` của Python cho số thực: giữ `a` trừ khi `b > a` (NaN giữ `a`).
fn max_py(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

struct Doc<'a> {
    env: &'a HashMap<String, String>,
}

impl Doc<'_> {
    fn chuoi(&self, ten: &str, mac_dinh: &str) -> String {
        self.env
            .get(ten)
            .cloned()
            .unwrap_or_else(|| mac_dinh.to_owned())
    }

    fn so_nguyen(&self, ten: &str, mac_dinh: &str) -> Result<i128, LoiCauHinh> {
        let v = self.chuoi(ten, mac_dinh);
        int_py(&v).ok_or_else(|| {
            LoiCauHinh(format!(
                "{ten}: invalid literal for int() with base 10: {v:?}"
            ))
        })
    }

    fn so_thuc(&self, ten: &str, mac_dinh: &str) -> Result<f64, LoiCauHinh> {
        let v = self.chuoi(ten, mac_dinh);
        float_py(&v)
            .ok_or_else(|| LoiCauHinh(format!("{ten}: could not convert string to float: {v:?}")))
    }

    /// `max(1, int(...))`, chặn trên ở `u64::MAX`.
    fn it_nhat_1(&self, ten: &str, mac_dinh: &str) -> Result<u64, LoiCauHinh> {
        let n = self.so_nguyen(ten, mac_dinh)?.max(1);
        Ok(u64::try_from(n).unwrap_or(u64::MAX))
    }
}

impl CauHinh {
    /// Đọc cấu hình từ một bảng biến môi trường (thường là `std::env::vars()`).
    ///
    /// # Errors
    ///
    /// Trả [`LoiCauHinh`] khi một biến số không đổi được sang số (bản Python dừng với
    /// `ValueError`).
    pub fn tu_env(env: &HashMap<String, String>) -> Result<Self, LoiCauHinh> {
        let d = Doc { env };
        let port = d.so_nguyen("KHK_PORT", "8787")?;
        let port = u16::try_from(port)
            .map_err(|_| LoiCauHinh(format!("KHK_PORT: port must be 0-65535: {port}")))?;
        let token = Some(d.chuoi("KHK_TOKEN", "")).filter(|t| !t.is_empty());
        // Chưa đặt `KHK_CORS_ORIGINS` thì cho trang nhà (`QHOME_URL_DASHBOARD` trong
        // `/etc/qhome/sites.env` của LXC web) gọi `/api/lich-ngay`.
        let cors_mac_dinh = d.chuoi("QHOME_URL_DASHBOARD", "");
        let cors = d
            .chuoi("KHK_CORS_ORIGINS", &cors_mac_dinh)
            .split(',')
            .filter(|o| !strip_py(o).is_empty())
            .map(|o| strip_py(o).trim_end_matches('/').to_owned())
            .collect();
        let frame = strip_py(&d.chuoi("KHK_FRAME_ANCESTORS", "'self'")).to_owned();
        let frame_ancestors = if frame.is_empty() {
            "'self'".to_owned()
        } else {
            frame
        };
        let base = format!(
            "/{}",
            strip_py(&d.chuoi("KHK_BASE_PATH", "")).trim_matches('/')
        );
        let base_path = if base == "/" { String::new() } else { base };
        let bo_dem = d.so_nguyen("KHK_RESULT_CACHE", "256")?.max(0);
        let dang_nhap = dang_nhap(env, &base_path)?;
        Ok(Self {
            host: d.chuoi("KHK_HOST", "127.0.0.1"),
            port,
            token,
            cho_phep_khong_ma: env.get("KHK_ALLOW_NO_TOKEN").map(String::as_str) == Some("1"),
            cors,
            frame_ancestors,
            so_tinh_cung_luc: usize::try_from(d.it_nhat_1("KHK_MAX_CONCURRENCY", "4")?)
                .unwrap_or(usize::MAX),
            thoi_gian_tinh: d.so_thuc("KHK_TIMEOUT_S", TIMEOUT_MAC_DINH)?,
            base_path,
            sai_ma_toi_da: d.it_nhat_1("KHK_AUTH_MAX_FAILS", "5")?,
            thoi_gian_khoa: max_py(1.0, d.so_thuc("KHK_AUTH_LOCK_S", "900")?),
            sai_ma_chung_toi_da: d.it_nhat_1("KHK_AUTH_GLOBAL_MAX_FAILS", "30")?,
            tin_proxy: env.get("KHK_TRUST_PROXY").map(String::as_str) == Some("1"),
            header_ip: strip_py(&d.chuoi("KHK_CLIENT_IP_HEADER", "")).to_owned(),
            yeu_cau_moi_phut: d.it_nhat_1("KHK_RATE_PER_MIN", "240")?,
            phep_tinh_moi_phut: d.it_nhat_1("KHK_COMPUTE_PER_MIN", "30")?,
            phep_tinh_chung_moi_phut: d.it_nhat_1("KHK_COMPUTE_GLOBAL_PER_MIN", "120")?,
            bo_dem: usize::try_from(bo_dem).unwrap_or(usize::MAX),
            bo_dem_giay: max_py(1.0, d.so_thuc("KHK_RESULT_CACHE_S", "600")?),
            ket_noi_toi_da: usize::try_from(d.it_nhat_1("KHK_MAX_CONNECTIONS", "64")?)
                .unwrap_or(usize::MAX),
            cho_doc_ghi: max_py(1.0, d.so_thuc("KHK_IO_TIMEOUT_S", "15")?),
            thu_muc_tinh: env
                .get("KHK_STATIC_DIR")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
            tep_hom_nay: env
                .get("KHK_HOM_NAY_FILE")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
            dia_chi_trang: dia_chi_trang(&d.chuoi("KHK_SITE_URL", &d.chuoi("QHOME_URL_KHK", ""))),
            dang_nhap,
            #[cfg(feature = "test-hooks")]
            dong_ho_thu: (env.get("KHK_DEBUG_CLOCK").map(String::as_str) == Some("1")).then(|| {
                DongHoThu {
                    mac_dinh: env.get("KHK_TEST_NOW").and_then(|s| doc_gio_thu(s)),
                }
            }),
        })
    }

    /// Từ chối mở ra mạng khi chưa có mã truy cập, như `Config.check`.
    ///
    /// # Errors
    ///
    /// Trả lời báo (cùng câu với bản Python) khi `KHK_HOST` không phải loopback, chưa đặt
    /// `KHK_TOKEN` và chưa đặt `KHK_ALLOW_NO_TOKEN=1`.
    pub fn kiem(&self) -> Result<(), LoiCauHinh> {
        if !la_loopback(&self.host) && self.token.is_none() && !self.cho_phep_khong_ma {
            return Err(LoiCauHinh(
                "Từ chối khởi động: KHK_HOST mở ra mạng nhưng chưa đặt KHK_TOKEN. \
                 Đặt KHK_TOKEN, hoặc KHK_ALLOW_NO_TOKEN=1 nếu đã có lớp bảo vệ khác phía trước."
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

/// `_is_loopback` của `server.py`: `localhost`, hoặc địa chỉ IP loopback (kể cả IPv4 ánh xạ
/// trong IPv6, như `ipaddress` của Python 3.13).
pub(crate) fn la_loopback(host: &str) -> bool {
    if host.is_empty() || host == "localhost" {
        return host == "localhost";
    }
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => v4.is_loopback(),
        Ok(IpAddr::V6(v6)) => v6
            .to_ipv4_mapped()
            .map_or_else(|| v6.is_loopback(), |v4| v4.is_loopback()),
        Err(_) => false,
    }
}

/// Chuẩn hóa địa chỉ trang: bỏ khoảng trắng, thêm `/` cuối; rỗng, không phải http(s) hoặc có ký tự
/// ngoài ASCII in được thì bỏ qua.
fn dia_chi_trang(v: &str) -> Option<String> {
    let v = v.trim();
    let hop_le = (v.starts_with("https://") || v.starts_with("http://"))
        && v.len() > "https://".len()
        && v.bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'<' | b'>' | b'"'));
    hop_le.then(|| format!("{}/", v.trim_end_matches('/')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(cap: &[(&str, &str)]) -> HashMap<String, String> {
        cap.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn mac_dinh_nhu_python() {
        let c = CauHinh::tu_env(&env(&[])).unwrap();
        assert_eq!(c.host, "127.0.0.1");
        assert_eq!(c.port, 8787);
        assert!(c.token.is_none());
        assert_eq!(c.frame_ancestors, "'self'");
        assert_eq!(c.so_tinh_cung_luc, 4);
        assert!((c.thoi_gian_tinh - 30.0).abs() < f64::EPSILON);
        assert_eq!(c.base_path, "");
        assert_eq!(c.bo_dem, 256);
        assert_eq!(c.ket_noi_toi_da, 64);
        assert!(c.kiem().is_ok());
    }

    #[test]
    fn chan_gia_tri() {
        let c = CauHinh::tu_env(&env(&[
            ("KHK_MAX_CONCURRENCY", "0"),
            ("KHK_RESULT_CACHE", "-5"),
            ("KHK_AUTH_LOCK_S", "nan"),
            ("KHK_IO_TIMEOUT_S", " 0.5 "),
            ("KHK_BASE_PATH", " //khk/ "),
            ("KHK_CORS_ORIGINS", " https://a.vn/ ,, *"),
            ("KHK_FRAME_ANCESTORS", "   "),
            ("KHK_RATE_PER_MIN", "1_000"),
        ]))
        .unwrap();
        assert_eq!(c.so_tinh_cung_luc, 1);
        assert_eq!(c.bo_dem, 0);
        assert!((c.thoi_gian_khoa - 1.0).abs() < f64::EPSILON);
        assert!((c.cho_doc_ghi - 1.0).abs() < f64::EPSILON);
        assert_eq!(c.base_path, "/khk");
        assert_eq!(c.cors, vec!["https://a.vn", "*"]);
        assert_eq!(c.frame_ancestors, "'self'");
        assert_eq!(c.yeu_cau_moi_phut, 1000);
        assert!(CauHinh::tu_env(&env(&[("KHK_PORT", "x")])).is_err());
        assert!(CauHinh::tu_env(&env(&[("KHK_PORT", "1__0")])).is_err());
    }

    #[test]
    fn dong_ho_thu_chi_khi_co_tinh_nang() {
        let c = CauHinh::tu_env(&env(&[
            ("KHK_DEBUG_CLOCK", "1"),
            ("KHK_TEST_NOW", "2001-02-03 10:00"),
        ]))
        .unwrap();
        #[cfg(feature = "test-hooks")]
        assert_eq!(
            c.dong_ho_thu,
            Some(DongHoThu {
                mac_dinh: doc_gio_thu("2001-02-03 10:00")
            })
        );
        // Bản không có `test-hooks` không có trường này; xem thêm tests/dong_ho.rs.
        let _ = c;
    }

    /// `KHK_GIAO_DIEN` (chọn giao diện cũ, bản 2.0) đã bỏ: tệp cấu hình còn dòng này vẫn chạy.
    #[test]
    fn bo_qua_khk_giao_dien() {
        for v in ["moi", "cu", "x"] {
            assert!(CauHinh::tu_env(&env(&[("KHK_GIAO_DIEN", v)])).is_ok());
        }
    }

    #[test]
    fn thu_muc_tinh() {
        assert_eq!(CauHinh::tu_env(&env(&[])).unwrap().thu_muc_tinh, None);
        assert_eq!(
            CauHinh::tu_env(&env(&[("KHK_STATIC_DIR", "")]))
                .unwrap()
                .thu_muc_tinh,
            None
        );
        assert_eq!(
            CauHinh::tu_env(&env(&[("KHK_STATIC_DIR", "/tmp/x")]))
                .unwrap()
                .thu_muc_tinh,
            Some(PathBuf::from("/tmp/x"))
        );
    }

    #[test]
    fn kiem_mo_ra_mang() {
        let mo = CauHinh::tu_env(&env(&[("KHK_HOST", "0.0.0.0")])).unwrap();
        assert!(mo.kiem().is_err());
        let co_ma = CauHinh::tu_env(&env(&[("KHK_HOST", "0.0.0.0"), ("KHK_TOKEN", "x")])).unwrap();
        assert!(co_ma.kiem().is_ok());
        assert!(la_loopback("::ffff:127.0.0.1"));
        assert!(la_loopback("localhost"));
        assert!(!la_loopback(""));
        assert!(!la_loopback("::"));
    }

    #[test]
    fn so_kieu_python() {
        assert_eq!(int_py(" +12 "), Some(12));
        assert_eq!(int_py("1_2"), Some(12));
        assert_eq!(int_py("_12"), None);
        assert_eq!(int_py("1.0"), None);
        assert_eq!(float_py("inf"), Some(f64::INFINITY));
        assert_eq!(float_py("-Infinity"), Some(f64::NEG_INFINITY));
        assert_eq!(float_py("1e3"), Some(1000.0));
        assert_eq!(float_py(".5"), Some(0.5));
        assert_eq!(float_py("--1"), None);
        assert_eq!(float_py("0x10"), None);
    }

    #[test]
    fn cors_mac_dinh_la_trang_nha() {
        let c = CauHinh::tu_env(&env(&[("QHOME_URL_DASHBOARD", "https://qhome.cloud/")])).unwrap();
        assert_eq!(c.cors, vec!["https://qhome.cloud"]);
        let c = CauHinh::tu_env(&env(&[
            ("QHOME_URL_DASHBOARD", "https://qhome.cloud/"),
            ("KHK_CORS_ORIGINS", ""),
        ]))
        .unwrap();
        assert_eq!(c.cors, Vec::<String>::new());
        let c = CauHinh::tu_env(&env(&[
            ("QHOME_URL_DASHBOARD", "https://qhome.cloud/"),
            ("KHK_CORS_ORIGINS", "https://a.vn"),
        ]))
        .unwrap();
        assert_eq!(c.cors, vec!["https://a.vn"]);
        assert_eq!(
            CauHinh::tu_env(&env(&[])).unwrap().cors,
            Vec::<String>::new()
        );
    }

    #[test]
    fn dia_chi_trang_tu_env() {
        let c = CauHinh::tu_env(&env(&[("QHOME_URL_KHK", "https://mystic.qhome.cloud/")])).unwrap();
        assert_eq!(
            c.dia_chi_trang.as_deref(),
            Some("https://mystic.qhome.cloud/")
        );
        let c = CauHinh::tu_env(&env(&[
            ("QHOME_URL_KHK", "https://mystic.qhome.cloud/"),
            ("KHK_SITE_URL", " https://a.vn "),
        ]))
        .unwrap();
        assert_eq!(c.dia_chi_trang.as_deref(), Some("https://a.vn/"));
        for xau in [
            "",
            "ftp://a.vn",
            "https://",
            "https://a b",
            "https://a.vn/<x>",
        ] {
            let c = CauHinh::tu_env(&env(&[("KHK_SITE_URL", xau)])).unwrap();
            assert_eq!(c.dia_chi_trang, None, "{xau}");
        }
        assert_eq!(CauHinh::tu_env(&env(&[])).unwrap().dia_chi_trang, None);
    }

    #[test]
    fn dang_nhap_tat_san_va_kiem_luc_khoi_dong() {
        let tam = std::env::temp_dir().join(format!("khk-cau-hinh-{}", std::process::id()));
        let tam = tam.to_string_lossy().into_owned();
        let du = [
            ("QID_CLIENT_ID", "khk"),
            ("QID_CLIENT_SECRET", "bi-mat-thu"),
            ("QID_REDIRECT_URL", "https://a.vn/auth/callback"),
            ("STATE_DIRECTORY", tam.as_str()),
        ];
        assert!(CauHinh::tu_env(&env(&[])).unwrap().dang_nhap.is_none());
        let c = CauHinh::tu_env(&env(&du)).unwrap();
        assert!(!c.dang_nhap.as_ref().unwrap().nut_khach);
        assert!(!format!("{c:?}").contains("bi-mat-thu"));
        for hong in [
            vec![du[0]],
            du[..3].to_vec(),
            vec![
                du[0],
                du[1],
                ("QID_REDIRECT_URL", "http://a.vn/auth/callback"),
                du[3],
            ],
            vec![du[0], du[1], du[2], du[3], ("KHK_BASE_PATH", "/khk")],
        ] {
            let loi = CauHinh::tu_env(&env(&hong)).unwrap_err().to_string();
            assert!(!loi.contains("bi-mat-thu"), "{loi}");
        }
        std::fs::remove_dir_all(&tam).unwrap();
    }
}
