//! Tài sản của giao diện mới (`web/giao-dien`), nhúng lúc build với tên băm (`build.rs`), phục vụ
//! dưới `/a/<tên>.<10 hex>.<đuôi>`: chọn bản brotli, gzip hay bản gốc theo `Accept-Encoding`, giữ một
//! năm (`immutable`), `Vary: Accept-Encoding`, `ETag` theo nội dung và mã hóa.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use axum::body::Bytes;
use khk_ngon_ngu::Ngu;

/// Một tệp của `web/giao-dien` nhúng lúc build.
#[derive(Debug)]
pub(crate) struct TaiSanNhung {
    /// Đường dẫn tương đối trong `web/giao-dien` (`css/nen.css`).
    pub(crate) ten: &'static str,
    /// Tên phục vụ dưới `/a/` (`nen.3f9c0a1b2d.css`).
    pub(crate) ten_bam: &'static str,
    /// Nội dung gốc.
    pub(crate) than: &'static [u8],
    /// Bản gzip, khi nhỏ hơn bản gốc.
    pub(crate) gz: Option<&'static [u8]>,
    /// Bản brotli, khi nhỏ hơn bản gốc.
    pub(crate) br: Option<&'static [u8]>,
    /// 32 ký tự hex đầu của SHA-256 nội dung gốc.
    pub(crate) etag: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/giao_dien_nhung.rs"));

/// Tài sản theo tên băm.
pub(crate) fn tim(ten_bam: &str) -> Option<&'static TaiSanNhung> {
    TAI_SAN
        .binary_search_by(|t| t.ten_bam.cmp(ten_bam))
        .ok()
        .map(|i| &TAI_SAN[i])
}

/// Bản đã dịch, giữ theo tên tệp và ngôn ngữ (số tệp cố định nên không cần dọn).
static DA_DICH: Mutex<BTreeMap<(&'static str, &'static str), Bytes>> = Mutex::new(BTreeMap::new());

/// Nội dung đã dịch của tệp JavaScript hoặc dữ liệu giải nghĩa; `None` với tệp không có chữ để dịch.
pub(crate) fn da_dich(t: &'static TaiSanNhung, ngu: Ngu) -> Option<Bytes> {
    let khoa = (t.ten, ngu.ma());
    let giu = || DA_DICH.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(b) = giu().get(&khoa) {
        return Some(b.clone());
    }
    let goc = std::str::from_utf8(t.than).ok()?;
    let ra = match t.ten {
        "du-lieu/tu-dien.json" => khk_ngon_ngu::dich_tu_dien(goc, ngu)?,
        "du-lieu/chu-han.json" => khk_ngon_ngu::dich_chu_han(goc, ngu)?,
        ten if ten.rsplit('.').next() == Some("js") => khk_ngon_ngu::dich_js(goc, ngu),
        _ => return None,
    };
    let ra = Bytes::from(ra);
    giu().insert(khoa, ra.clone());
    Some(ra)
}

/// Bảng tên logic → tên băm cho `khk-giao-dien`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct BangTaiSan;

impl khk_giao_dien::TaiSan for BangTaiSan {
    fn ten_bam(&self, ten: &str) -> Option<&str> {
        TAI_SAN.iter().find(|t| t.ten == ten).map(|t| t.ten_bam)
    }
}

/// Mã hóa gửi đi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MaHoa {
    /// `Content-Encoding: br`.
    Brotli,
    /// `Content-Encoding: gzip`.
    Gzip,
    /// Bản gốc.
    Goc,
}

impl MaHoa {
    /// Giá trị `Content-Encoding`, `None` cho bản gốc.
    pub(crate) fn ten(self) -> Option<&'static str> {
        match self {
            Self::Brotli => Some("br"),
            Self::Gzip => Some("gzip"),
            Self::Goc => None,
        }
    }

    /// Hậu tố thêm vào `ETag` để mỗi bản mã hóa có thẻ riêng.
    pub(crate) fn hau_to(self) -> &'static str {
        match self {
            Self::Brotli => "-br",
            Self::Gzip => "-gz",
            Self::Goc => "",
        }
    }
}

/// `Accept-Encoding` có nhận `ma` không (tên khớp hoặc `*`, `q` khác 0).
pub(crate) fn nhan(accept: &str, ma: &str) -> bool {
    let mut ket_qua = None;
    for phan in accept.split(',') {
        let mut cac = phan.split(';');
        let ten = cac.next().unwrap_or("").trim().to_ascii_lowercase();
        let q_khong = cac.any(|p| {
            p.trim()
                .strip_prefix("q=")
                .and_then(|q| q.trim().parse::<f64>().ok())
                .is_some_and(|q| q <= 0.0)
        });
        if ten == ma {
            return !q_khong;
        }
        if ten == "*" {
            ket_qua = Some(!q_khong);
        }
    }
    ket_qua.unwrap_or(false)
}

impl TaiSanNhung {
    /// Chọn bản gửi theo `Accept-Encoding` (ưu tiên brotli, rồi gzip).
    pub(crate) fn chon(&self, accept: Option<&str>) -> (MaHoa, &'static [u8]) {
        let a = accept.unwrap_or("");
        if let Some(b) = self.br
            && nhan(a, "br")
        {
            return (MaHoa::Brotli, b);
        }
        if let Some(g) = self.gz
            && nhan(a, "gzip")
        {
            return (MaHoa::Gzip, g);
        }
        (MaHoa::Goc, self.than)
    }

    /// `ETag` của bản `ma`.
    pub(crate) fn etag(&self, ma: MaHoa) -> String {
        format!("\"{}{}\"", self.etag, ma.hau_to())
    }

