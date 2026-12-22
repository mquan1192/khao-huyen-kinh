//! Soát độ phủ: `thieu <en|ja> <cau|ve> <tệp hoặc thư mục .html>...` in các câu còn giữ tiếng Việt (`cau`)
//! hoặc các vế chưa có trong bảng (`ve`), mỗi mục một dòng.
use std::collections::BTreeSet;
use std::path::PathBuf;

use khk_ngon_ngu::{Ngu, dich_html_ghi_thieu};

fn main() -> std::io::Result<()> {
    let mut a = std::env::args().skip(1);
    let ngu = a.next().and_then(|m| Ngu::tu_ma(&m)).unwrap_or(Ngu::En);
    let theo_ve = a.next().is_some_and(|m| m == "ve");
    let mut tep: Vec<PathBuf> = Vec::new();
    for p in a.map(PathBuf::from) {
        if p.is_dir() {
            for e in std::fs::read_dir(p)? {
                tep.push(e?.path());
            }
        } else {
            tep.push(p);
        }
    }
    tep.sort();
    let mut het = BTreeSet::new();
    for t in tep {
        let (_, cau, ve) = dich_html_ghi_thieu(&std::fs::read_to_string(t)?, ngu);
        het.extend(if theo_ve { ve } else { cau });
    }
    for t in het {
        println!("{t}");
    }
    Ok(())
}
