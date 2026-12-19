//! Tệp tĩnh từ `web/static`: kiểu nội dung như `mimetypes` của Python, `ETag` theo SHA-256 nội
//! dung (giữ trong RAM, đọc lại khi tệp đổi), `If-None-Match` theo RFC 9110.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::UNIX_EPOCH;

use axum::body::Bytes;
use sha2::{Digest, Sha256};

use crate::bo_dem::hex;

/// Bảng đuôi tệp → kiểu, sinh từ `mimetypes._types_map_default` của Python 3.13 cộng ba kiểu
/// `web/server.py` thêm (`.woff2`, `.svg`, `.webmanifest`). Không đọc `/etc/mime.types`.
const KIEU: [(&str, &str); 155] = [
    (".3g2", "audio/3gpp2"),
    (".3gp", "audio/3gpp"),
    (".3gpp", "audio/3gpp"),
    (".3gpp2", "audio/3gpp2"),
    (".a", "application/octet-stream"),
    (".aac", "audio/aac"),
    (".adts", "audio/aac"),
    (".ai", "application/postscript"),
    (".aif", "audio/x-aiff"),
    (".aifc", "audio/x-aiff"),
    (".aiff", "audio/x-aiff"),
    (".ass", "audio/aac"),
    (".au", "audio/basic"),
    (".avi", "video/x-msvideo"),
    (".avif", "image/avif"),
    (".bat", "text/plain"),
    (".bcpio", "application/x-bcpio"),
    (".bin", "application/octet-stream"),
    (".bmp", "image/bmp"),
    (".c", "text/plain"),
    (".cdf", "application/x-netcdf"),
    (".cpio", "application/x-cpio"),
    (".csh", "application/x-csh"),
    (".css", "text/css"),
    (".csv", "text/csv"),
    (".dll", "application/octet-stream"),
    (".doc", "application/msword"),
    (".dot", "application/msword"),
    (".dvi", "application/x-dvi"),
    (".eml", "message/rfc822"),
    (".eps", "application/postscript"),
    (".etx", "text/x-setext"),
    (".exe", "application/octet-stream"),
    (".gif", "image/gif"),
    (".gtar", "application/x-gtar"),
    (".h", "text/plain"),
    (".h5", "application/x-hdf5"),
    (".hdf", "application/x-hdf"),
    (".heic", "image/heic"),
    (".heif", "image/heif"),
    (".htm", "text/html"),
    (".html", "text/html"),
    (".ico", "image/vnd.microsoft.icon"),
    (".ief", "image/ief"),
    (".jpe", "image/jpeg"),
    (".jpeg", "image/jpeg"),
    (".jpg", "image/jpeg"),
    (".js", "text/javascript"),
    (".json", "application/json"),
    (".ksh", "text/plain"),
    (".latex", "application/x-latex"),
    (".loas", "audio/aac"),
    (".m1v", "video/mpeg"),
    (".m3u", "application/vnd.apple.mpegurl"),
    (".m3u8", "application/vnd.apple.mpegurl"),
    (".man", "application/x-troff-man"),
    (".markdown", "text/markdown"),
    (".md", "text/markdown"),
    (".me", "application/x-troff-me"),
    (".mht", "message/rfc822"),
    (".mhtml", "message/rfc822"),
    (".mif", "application/x-mif"),
    (".mjs", "text/javascript"),
    (".mov", "video/quicktime"),
    (".movie", "video/x-sgi-movie"),
    (".mp2", "audio/mpeg"),
    (".mp3", "audio/mpeg"),
    (".mp4", "video/mp4"),
    (".mpa", "video/mpeg"),
    (".mpe", "video/mpeg"),
    (".mpeg", "video/mpeg"),
    (".mpg", "video/mpeg"),
    (".ms", "application/x-troff-ms"),
    (".n3", "text/n3"),
    (".nc", "application/x-netcdf"),
    (".nq", "application/n-quads"),
    (".nt", "application/n-triples"),
    (".nws", "message/rfc822"),
    (".o", "application/octet-stream"),
    (".obj", "application/octet-stream"),
    (".oda", "application/oda"),
    (".opus", "audio/opus"),
    (".p12", "application/x-pkcs12"),
    (".p7c", "application/pkcs7-mime"),
    (".pbm", "image/x-portable-bitmap"),
    (".pdf", "application/pdf"),
    (".pfx", "application/x-pkcs12"),
    (".pgm", "image/x-portable-graymap"),
    (".pl", "text/plain"),
    (".png", "image/png"),
    (".pnm", "image/x-portable-anymap"),
    (".pot", "application/vnd.ms-powerpoint"),
    (".ppa", "application/vnd.ms-powerpoint"),
    (".ppm", "image/x-portable-pixmap"),
    (".pps", "application/vnd.ms-powerpoint"),
    (".ppt", "application/vnd.ms-powerpoint"),
    (".ps", "application/postscript"),
    (".pwz", "application/vnd.ms-powerpoint"),
    (".py", "text/x-python"),
    (".pyc", "application/x-python-code"),
    (".pyo", "application/x-python-code"),
    (".qt", "video/quicktime"),
    (".ra", "audio/x-pn-realaudio"),
    (".ram", "application/x-pn-realaudio"),
    (".ras", "image/x-cmu-raster"),
    (".rdf", "application/xml"),
    (".rgb", "image/x-rgb"),
    (".roff", "application/x-troff"),
    (".rst", "text/x-rst"),
    (".rtf", "text/rtf"),
    (".rtx", "text/richtext"),
    (".sgm", "text/x-sgml"),
    (".sgml", "text/x-sgml"),
    (".sh", "application/x-sh"),
    (".shar", "application/x-shar"),
    (".snd", "audio/basic"),
    (".so", "application/octet-stream"),
    (".src", "application/x-wais-source"),
    (".srt", "text/plain"),
    (".sv4cpio", "application/x-sv4cpio"),
    (".sv4crc", "application/x-sv4crc"),
    (".svg", "image/svg+xml"),
    (".swf", "application/x-shockwave-flash"),
    (".t", "application/x-troff"),
    (".tar", "application/x-tar"),
    (".tcl", "application/x-tcl"),
    (".tex", "application/x-tex"),
    (".texi", "application/x-texinfo"),
    (".texinfo", "application/x-texinfo"),
    (".tif", "image/tiff"),
    (".tiff", "image/tiff"),
    (".tr", "application/x-troff"),
    (".trig", "application/trig"),
    (".tsv", "text/tab-separated-values"),
    (".txt", "text/plain"),
    (".ustar", "application/x-ustar"),
    (".vcf", "text/x-vcard"),
    (".vtt", "text/vtt"),
    (".wasm", "application/wasm"),
    (".wav", "audio/x-wav"),
    (".webm", "video/webm"),
    (".webmanifest", "application/manifest+json"),
    (".webp", "image/webp"),
    (".wiz", "application/msword"),
    (".woff2", "font/woff2"),
    (".wsdl", "application/xml"),
    (".xbm", "image/x-xbitmap"),
    (".xlb", "application/vnd.ms-excel"),
    (".xls", "application/vnd.ms-excel"),
    (".xml", "text/xml"),
    (".xpdl", "application/xml"),
    (".xpm", "image/x-xpixmap"),
    (".xsl", "application/xml"),
    (".xwd", "image/x-xwindowdump"),
    (".zip", "application/zip"),
];

