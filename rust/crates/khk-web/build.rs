//! Nhúng trang tĩnh `web/static` của repo vào tệp chạy `khk-web`, để bản phát hành chạy được khi
//! không có thư mục repo (`KHK_STATIC_DIR` vẫn đè được, xem `src/cau_hinh.rs`).
//!
//! Nhúng thêm tài sản của giao diện mới `web/giao-dien` (`$OUT_DIR/giao_dien_nhung.rs`, bảng
//! `TAI_SAN` xếp theo tên băm): mỗi tệp có tên kèm 10 ký tự hex đầu của SHA-256
//! (`css/nen.css` → `nen.3f9c0a1b2d.css`), bản nén sẵn gzip (flate2, mức 9) và brotli (mức 11) khi
//! nhỏ hơn bản gốc. Hai tệp trùng tên băm thì build dừng.
//!
//! Sinh `$OUT_DIR/tinh_nhung.rs`: bảng `TEP_NHUNG` xếp theo đường dẫn tương đối (thứ tự byte, để
//! tìm nhị phân), mỗi dòng một tệp qua `include_bytes!` kèm `ETag` tính sẵn (32 ký tự hex đầu của
//! SHA-256, trong nháy kép, như `tinh::etag_cua`). Thiếu `web/static`, hoặc gặp liên kết mềm, thì
//! build dừng: bản nhúng phải giống hệt cây thư mục mà `web/server.py` phục vụ.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

fn main() {
    nhung_giao_dien();
    println!("cargo::rerun-if-changed=build.rs");
    let manifest = PathBuf::from(bien("CARGO_MANIFEST_DIR"));
    let goc = manifest
        .join("../../../web/static")
        .canonicalize()
        .unwrap_or_else(|e| {
            panic!("không thấy web/static của repo ({e}); bản nhúng cần thư mục này")
        });
    // Thư mục: cargo dò mọi tệp bên trong, tệp thêm, sửa hoặc xóa đều làm build lại.
    println!("cargo::rerun-if-changed={}", goc.display());

    let mut tep = Vec::new();
    duyet(&goc, &goc, &mut tep);
    assert!(!tep.is_empty(), "{}: không có tệp nào", goc.display());
    tep.sort();

    let mut ma = String::from(
        "// Sinh bởi build.rs của khk-web từ web/static; không sửa tay.\n\
         pub(crate) static TEP_NHUNG: &[TepNhung] = &[\n",
    );
    for (ten, duong_dan) in &tep {
        let than =
            std::fs::read(duong_dan).unwrap_or_else(|e| panic!("{}: {e}", duong_dan.display()));
        let mut etag = hex(&Sha256::digest(&than));
        etag.truncate(32);
        let tuyet_doi = duong_dan
            .to_str()
            .unwrap_or_else(|| panic!("{}: đường dẫn không phải UTF-8", duong_dan.display()));
        let _ = writeln!(
            ma,
            "    TepNhung {{ ten: {ten:?}, than: include_bytes!({tuyet_doi:?}), etag: {:?} }},",
            format!("\"{etag}\"")
        );
    }
    ma.push_str("];\n");
    let ra = PathBuf::from(bien("OUT_DIR")).join("tinh_nhung.rs");
    std::fs::write(&ra, ma).unwrap_or_else(|e| panic!("{}: {e}", ra.display()));
}

/// Nén gzip mức 9, không ghi giờ (byte ra giống nhau mỗi lần build).
fn nen_gzip(than: &[u8]) -> Vec<u8> {
    use std::io::Write as _;
    let mut e = flate2::GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), flate2::Compression::best());
    e.write_all(than).expect("gzip");
    e.finish().expect("gzip")
}

/// Nén brotli mức 11, cửa sổ 2^22.
fn nen_brotli(than: &[u8]) -> Vec<u8> {
    let mut ra = Vec::new();
    let mut doc = than;
    let tham_so = brotli::enc::BrotliEncoderParams {
        quality: 11,
        lgwin: 22,
        ..Default::default()
    };
    brotli::BrotliCompress(&mut doc, &mut ra, &tham_so).expect("brotli");
    ra
}

