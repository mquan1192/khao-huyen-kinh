//! Các lớp phòng vệ của `web/server.py`: khóa khi dò mã (`Throttle`, `GlobalThrottle`), giới
//! hạn tần suất (`RateLimit`) và khóa đếm theo IP (`ip_key`). Thời gian là giây đơn điệu.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};

fn khoa<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Chặn dò mã theo IP: sai quá `toi_da` lần trong `giay` giây thì khóa `giay` giây.
#[derive(Debug)]
pub(crate) struct KhoaSaiMa {
    toi_da: usize,
    giay: f64,
    trang_thai: Mutex<SaiMa>,
}

#[derive(Debug, Default)]
struct SaiMa {
    lan_sai: HashMap<String, Vec<f64>>,
    den: HashMap<String, f64>,
}

impl KhoaSaiMa {
    pub(crate) fn new(toi_da: u64, giay: f64) -> Self {
        Self {
            toi_da: usize::try_from(toi_da).unwrap_or(usize::MAX),
            giay,
            trang_thai: Mutex::default(),
        }
    }

    /// Số giây còn bị khóa (0 khi không khóa).
    pub(crate) fn con_khoa(&self, ip: &str, now: f64) -> f64 {
        let mut s = khoa(&self.trang_thai);
        let con = s.den.get(ip).copied().unwrap_or(0.0) - now;
        if con <= 0.0 {
            s.den.remove(ip);
            return 0.0;
        }
        con
    }

    pub(crate) fn sai(&self, ip: &str, now: f64) {
        let mut s = khoa(&self.trang_thai);
        let mut gan: Vec<f64> = s.lan_sai.get(ip).map_or_else(Vec::new, |v| {
            v.iter().copied().filter(|t| now - t < self.giay).collect()
        });
        gan.push(now);
        if gan.len() >= self.toi_da {
            s.den.insert(ip.to_owned(), now + self.giay);
            gan.clear();
        }
        s.lan_sai.insert(ip.to_owned(), gan);
        if s.lan_sai.len() > 10_000 {
            // chống phình bộ nhớ khi bị quét từ nhiều IP
            let giay = self.giay;
            s.lan_sai
                .retain(|_, v| v.last().is_some_and(|t| now - t < giay));
        }
    }

    pub(crate) fn dung(&self, ip: &str) {
        khoa(&self.trang_thai).lan_sai.remove(ip);
    }
}

/// Chặn dò mã phân tán: tổng số lần sai của mọi IP vượt `toi_da` trong `giay` giây thì khóa
/// chung; IP đã nhập đúng trong `tin_giay` giây gần đây vẫn vào được.
#[derive(Debug)]
pub(crate) struct KhoaChung {
    toi_da: usize,
    giay: f64,
    tin_giay: f64,
    trang_thai: Mutex<SaiChung>,
}

#[derive(Debug, Default)]
struct SaiChung {
    lan_sai: Vec<f64>,
    den: f64,
    dung: HashMap<String, f64>,
}

impl KhoaChung {
    pub(crate) fn new(toi_da: u64, giay: f64) -> Self {
        Self {
            toi_da: usize::try_from(toi_da).unwrap_or(usize::MAX),
            giay,
            tin_giay: 30.0 * 86400.0,
            trang_thai: Mutex::default(),
        }
    }

    pub(crate) fn con_khoa(&self, ip: &str, now: f64) -> f64 {
        let s = khoa(&self.trang_thai);
        let con = s.den - now;
        if con <= 0.0 || now - s.dung.get(ip).copied().unwrap_or(-1e18) < self.tin_giay {
            return 0.0;
        }
        con
    }

    /// Ghi một lần sai; trả `true` nếu lần này bật khóa chung.
    pub(crate) fn sai(&self, now: f64) -> bool {
        let mut s = khoa(&self.trang_thai);
        let giay = self.giay;
        s.lan_sai.retain(|t| now - t < giay);
        s.lan_sai.push(now);
        if s.lan_sai.len() >= self.toi_da && s.den <= now {
            s.den = now + self.giay;
            s.lan_sai.clear();
            return true;
        }
        false
    }

    pub(crate) fn dung(&self, ip: &str, now: f64) {
        let mut s = khoa(&self.trang_thai);
        s.dung.insert(ip.to_owned(), now);
        if s.dung.len() > 1000 {
            let mut cac: Vec<(String, f64)> = s.dung.drain().collect();
            cac.sort_by(|a, b| a.1.total_cmp(&b.1));
            let bo = cac.len() - 500;
            s.dung = cac.into_iter().skip(bo).collect();
        }
    }
}

