//! Tra từ điển thuật ngữ ở máy chủ (`web/giao-dien/du-lieu/tu-dien.json`, cùng tệp trình duyệt tải khi
//! chạm): chỉ gạch chấm những chữ có trong từ điển, và in lời thường của ô, của sao trong bảng giải
//! thích từng ô (như `plainOf` của `web/static/huong-dan.js`).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

use crate::html::Html;

const NGUON: &str = include_str!("../../../../../web/giao-dien/du-lieu/tu-dien.json");

/// Một mục từ điển.
#[derive(Debug)]
pub(crate) struct Muc {
    /// Tên mục (giá trị `data-t` mà `core.js` tra).
    pub(crate) ten: String,
    /// Lời thường.
    pub(crate) loi: String,
}

struct TuDien {
    muc: Vec<Muc>,
    /// Tên và tên khác (viết thường) → mục; tên gặp trước giữ (như `GLOSS` của bản cũ).
    khoa: HashMap<String, usize>,
}

fn tu_dien() -> &'static TuDien {
    static TD: OnceLock<TuDien> = OnceLock::new();
    TD.get_or_init(|| {
        let v: Value = serde_json::from_str(NGUON).unwrap_or_default();
        let mut td = TuDien {
            muc: Vec::new(),
            khoa: HashMap::new(),
        };
        for m in v["muc"].as_array().map_or_default(Vec::as_slice) {
            let ten = m[1].as_str().unwrap_or_default().to_owned();
            let i = td.muc.len();
            let khac = m[5].as_array().map_or_default(Vec::as_slice);
            for k in std::iter::once(ten.as_str()).chain(khac.iter().filter_map(Value::as_str)) {
                td.khoa.entry(k.to_lowercase()).or_insert(i);
            }
            td.muc.push(Muc {
                ten,
                loi: m[2].as_str().unwrap_or_default().to_owned(),
            });
        }
        td
    })
}

/// Tìm mục cho một chữ như `glossFind`: khớp cả chữ, không thì khớp phần đầu (trước ` · `, ` – `,
/// `: `, `(`).
pub(crate) fn tim(chu: &str) -> Option<&'static Muc> {
    let td = tu_dien();
    let t = chu
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if t.is_empty() {
        return None;
    }
    if let Some(&i) = td.khoa.get(&t) {
        return td.muc.get(i);
    }
    let dau = [" · ", " – ", ": ", "("]
        .iter()
        .filter_map(|m| t.find(m))
        .min()
        .map_or(t.as_str(), |i| &t[..i])
        .trim();
    td.khoa.get(dau).and_then(|&i| td.muc.get(i))
}

/// Mục của một sao: ưu tiên `"<tên> (sao)"`.
pub(crate) fn tim_sao(ten: &str) -> Option<&'static Muc> {
    tim(&format!("{ten} (sao)")).or_else(|| tim(ten))
}

/// Lời thường của một chữ (rỗng khi không có).
pub(crate) fn loi(chu: &str) -> &'static str {
    tim(chu).map_or("", |m| m.loi.as_str())
}

/// Lời thường của một sao (bỏ phần ngoặc cuối của tên).
pub(crate) fn loi_sao(ten: &str) -> &'static str {
    tim_sao(bo_ngoac(ten)).map_or("", |m| m.loi.as_str())
}

/// Bỏ phần ngoặc ở cuối tên như `/\s*\(.*\)$/` của bản cũ: `"Địa Không (Thiên Không — Toàn Thư)"` →
/// `"Địa Không"`.
pub(crate) fn bo_ngoac(ten: &str) -> &str {
    match ten.find('(') {
        Some(i) if ten.ends_with(')') => ten[..i].trim_end(),
        _ => ten,
    }
}

/// Ghi `chu` thành nút thuật ngữ (gạch chấm) nếu `tra` có trong từ điển, không thì chữ thường.
pub(crate) fn chu(h: &mut Html, tra: &str, chu: &str) {
    match tim(tra) {
        Some(m) => {
            h.the_chu(
                "button",
                &[("type", "button"), ("class", "term"), ("data-t", &m.ten)],
                chu,
            );
        }
        None => {
            h.chu(chu);
        }
    }
}

/// Như [`chu`], tra theo tên sao.
pub(crate) fn sao(h: &mut Html, ten: &str) {
    let ngan = bo_ngoac(ten);
    match tim_sao(ngan) {
        Some(m) => {
            h.the_chu(
                "button",
                &[("type", "button"), ("class", "term"), ("data-t", &m.ten)],
                ngan,
            );
        }
        None => {
            h.chu(ngan);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{bo_ngoac, loi, tim, tim_sao};

    #[test]
    fn tra_nhu_ban_cu() {
        assert_eq!(tim("Mệnh").map(|m| m.ten.as_str()), Some("Mệnh"));
        assert_eq!(tim("  mệnh ").map(|m| m.ten.as_str()), Some("Mệnh"));
        assert_eq!(tim("Mộc Dục").map(|m| m.ten.as_str()), Some("Tràng Sinh"));
        assert_eq!(tim("Mệnh · Thân").map(|m| m.ten.as_str()), Some("Mệnh"));
        assert!(tim("không có chữ này").is_none());
        assert!(tim("").is_none());
        assert_eq!(
            tim_sao("Tử Vi").map(|m| m.ten.as_str()),
            Some("Tử Vi (sao)")
        );
        assert_ne!(loi("Mệnh"), "");
        assert_eq!(bo_ngoac("Địa Không (Thiên Không — Toàn Thư)"), "Địa Không");
        assert_eq!(bo_ngoac("Lộc Tồn"), "Lộc Tồn");
    }
}