fn nhung_giao_dien() {
    let manifest = PathBuf::from(bien("CARGO_MANIFEST_DIR"));
    let goc = manifest
        .join("../../../web/giao-dien")
        .canonicalize()
        .unwrap_or_else(|e| panic!("không thấy web/giao-dien của repo ({e})"));
    println!("cargo::rerun-if-changed={}", goc.display());
    let mut tep = Vec::new();
    duyet(&goc, &goc, &mut tep);
    tep.retain(|(ten, _)| !ten.rsplit('/').next().unwrap_or(ten).starts_with('.'));
    let ra_dir = PathBuf::from(bien("OUT_DIR")).join("giao-dien");
    std::fs::create_dir_all(&ra_dir).unwrap_or_else(|e| panic!("{}: {e}", ra_dir.display()));
    let mut dong: Vec<(String, String)> = Vec::new();
    for (ten, duong_dan) in &tep {
        let than =
            std::fs::read(duong_dan).unwrap_or_else(|e| panic!("{}: {e}", duong_dan.display()));
        let bam = hex(&Sha256::digest(&than));
        let co_so = ten.rsplit('/').next().unwrap_or(ten);
        let (than_ten, duoi) = co_so
            .rsplit_once('.')
            .unwrap_or_else(|| panic!("{ten}: tài sản cần đuôi tệp"));
        let ten_bam = format!("{than_ten}.{}.{duoi}", &bam[..10]);
        assert!(
            dong.iter().all(|(t, _)| *t != ten_bam),
            "{ten}: trùng tên băm {ten_bam} với tệp khác cùng tên"
        );
        let tuyet_doi = |p: &Path| {
            p.to_str()
                .unwrap_or_else(|| panic!("{}: đường dẫn không phải UTF-8", p.display()))
                .to_owned()
        };
        let bien_the = |duoi_nen: &str, nen: Vec<u8>| -> String {
            if nen.len() >= than.len() {
                return "None".to_owned();
            }
            let p = ra_dir.join(format!("{ten_bam}.{duoi_nen}"));
            std::fs::write(&p, &nen).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            format!("Some(include_bytes!({:?}))", tuyet_doi(&p))
        };
        let gz = bien_the("gz", nen_gzip(&than));
        let br = bien_the("br", nen_brotli(&than));
        let ma = format!(
            "    TaiSanNhung {{ ten: {ten:?}, ten_bam: {ten_bam:?}, than: include_bytes!({:?}), gz: {gz}, br: {br}, etag: {:?} }},",
            tuyet_doi(duong_dan),
            &bam[..32]
        );
        dong.push((ten_bam, ma));
    }
    assert!(!dong.is_empty(), "{}: không có tệp nào", goc.display());
    dong.sort();
    let mut ma = String::from(
        "// Sinh bởi build.rs của khk-web từ web/giao-dien; không sửa tay.\n\
         pub(crate) static TAI_SAN: &[TaiSanNhung] = &[\n",
    );
    for (_, d) in &dong {
        ma.push_str(d);
        ma.push('\n');
    }
    ma.push_str("];\n");
    let ra = PathBuf::from(bien("OUT_DIR")).join("giao_dien_nhung.rs");
    std::fs::write(&ra, ma).unwrap_or_else(|e| panic!("{}: {e}", ra.display()));
}

fn bien(ten: &str) -> String {
    std::env::var(ten).unwrap_or_else(|_| panic!("thiếu biến {ten}"))
}

/// Gom mọi tệp dưới `thu_muc`: (đường dẫn tương đối nối bằng `/`, đường dẫn tuyệt đối).
fn duyet(goc: &Path, thu_muc: &Path, ra: &mut Vec<(String, PathBuf)>) {
    let muc = std::fs::read_dir(thu_muc).unwrap_or_else(|e| panic!("{}: {e}", thu_muc.display()));
    for m in muc {
        let m = m.unwrap_or_else(|e| panic!("{}: {e}", thu_muc.display()));
        let p = m.path();
        let kieu = m
            .file_type()
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(
            !kieu.is_symlink(),
            "{}: liên kết mềm chưa được hỗ trợ khi nhúng",
            p.display()
        );
        if kieu.is_dir() {
            duyet(goc, &p, ra);
        } else if kieu.is_file() {
            let tuong_doi = p
                .strip_prefix(goc)
                .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
                .components()
                .map(|c| {
                    c.as_os_str()
                        .to_str()
                        .unwrap_or_else(|| panic!("{}: tên không phải UTF-8", p.display()))
                        .to_owned()
                })
                .collect::<Vec<_>>()
                .join("/");
            ra.push((tuong_doi, p));
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
}