    /// Mọi `ETag` của tài sản (để `If-None-Match` khớp với bản nào cũng được: tên đã băm theo nội dung).
    pub(crate) fn moi_etag(&self) -> [String; 3] {
        [
            self.etag(MaHoa::Goc),
            self.etag(MaHoa::Gzip),
            self.etag(MaHoa::Brotli),
        ]
    }
}

/// Thân nhỏ hơn mức này gửi nguyên: nén không lợi bao nhiêu.
const NEN_TU: usize = 1024;
/// Mức brotli khi nén lúc gửi: nhanh (khoảng vài ms cho 1 MB HTML), nhỏ gần bằng gzip mức 9.
const BROTLI_MUC: i32 = 5;
/// Mức gzip khi nén lúc gửi.
const GZIP_MUC: u32 = 6;

/// Chọn mã hóa cho một thân `dai` byte tạo lúc chạy (trang, đoạn HTML) theo `Accept-Encoding`.
pub(crate) fn chon_dong(accept: Option<&str>, dai: usize) -> MaHoa {
    let a = accept.unwrap_or("");
    if dai < NEN_TU {
        MaHoa::Goc
    } else if nhan(a, "br") {
        MaHoa::Brotli
    } else if nhan(a, "gzip") {
        MaHoa::Gzip
    } else {
        MaHoa::Goc
    }
}

/// Nén `than` theo `ma` (đã chọn bằng [`chon_dong`]); nén lỗi thì trả bản gốc.
pub(crate) fn nen(ma: MaHoa, than: Vec<u8>) -> (MaHoa, Vec<u8>) {
    use std::io::Write as _;
    let kq = match ma {
        MaHoa::Goc => return (ma, than),
        MaHoa::Brotli => {
            let mut ra = Vec::with_capacity(than.len() / 6);
            let tham_so = brotli::enc::BrotliEncoderParams {
                quality: BROTLI_MUC,
                lgwin: 22,
                ..Default::default()
            };
            brotli::BrotliCompress(&mut than.as_slice(), &mut ra, &tham_so).map(|_| ra)
        }
        MaHoa::Gzip => {
            let mut e = flate2::write::GzEncoder::new(
                Vec::with_capacity(than.len() / 5),
                flate2::Compression::new(GZIP_MUC),
            );
            e.write_all(&than).and_then(|()| e.finish())
        }
    };
    match kq {
        Ok(nen) => (ma, nen),
        Err(_) => (MaHoa::Goc, than),
    }
}

#[cfg(test)]
mod tests {
    use super::{MaHoa, TAI_SAN, chon_dong, nen, nhan, tim};

    #[test]
    fn nen_luc_gui() {
        use std::io::Read as _;
        let goc = "<p>Lá số Tử Vi</p>".repeat(200).into_bytes();
        assert_eq!(chon_dong(Some("gzip, br"), 10), MaHoa::Goc);
        assert_eq!(chon_dong(None, goc.len()), MaHoa::Goc);
        assert_eq!(chon_dong(Some("gzip, deflate"), goc.len()), MaHoa::Gzip);
        let (ma, br) = nen(chon_dong(Some("gzip, br"), goc.len()), goc.clone());
        assert_eq!(ma, MaHoa::Brotli);
        assert!(br.len() < goc.len() / 10);
        let mut ra = Vec::new();
        brotli::Decompressor::new(br.as_slice(), 4096)
            .read_to_end(&mut ra)
            .unwrap();
        assert_eq!(ra, goc);
        let (ma, gz) = nen(MaHoa::Gzip, goc.clone());
        assert_eq!(ma, MaHoa::Gzip);
        let mut ra = Vec::new();
        flate2::read::GzDecoder::new(gz.as_slice())
            .read_to_end(&mut ra)
            .unwrap();
        assert_eq!(ra, goc);
    }

    #[test]
    fn doc_accept_encoding() {
        assert!(nhan("gzip, deflate, br", "br"));
        assert!(nhan("br;q=0.5", "br"));
        assert!(!nhan("br;q=0, gzip", "br"));
        assert!(nhan("*", "gzip"));
        assert!(!nhan("*;q=0", "gzip"));
        assert!(!nhan("", "gzip"));
        assert!(nhan("GZIP", "gzip"));
        assert!(!nhan("identity", "br"));
    }

    #[test]
    fn bang_xep_va_ten_bam() {
        assert!(TAI_SAN.windows(2).all(|w| w[0].ten_bam < w[1].ten_bam));
        for t in TAI_SAN {
            let (than, duoi) = t.ten_bam.rsplit_once('.').unwrap();
            let (goc, bam) = than.rsplit_once('.').unwrap();
            assert_eq!(bam.len(), 10, "{}", t.ten_bam);
            assert!(t.ten.ends_with(&format!("{goc}.{duoi}")), "{}", t.ten);
            assert!(t.etag.starts_with(bam));
            assert!(std::ptr::eq(tim(t.ten_bam).unwrap(), t));
        }
        let core = TAI_SAN.iter().find(|t| t.ten == "core.js").unwrap();
        assert_eq!(core.chon(Some("gzip, br")).0, MaHoa::Brotli);
        assert_eq!(core.chon(Some("gzip")).0, MaHoa::Gzip);
        assert_eq!(core.chon(None).0, MaHoa::Goc);
    }

    /// Bản nhúng giống hệt `web/giao-dien` trên đĩa.
    #[test]
    fn nhung_giong_dia() {
        let goc = std::path::PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../web/giao-dien"
        ));
        for t in TAI_SAN {
            assert_eq!(std::fs::read(goc.join(t.ten)).unwrap(), t.than, "{}", t.ten);
        }
    }
}
