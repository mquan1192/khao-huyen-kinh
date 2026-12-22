//! Danh sách tệp sinh từ dữ liệu gốc: ghi lại, hoặc kiểm tệp đã commit còn khớp.

use std::fmt::Write as _;

use serde_yaml_ng::Value;

use crate::duong;
use crate::gia::{Gia, Loi, cac_tep_yaml, chuoi_json, doc, goc, json_thut, vat};
use crate::{doi_chieu, so_nguon, tu_dien};

/// Một tệp sinh: đường dẫn từ gốc repo và nội dung đúng.
#[derive(Debug)]
pub(crate) struct Tep {
    /// Đường dẫn tính từ gốc repo.
    pub(crate) duong: String,
    /// Nội dung.
    pub(crate) noi_dung: String,
}

/// Đọc các tệp YAML của một thư mục, mỗi tệp một khóa.
fn ca_thu_muc(thu_muc: &str) -> Result<Vec<(String, Value)>, Loi> {
    cac_tep_yaml(thu_muc)?
        .into_iter()
        .map(|t| Ok((t.clone(), doc(&format!("{thu_muc}/{t}.yaml"))?)))
        .collect()
}

fn vat_tu(cap: Vec<(String, Value)>) -> Value {
    Value::Mapping(cap.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn tri_thuc() -> Result<Vec<(&'static str, Value)>, Loi> {
    let goc = duong::TRI_THUC;
    let bai: Vec<Value> = ca_thu_muc(&format!("{goc}/van_khan/bai"))?
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    let van_khan = vat([
        ("nguon", doc(&format!("{goc}/van_khan/nguon.yaml"))?),
        (
            "hanh_khien",
            doc(&format!("{goc}/van_khan/hanh_khien.yaml"))?,
        ),
        ("bai", bai.into()),
    ]);
    // Lá số trong sách và bộ mẫu chỉ để kiểm, không nhúng.
    let luc_nham = ["thien_tuong", "nguyet_tuong", "khoa_the", "cach_doc"]
        .into_iter()
        .map(|t| Ok((t.to_owned(), doc(&format!("{goc}/luc_nham/{t}.yaml"))?)))
        .collect::<Result<Vec<_>, Loi>>()?;
    let ma_sach: Vec<Value> = doc(duong::WORKS)?
        .o("works")
        .ds()
        .iter()
        .map(|w| w.o("id").clone())
        .collect();
    let the = vat([
        ("doc", doc(&format!("{goc}/cards.yaml"))?),
        ("works", ma_sach.into()),
    ]);
    Ok(vec![
        (
            "phong_thuy",
            vat_tu(ca_thu_muc(&format!("{goc}/phong_thuy"))?),
        ),
        ("van_khan", van_khan),
        ("luc_nham", vat_tu(luc_nham)),
        ("the_co_thu", the),
    ])
}

/// `the_sach.rs`: thẻ lời sách cho Sổ vận mệnh, đúng thứ tự trong `cards.yaml`.
fn the_sach() -> Result<String, Loi> {
    let d = doc(&format!("{}/cards.yaml", duong::TRI_THUC))?;
    let the = d.o("cards").ds();
    let mut ra = format!(
        "//! Thẻ lời sách của `knowledge/cards.yaml`, sinh bởi `rust/tools/sinh_the_sach.py`. Không sửa tay.\n\n\
         use crate::the::The;\n\n\
         /// Mọi thẻ, đúng thứ tự trong `cards.yaml`.\n\
         #[rustfmt::skip]\n\
         pub(crate) static THE: [The; {}] = [\n",
        the.len()
    );
    for c in the {
        ra.push_str("    The {\n");
        for k in ["id", "mon", "source_id", "page", "locator", "quote", "vi"] {
            let Some(s) = c.o(k).as_str() else {
                return Err(Loi(format!("cards.yaml: {k} không phải chuỗi: {c:?}")));
            };
            if s.chars().any(|x| x.is_ascii_control() && x != '\n') {
                return Err(Loi(format!("cards.yaml: ký tự điều khiển trong {s:?}")));
            }
            let _ = writeln!(ra, "        {k}: {},", chuoi_json(s));
        }
        let khoa: Vec<String> = c.o("keys").cac_chu().into_iter().map(chuoi_json).collect();
        let _ = writeln!(ra, "        keys: &[{}],\n    }},", khoa.join(", "));
    }
    ra.push_str("];\n");
    Ok(ra)
}

/// Mọi tệp sinh, với nội dung tính lại từ dữ liệu gốc.
pub(crate) fn cac_tep() -> Result<Vec<Tep>, Loi> {
    let mut ra = Vec::new();
    for (ten, v) in tri_thuc()? {
        ra.push(Tep {
            duong: format!("{}/{ten}.json", duong::RA_TRI_THUC),
            noi_dung: json_thut(&v)?,
        });
    }
    let giao_dien = |ten: &str| format!("{}/{ten}.json", duong::RA_GIAO_DIEN);
    let con = [
        (duong::RA_THE.to_owned(), the_sach()?),
        (giao_dien("nguon"), so_nguon::nguon_json()?),
        (giao_dien("tu-dien"), tu_dien::tu_dien_json()?),
        (giao_dien("chu-han"), tu_dien::chu_han_json()?),
        (duong::RA_DOI_CHIEU.to_owned(), doi_chieu::ve()?),
    ];
    ra.extend(
        con.into_iter()
            .map(|(duong, noi_dung)| Tep { duong, noi_dung }),
    );
    Ok(ra)
}

/// Các tệp đã commit khác với nội dung tính lại.
pub(crate) fn tep_lech() -> Result<Vec<Tep>, Loi> {
    Ok(cac_tep()?
        .into_iter()
        .filter(|t| {
            std::fs::read_to_string(goc().join(&t.duong)).ok().as_ref() != Some(&t.noi_dung)
        })
        .collect())
}

/// Ghi lại các tệp lệch; trả đường dẫn đã ghi.
pub(crate) fn ghi() -> Result<Vec<String>, Loi> {
    tep_lech()?
        .into_iter()
        .map(|t| {
            std::fs::write(goc().join(&t.duong), &t.noi_dung)
                .map_err(|e| Loi(format!("{}: {e}", t.duong)))?;
            Ok(t.duong)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::tep_lech;

    #[test]
    fn tep_sinh_khop_du_lieu_goc() {
        let lech: Vec<String> = tep_lech().unwrap().into_iter().map(|t| t.duong).collect();
        assert_eq!(
            lech,
            Vec::<String>::new(),
            "chạy trong rust/: cargo run -q -p khk-cong-cu -- sinh"
        );
    }
}
