//! Tài sản của giao diện mới (`web/giao-dien`), nhúng lúc build với tên băm (`build.rs`), phục vụ
//! dưới `/a/<tên>.<10 hex>.<đuôi>`: chọn bản brotli, gzip hay bản gốc theo `Accept-Encoding`, giữ một
//! năm (`immutable`), `Vary: Accept-Encoding`, `ETag` theo nội dung và mã hóa.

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
    fn hau_to(self) -> &'static str {
        match self {
            Self::Brotli => "-br",
            Self::Gzip => "-gz",
            Self::Goc => "",
        }
    }
}

/// `Accept-Encoding` có nhận `ma` không (tên khớp hoặc `*`, `q` khác 0).
fn nhan(accept: &str, ma: &str) -> bool {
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

#[cfg(test)]
mod tests {
    use super::{MaHoa, TAI_SAN, nhan, tim};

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
