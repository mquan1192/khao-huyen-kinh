//! Nhúng trang tĩnh `web/static` của repo vào tệp chạy `khk-web`, để bản phát hành chạy được khi
//! không có thư mục repo (`KHK_STATIC_DIR` vẫn đè được, xem `src/cau_hinh.rs`).
//!
//! Sinh `$OUT_DIR/tinh_nhung.rs`: bảng `TEP_NHUNG` xếp theo đường dẫn tương đối (thứ tự byte, để
//! tìm nhị phân), mỗi dòng một tệp qua `include_bytes!` kèm `ETag` tính sẵn (32 ký tự hex đầu của
//! SHA-256, trong nháy kép, như `tinh::etag_cua`). Thiếu `web/static`, hoặc gặp liên kết mềm, thì
//! build dừng: bản nhúng phải giống hệt cây thư mục mà `web/server.py` phục vụ.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

fn main() {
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
            "{}: liên kết mềm trong web/static chưa được hỗ trợ khi nhúng",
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