/// Đuôi nén (`encodings_map` của Python, phân biệt hoa thường).
const DUOI_NEN: [&str; 5] = [".gz", ".Z", ".bz2", ".xz", ".br"];
/// Đuôi viết tắt (`suffix_map` của Python).
const DUOI_TAT: [(&str, &str); 6] = [
    (".svgz", ".svg.gz"),
    (".tgz", ".tar.gz"),
    (".taz", ".tar.gz"),
    (".tz", ".tar.gz"),
    (".tbz2", ".tar.bz2"),
    (".txz", ".tar.xz"),
];

/// `posixpath.splitext` cho một tên tệp (không có `/`).
fn tach_duoi(ten: &str) -> (&str, &str) {
    let Some(cham) = ten.rfind('.') else {
        return (ten, "");
    };
    if ten[..cham].bytes().all(|c| c == b'.') {
        return (ten, "");
    }
    (&ten[..cham], &ten[cham..])
}

/// `mimetypes.guess_type(ten)[0]` của Python 3.13 (bảng mặc định).
pub(crate) fn kieu_tep(ten: &str) -> Option<&'static str> {
    let (g, d) = tach_duoi(ten);
    let (mut goc, mut duoi) = (g.to_owned(), d.to_owned());
    while let Some((_, thay)) = DUOI_TAT.iter().find(|(x, _)| *x == duoi.to_lowercase()) {
        let ghep = format!("{goc}{thay}");
        let (g, d) = tach_duoi(&ghep);
        (goc, duoi) = (g.to_owned(), d.to_owned());
    }
    if DUOI_NEN.contains(&duoi.as_str()) {
        tach_duoi(&goc).1.clone_into(&mut duoi);
    }
    tim_kieu(&duoi)
}

fn tim_kieu(duoi: &str) -> Option<&'static str> {
    let duoi = duoi.to_lowercase();
    KIEU.binary_search_by(|(d, _)| (*d).cmp(duoi.as_str()))
        .ok()
        .map(|i| KIEU[i].1)
}