/// Thùng token theo IP: `moi_phut` yêu cầu mỗi phút, dồn tối đa `moi_phut`.
#[derive(Debug)]
pub(crate) struct GioiHan {
    toc_do: f64,
    tran: f64,
    thung: Mutex<HashMap<String, (f64, f64)>>,
}

impl GioiHan {
    #[expect(
        clippy::cast_precision_loss,
        reason = "như `per_min / 60.0` và `float(per_min)` của Python"
    )]
    pub(crate) fn new(moi_phut: u64) -> Self {
        Self {
            toc_do: moi_phut as f64 / 60.0,
            tran: moi_phut as f64,
            thung: Mutex::default(),
        }
    }

    pub(crate) fn cho(&self, ip: &str, now: f64) -> bool {
        let mut thung = khoa(&self.thung);
        let (token, truoc) = thung.get(ip).copied().unwrap_or((self.tran, now));
        let token = self.tran.min(token + (now - truoc) * self.toc_do);
        let ok = token >= 1.0;
        thung.insert(ip.to_owned(), (if ok { token - 1.0 } else { token }, now));
        if thung.len() > 10_000 {
            // bỏ thùng đã đầy lại (IP lâu không gửi)
            let day = self.tran / self.toc_do;
            thung.retain(|_, v| now - v.1 < day);
        }
        ok
    }
}

/// Khóa đếm giới hạn theo IP (`ip_key`): IPv4 giữ nguyên, IPv6 gom theo dải /64 (bỏ phần vùng
/// `%eth0`), IPv4 ánh xạ trong IPv6 đổi về IPv4; chuỗi không phải IP giữ nguyên.
pub(crate) fn ip_key(ip: &str) -> String {
    let (dia_chi, vung) = match ip.split_once('%') {
        Some((a, z)) => (a, Some(z)),
        None => (ip, None),
    };
    if vung.is_some_and(|z| z.is_empty() || z.contains('%')) {
        return ip.to_owned();
    }
    match dia_chi.parse::<IpAddr>() {
        Err(_) => ip.to_owned(),
        Ok(IpAddr::V4(_)) if vung.is_some() => ip.to_owned(),
        Ok(IpAddr::V4(v4)) => v4.to_string(),
        Ok(IpAddr::V6(v6)) => v6.to_ipv4_mapped().map_or_else(
            || {
                let mang = u128::from(v6) & (u128::MAX << 64);
                format!("{}/64", std::net::Ipv6Addr::from(mang))
            },
            |v4| v4.to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ip_key_nhu_python() {
        assert_eq!(ip_key("1.2.3.4"), "1.2.3.4");
        assert_eq!(ip_key("::ffff:1.2.3.4"), "1.2.3.4");
        assert_eq!(ip_key("2001:db8:1:2:3:4:5:6"), "2001:db8:1:2::/64");
        assert_eq!(ip_key("::1"), "::/64");
        assert_eq!(ip_key("abc"), "abc");
        assert_eq!(ip_key("01.2.3.4"), "01.2.3.4");
        assert_eq!(ip_key("fe80::1%eth0"), "fe80::/64");
        assert_eq!(ip_key("1.2.3.4%x"), "1.2.3.4%x");
        assert_eq!(ip_key("fe80::1%"), "fe80::1%");
    }

    #[test]
    fn khoa_sau_n_lan_sai() {
        let t = KhoaSaiMa::new(3, 100.0);
        t.sai("a", 0.0);
        t.sai("a", 1.0);
        assert!(t.con_khoa("a", 1.0) <= 0.0);
        t.sai("a", 2.0);
        assert!((t.con_khoa("a", 2.0) - 100.0).abs() < 1e-9);
        assert!(t.con_khoa("a", 102.0) <= 0.0);
    }

    #[test]
    fn khoa_chung_tha_ip_quen() {
        let g = KhoaChung::new(2, 50.0);
        g.dung("quen", 0.0);
        assert!(!g.sai(1.0));
        assert!(g.sai(2.0));
        assert!(g.con_khoa("la", 3.0) > 0.0);
        assert!(g.con_khoa("quen", 3.0) <= 0.0);
    }

    #[test]
    fn thung_token() {
        let r = GioiHan::new(2);
        assert!(r.cho("a", 0.0));
        assert!(r.cho("a", 0.0));
        assert!(!r.cho("a", 0.0));
        assert!(r.cho("a", 30.0));
    }
}
