//! Bộ đệm kết quả tính trong RAM (`ResultCache` của `server.py`): LRU có hạn giờ, khóa là
//! SHA-256 của (môn, format, thân yêu cầu). Không ghi đĩa, không log.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::{Mutex, PoisonError};

use axum::body::Bytes;
use sha2::{Digest, Sha256};

/// Môn không đi qua bộ đệm (Sổ vận mệnh có nhật ký riêng, xuất Markdown); `phan/so` là Sổ vận mệnh của
/// giao diện mới.
const BO_QUA: [&str; 3] = ["van-menh", "xuat-md", "phan/so"];
/// Kết quả lớn hơn mức này không giữ.
const TOI_DA_MOI_MUC: usize = 2 * 1024 * 1024;
/// Tổng cỡ kết quả giữ trong RAM. Trang Lịch đã dịch nặng khoảng 140 KB, nên chỉ đếm số mục
/// (`KHK_RESULT_CACHE`) thì bộ đệm chiếm tới vài chục MB.
const TOI_DA_TONG: usize = 16 * 1024 * 1024;

#[derive(Debug)]
struct Muc {
    thu_tu: u64,
    het_han: f64,
    status: u16,
    than: Bytes,
}

#[derive(Debug, Default)]
struct TrangThai {
    muc: HashMap<String, Muc>,
    theo_thu_tu: BTreeMap<u64, String>,
    dem: u64,
    tong: usize,
}

impl TrangThai {
    fn len_cuoi(&mut self, khoa: &str) {
        self.dem += 1;
        let moi = self.dem;
        if let Some(m) = self.muc.get_mut(khoa) {
            self.theo_thu_tu.remove(&m.thu_tu);
            m.thu_tu = moi;
            self.theo_thu_tu.insert(moi, khoa.to_owned());
        }
    }

    fn bo(&mut self, khoa: &str) {
        if let Some(m) = self.muc.remove(khoa) {
            self.theo_thu_tu.remove(&m.thu_tu);
            self.tong -= m.than.len();
        }
    }
}

/// Bộ đệm kết quả.
#[derive(Debug)]
pub(crate) struct BoDem {
    co: usize,
    ttl: f64,
    trang_thai: Mutex<TrangThai>,
}

impl BoDem {
    pub(crate) fn new(co: usize, ttl: f64) -> Self {
        Self {
            co,
            ttl,
            trang_thai: Mutex::default(),
        }
    }

    /// Khóa của một yêu cầu; `None` với môn không đi qua bộ đệm.
    pub(crate) fn khoa(mon: &str, fmt: &str, raw: &[u8]) -> Option<String> {
        if BO_QUA.contains(&mon) {
            return None;
        }
        let mut h = Sha256::new();
        h.update(mon.as_bytes());
        h.update(b"\0");
        h.update(fmt.as_bytes());
        h.update(b"\0");
        h.update(raw);
        Some(hex(&h.finalize()))
    }

    pub(crate) fn lay(&self, khoa: &str, now: f64) -> Option<(u16, Bytes)> {
        if self.co == 0 {
            return None;
        }
        let mut s = self
            .trang_thai
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let (het_han, status, than) = {
            let m = s.muc.get(khoa)?;
            (m.het_han, m.status, m.than.clone())
        };
        if het_han < now {
            s.bo(khoa);
            return None;
        }
        s.len_cuoi(khoa);
        Some((status, than))
    }

    pub(crate) fn dat(&self, khoa: &str, status: u16, than: Bytes, now: f64) {
        if self.co == 0 || than.len() > TOI_DA_MOI_MUC {
            return;
        }
        let mut s = self
            .trang_thai
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        s.bo(khoa);
        s.dem += 1;
        let thu_tu = s.dem;
        s.tong += than.len();
        s.muc.insert(
            khoa.to_owned(),
            Muc {
                thu_tu,
                het_han: now + self.ttl,
                status,
                than,
            },
        );
        s.theo_thu_tu.insert(thu_tu, khoa.to_owned());
        while s.muc.len() > self.co || s.tong > TOI_DA_TONG {
            let Some(cu) = s.theo_thu_tu.values().next().cloned() else {
                break;
            };
            s.bo(&cu);
        }
    }
}

/// Chuỗi hex chữ thường.
pub(crate) fn hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        let _ = write!(s, "{x:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khoa_nhu_python() {
        // hashlib.sha256(b"bat-tu\0json\0{}").hexdigest()
        assert_eq!(
            BoDem::khoa("bat-tu", "json", b"{}").unwrap(),
            "b623c1ea55b41266dfaec7760a7f9b875256135eb783161f405904bc5f2183c9"
        );
        assert!(BoDem::khoa("van-menh", "json", b"{}").is_none());
        assert!(BoDem::khoa("phan/so", "html", b"{}").is_none());
        assert!(BoDem::khoa("phan/la-so", "html", b"{}").is_some());
    }

    #[test]
    fn lru_va_han_gio() {
        let c = BoDem::new(2, 10.0);
        c.dat("a", 200, Bytes::from_static(b"A"), 0.0);
        c.dat("b", 200, Bytes::from_static(b"B"), 0.0);
        assert!(c.lay("a", 1.0).is_some());
        c.dat("c", 422, Bytes::from_static(b"C"), 1.0);
        assert!(c.lay("b", 1.0).is_none());
        assert!(c.lay("a", 1.0).is_some());
        assert_eq!(c.lay("c", 11.0).map(|x| x.0), Some(422));
        assert!(c.lay("c", 11.5).is_none());
        let tat = BoDem::new(0, 10.0);
        tat.dat("a", 200, Bytes::from_static(b"A"), 0.0);
        assert!(tat.lay("a", 0.0).is_none());
    }

    #[test]
    fn tran_tong_co() {
        let c = BoDem::new(256, 10.0);
        let mot = Bytes::from(vec![0_u8; 1024 * 1024]);
        for i in 0..40 {
            c.dat(&i.to_string(), 200, mot.clone(), 0.0);
        }
        // Giữ đúng 16 mục 1 MB mới nhất, bỏ mục cũ trước.
        assert!(c.lay("23", 0.0).is_none());
        assert!(c.lay("24", 0.0).is_some());
        assert_eq!(c.trang_thai.lock().unwrap().tong, TOI_DA_TONG);
        // Ghi đè một mục không đếm hai lần; hết hạn thì trả lại chỗ.
        c.dat("39", 200, Bytes::from_static(b"A"), 0.0);
        assert_eq!(c.trang_thai.lock().unwrap().tong, 15 * 1024 * 1024 + 1);
        assert!(c.lay("39", 11.0).is_none());
        assert_eq!(c.trang_thai.lock().unwrap().tong, 15 * 1024 * 1024);
    }
}
