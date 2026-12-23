//! Công cụ của repo KHK: sinh dữ liệu nhúng, kiểm sổ nguồn, thẻ, phong thủy, văn khấn, và kiểm câu
//! trích với Wikisource.
//!
//! Chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- <lệnh>`. Không gói vào bản phát hành.

mod doi_chieu;
mod duong;
mod gia;
mod kb;
mod sinh;
mod so_nguon;
mod tri_thuc;
mod truc_tuyen;
mod tu_dien;
mod yaml;

use std::io::Write as _;
use std::process::ExitCode;

use gia::{Loi, doc};

const CACH_DUNG: &str = "cách dùng (trong rust/): cargo run -q -p khk-cong-cu -- <lệnh>
  sinh               ghi lại các tệp sinh từ dữ liệu gốc (JSON nhúng, the_sach.rs, bảng đối chiếu, trang KB)
  kiem               kiểm dữ liệu gốc và các tệp sinh, không ghi gì
  truc-tuyen [chữ]   tải lại trang Wikisource, kiểm câu trích còn đúng nguyên văn; [chữ] lọc theo tên trang hoặc tệp";

/// Mọi lỗi của dữ liệu gốc: sổ nguồn, bảng đối chiếu, từ điển, thẻ, phong thủy, văn khấn, Lục Nhâm.
fn kiem_du_lieu() -> Result<Vec<String>, Loi> {
    let works = doc(duong::WORKS)?;
    let thu_muc = doc(duong::THU_MUC)?;
    let mut loi = so_nguon::kiem_works(&works);
    loi.extend(so_nguon::kiem_thu_muc(&thu_muc, &works));
    loi.extend(so_nguon::kiem_bang_chung()?);
    loi.extend(doi_chieu::kiem(&doc(duong::DOI_CHIEU)?, &works, &thu_muc));
    loi.extend(tu_dien::kiem()?);
    loi.extend(tri_thuc::kiem()?);
    Ok(loi)
}

/// Chạy lệnh: các dòng để in, và có đạt hay không.
fn chay(args: &[&str]) -> Result<(Vec<String>, bool), Loi> {
    match args {
        ["sinh"] => {
            let ghi = sinh::ghi()?;
            let cau = if ghi.is_empty() {
                vec!["Tệp sinh đã khớp dữ liệu gốc, không ghi gì.".to_owned()]
            } else {
                ghi.into_iter()
                    .map(|t| format!("đã ghi hoặc gỡ {t}"))
                    .collect()
            };
            Ok((cau, true))
        }
        ["kiem"] => {
            let mut loi = kiem_du_lieu()?;
            for t in sinh::tep_lech()? {
                loi.push(format!("{} lệch dữ liệu gốc, chạy lệnh sinh", t.duong));
            }
            loi.extend(
                sinh::tep_thua()?
                    .into_iter()
                    .map(|t| format!("{t} thừa, chạy lệnh sinh")),
            );
            let dat = loi.is_empty();
            if dat {
                loi.push("Dữ liệu gốc hợp lệ, tệp sinh khớp.".to_owned());
            }
            Ok((loi, dat))
        }
        ["truc-tuyen", loc @ ..] if loc.len() <= 1 => {
            truc_tuyen::kiem(loc.first().copied().unwrap_or_default())
        }
        _ => Err(Loi(CACH_DUNG.to_owned())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match chay(&args) {
        Ok((dong, dat)) => {
            let mut ra = std::io::stdout().lock();
            for d in dong {
                if writeln!(ra, "{d}").is_err() {
                    return ExitCode::FAILURE;
                }
            }
            if dat {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            // Không ghi được ra stderr thì cũng không còn cách báo nào khác.
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::from(2)
        }
    }
}