/// Kiểu nội dung gửi kèm tệp (`Content-Type`), thêm `charset=utf-8` cho văn bản như bản Python.
pub(crate) fn content_type(ten: &str) -> String {
    let kieu = kieu_tep(ten).unwrap_or("application/octet-stream");
    if kieu.starts_with("text/") || kieu == "application/javascript" {
        format!("{kieu}; charset=utf-8")
    } else {
        kieu.to_owned()
    }
}

/// Tìm tệp cho đường dẫn yêu cầu (đã bỏ tiền tố): như `(STATIC / path.lstrip("/")).resolve()`
/// của Python rồi kiểm nằm dưới thư mục tĩnh và là tệp. Đường dẫn không được giải mã `%`.
///
/// `resolve()` không đòi từng phần phải có thật: `a/khong-co/../b` thành `a/b`, `index.html/` thành
/// `index.html`; liên kết mềm được theo như `os.path.realpath`.
pub(crate) fn tim_tep(goc: &Path, duong_dan: &str) -> Option<PathBuf> {
    let goc = goc.canonicalize().ok()?;
    let mut dich = goc.clone();
    for phan in duong_dan.split('/') {
        match phan {
            "" | "." => {}
            ".." => {
                dich.pop();
            }
            _ => {
                dich.push(phan);
                let la_lien_ket =
                    std::fs::symlink_metadata(&dich).is_ok_and(|m| m.file_type().is_symlink());
                if la_lien_ket && let Ok(that) = dich.canonicalize() {
                    dich = that;
                }
            }
        }
    }
    (dich != goc && dich.starts_with(&goc) && dich.is_file()).then_some(dich)
}

/// Nội dung và `ETag` của tệp tĩnh, giữ trong RAM và đọc lại khi thời điểm sửa hoặc cỡ tệp đổi.
#[derive(Debug, Default)]
pub(crate) struct TepTinh {
    muc: Mutex<HashMap<PathBuf, (u128, u64, Bytes, String)>>,
}

impl TepTinh {
    /// # Errors
    ///
    /// Lỗi đọc tệp.
    pub(crate) fn lay(&self, tep: &Path) -> std::io::Result<(Bytes, String)> {
        let st = std::fs::metadata(tep)?;
        let sua = st
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        {
            let muc = self.muc.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((s, c, than, etag)) = muc.get(tep)
                && *s == sua
                && *c == st.len()
            {
                return Ok((than.clone(), etag.clone()));
            }
        }
        let than = Bytes::from(std::fs::read(tep)?);
        let mut etag = hex(&Sha256::digest(&than));
        etag.truncate(32);
        let etag = format!("\"{etag}\"");
        self.muc
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                tep.to_path_buf(),
                (sua, st.len(), than.clone(), etag.clone()),
            );
        Ok((than, etag))
    }
}

/// `ETag` theo mã băm nội dung (32 ký tự hex đầu của SHA-256, trong dấu nháy kép).
pub(crate) fn etag_cua(than: &[u8]) -> String {
    let mut etag = hex(&Sha256::digest(than));
    etag.truncate(32);
    format!("\"{etag}\"")
}

/// `If-None-Match` khớp `ETag` (so sánh yếu: bỏ tiền tố `W/`; `*` khớp mọi bản).
pub(crate) fn etag_khop(header: Option<&str>, etag: &str) -> bool {
    let Some(h) = header.filter(|h| !h.is_empty()) else {
        return false;
    };
    let the: Vec<&str> = h.split(',').map(crate::cau_hinh::strip_py).collect();
    the.contains(&"*")
        || the
            .iter()
            .any(|t| t.strip_prefix("W/").unwrap_or(t) == etag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kieu_nhu_python() {
        assert_eq!(content_type("app.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("style.CSS"), "text/css; charset=utf-8");
        assert_eq!(content_type("a.woff2"), "font/woff2");
        assert_eq!(content_type("a.svg"), "image/svg+xml");
        assert_eq!(content_type("nguon.json"), "application/json");
        assert_eq!(content_type("a.css.gz"), "text/css; charset=utf-8");
        assert_eq!(content_type("a.svgz"), "image/svg+xml");
        assert_eq!(content_type("a.map"), "application/octet-stream");
        assert_eq!(content_type(".bashrc"), "application/octet-stream");
        assert_eq!(content_type("..js"), "application/octet-stream");
        assert_eq!(content_type("x.gz"), "application/octet-stream");
    }

    #[test]
    fn so_etag() {
        assert!(etag_khop(Some("\"a\", W/\"b\""), "\"b\""));
        assert!(etag_khop(Some(" * "), "\"x\""));
        assert!(!etag_khop(Some(""), "\"x\""));
        assert!(!etag_khop(None, "\"x\""));
        assert!(!etag_khop(Some("\"a\""), "\"b\""));
    }

    #[test]
    fn bang_da_sap() {
        assert!(KIEU.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
