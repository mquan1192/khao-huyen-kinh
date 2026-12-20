//! Tự tìm thuật ngữ trong một đoạn chữ (như `data-gloss-scan` của bản cũ): lần đầu mỗi thuật ngữ xuất
//! hiện trong đoạn thì thành nút gạch chấm mở giải nghĩa. Chỉ tìm tên có từ hai chữ trở lên và không có
//! ngoặc (tên một chữ dễ khớp nhầm); tên trùng ở nhiều nhóm thì lấy mục của nhóm Phong thủy.
//! Danh sách tên lấy từ `web/giao-dien/du-lieu/tu-dien.json`, đọc một lần.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde_json::Value;

use crate::html::Html;
use crate::khung::thuat_ngu;

const TU_DIEN: &str = include_str!("../../../../../web/giao-dien/du-lieu/tu-dien.json");
const NHOM: &str = "Phong thủy";

struct Bang {
    /// Tên mục (viết thường) đã có trong từ điển.
    muc: HashSet<String>,
    /// Chữ đầu (viết thường) → các tên cần tìm (chữ viết thường, tên mục), dài trước.
    theo_dau: HashMap<char, Vec<(Vec<char>, String)>>,
}

fn thuong(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn bang() -> &'static Bang {
    static B: OnceLock<Bang> = OnceLock::new();
    B.get_or_init(|| {
        let v: Value = serde_json::from_str(TU_DIEN).unwrap_or(Value::Null);
        let rows = v["muc"].as_array().map_or(&[][..], Vec::as_slice);
        let mut muc = HashSet::new();
        // tên cần tìm → tên mục: mục đầu tiên, rồi mục của nhóm Phong thủy đè lên.
        let mut ten: HashMap<String, String> = HashMap::new();
        for uu_tien in [false, true] {
            for r in rows {
                let nhom = r[0].as_str().unwrap_or_default();
                let t = r[1].as_str().unwrap_or_default();
                if t.is_empty() {
                    continue;
                }
                muc.insert(t.to_lowercase());
                if uu_tien && nhom != NHOM {
                    continue;
                }
                let aka = r[5].as_array().map_or(&[][..], Vec::as_slice);
                let khoa = std::iter::once(t).chain(aka.iter().filter_map(Value::as_str));
                for k in khoa {
                    if k.contains('(') || !k.contains(' ') {
                        continue;
                    }
                    let k = k.to_lowercase();
                    if uu_tien {
                        ten.insert(k, t.to_owned());
                    } else {
                        ten.entry(k).or_insert_with(|| t.to_owned());
                    }
                }
            }
        }
        let mut theo_dau: HashMap<char, Vec<(Vec<char>, String)>> = HashMap::new();
        for (k, t) in ten {
            let cs: Vec<char> = k.chars().map(thuong).collect();
            if let Some(&dau) = cs.first() {
                theo_dau.entry(dau).or_default().push((cs, t));
            }
        }
        for v in theo_dau.values_mut() {
            v.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
        }
        Bang { muc, theo_dau }
    })
}

/// Từ điển có mục tên `ten`.
pub(super) fn co_muc(ten: &str) -> bool {
    bang().muc.contains(&ten.to_lowercase())
}

/// Ghi `chu` (đã thoát); thuật ngữ gặp lần đầu trong đoạn thành nút giải nghĩa.
pub(super) fn quet(h: &mut Html, chu: &str) {
    let b = bang();
    let ky_tu: Vec<(usize, char)> = chu.char_indices().collect();
    let thuong_: Vec<char> = ky_tu.iter().map(|(_, c)| thuong(*c)).collect();
    let mut da_gap: HashSet<&str> = HashSet::new();
    let mut tu = 0usize; // byte đầu của phần chưa ghi
    let mut i = 0usize;
    while i < ky_tu.len() {
        let dau_tu = i == 0 || !ky_tu[i - 1].1.is_alphanumeric();
        let khop = if dau_tu {
            b.theo_dau.get(&thuong_[i]).and_then(|ung| {
                ung.iter().find(|(k, _)| {
                    let het = i + k.len();
                    het <= ky_tu.len()
                        && thuong_[i..het] == k[..]
                        && (het == ky_tu.len() || !ky_tu[het].1.is_alphanumeric())
                })
            })
        } else {
            None
        };
        match khop {
            Some((k, ten)) if !da_gap.contains(ten.as_str()) => {
                da_gap.insert(ten.as_str());
                let byte_dau = ky_tu[i].0;
                let byte_het = ky_tu.get(i + k.len()).map_or(chu.len(), |x| x.0);
                h.chu(&chu[tu..byte_dau]);
                thuat_ngu(h, ten, &chu[byte_dau..byte_het]);
                tu = byte_het;
                i += k.len();
            }
            Some((k, _)) => i += k.len(),
            None => i += 1,
        }
    }
    h.chu(&chu[tu..]);
}

#[cfg(test)]
mod tests {
    use super::{co_muc, quet};
    use crate::html::Html;

    fn q(s: &str) -> String {
        let mut h = Html::new();
        quet(&mut h, s);
        h.xong()
    }

    #[test]
    fn gach_lan_dau() {
        let s = q("Theo Huyền Không và huyền không, <b>");
        assert_eq!(
            s,
            "Theo <button type=\"button\" class=\"term\" data-t=\"Huyền Không\">Huyền Không</button> và huyền không, &lt;b&gt;"
        );
        // Không khớp giữa chữ.
        assert!(!q("XHuyền Không").contains("term"));
        assert!(co_muc("Phi tinh"));
        assert!(co_muc("Thiên Ất (Bát Trạch)"));
        assert!(!co_muc("Không có mục này"));
    }
}
