//! Bảng đối chiếu chéo giữa các sách: kiểm `doi_chieu.yaml` và dựng `docs/DOI_CHIEU_SACH.md`.
//!
//! Cách chọn (chủ dự án dặn ngày 26/11/2026): lấy cách nhiều sách trùng nhất; khi lệch nhiều thì suy
//! luận và ghi lý do. Mỗi sách một phiếu cho một cách.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde_yaml_ng::Value;

use crate::duong;
use crate::gia::{Gia, Loi, chu_cua, doc};
use crate::so_nguon::{cong_khai, theo_ma};

const MON: [(&str, &str); 10] = [
    ("bat_tu", "Bát Tự"),
    ("tu_vi", "Tử Vi"),
    ("luc_hao", "Lục Hào"),
    ("mai_hoa", "Mai Hoa"),
    ("trach_nhat", "Chọn ngày"),
    ("ky_mon", "Kỳ Môn"),
    ("luc_nham", "Lục Nhâm"),
    ("thai_at", "Thái Ất"),
    ("that_chinh", "Thất Chính Tứ Dư"),
    ("phong_thuy", "Hướng nhà"),
];
/// Trang của phiếu đọc trên ảnh bản khắc: `archive.org/<mã mục>`.
pub(crate) const ANH: &str = "archive.org/";
const DOI: [(&str, &str); 5] = [
    ("none", "Giữ nguyên"),
    ("note", "Giữ phép tính, thêm ghi chú trong kết quả"),
    ("added", "Thêm mới vào phép tính"),
    ("changed", "Đổi phép tính"),
    ("open", "Chưa làm, chờ thêm nguồn"),
];

fn tra<'a>(bang: &[(&str, &'a str)], khoa: &str) -> &'a str {
    bang.iter()
        .find(|(k, _)| *k == khoa)
        .map_or("", |(_, v)| *v)
}

/// Gộp mọi khoảng trắng, xuống dòng thành một dấu cách.
fn mot_dong(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn cac_phieu(muc: &Value) -> impl Iterator<Item = (&Value, &Value)> {
    muc.o("readings")
        .ds()
        .iter()
        .flat_map(|r| r.o("votes").ds().iter().map(move |v| (r, v)))
}

/// Số sách (không trùng) đứng về mỗi cách, theo thứ tự các cách.
fn dem_phieu(muc: &Value) -> Vec<(&str, usize)> {
    muc.o("readings")
        .ds()
        .iter()
        .map(|r| {
            let sach: HashSet<&str> = r
                .o("votes")
                .ds()
                .iter()
                .map(|v| v.o("source_id").chu())
                .collect();
            (r.o("key").chu(), sach.len())
        })
        .collect()
}

fn kiem_muc(muc: &Value, biet: &HashMap<&str, &Value>, loi: &mut Vec<String>) {
    let id = muc.o("id").chu();
    for k in [
        "mon", "ten", "hoi", "readings", "chon", "khk", "change", "ly_do",
    ] {
        if !muc.o(k).co() {
            loi.push(format!("{id}: thiếu {k}"));
        }
    }
    if tra(&MON, muc.o("mon").chu()).is_empty() {
        loi.push(format!("{id}: mon lạ"));
    }
    let doi = muc.o("change").chu();
    if tra(&DOI, doi).is_empty() {
        loi.push(format!("{id}: change lạ {doi}"));
    }
    let khoa: Vec<&str> = muc
        .o("readings")
        .ds()
        .iter()
        .map(|r| r.o("key").chu())
        .collect();
    if khoa.iter().collect::<HashSet<_>>().len() != khoa.len() {
        loi.push(format!("{id}: key của readings trùng"));
    }
    let (chon, khk) = (muc.o("chon").chu(), muc.o("khk").chu());
    if !khoa.contains(&chon) {
        loi.push(format!("{id}: chon không phải một key"));
    }
    if khk != "none" && !khoa.contains(&khk) {
        loi.push(format!("{id}: khk không phải một key"));
    }
    if doi != "open" && khk != chon {
        loi.push(format!(
            "{id}: KHK chưa theo cách đã chọn mà change không phải open"
        ));
    }
    let phieu = dem_phieu(muc);
    let nhieu = phieu.iter().map(|(_, n)| *n).max().unwrap_or_default();
    let ro = phieu
        .iter()
        .filter(|(_, n)| *n == nhieu)
        .map(|(k, _)| *k)
        .eq([chon]);
    if !ro && muc.o("suy_luan").as_bool() != Some(true) {
        loi.push(format!(
            "{id}: cách chọn không phải đa số rõ ràng, phải ghi suy_luan: true và nêu lý do"
        ));
    }
    for r in muc.o("readings").ds() {
        let cach = format!("{id}/{}", r.o("key").chu());
        if !r.du(&["value", "votes"]) {
            loi.push(format!("{cach}: thiếu value hoặc votes"));
        }
        for v in r.o("votes").ds() {
            let ma = v.o("source_id").chu();
            match biet.get(ma) {
                None => loi.push(format!("{cach}: source_id {ma} không có trong works.yaml")),
                Some(w) if !cong_khai(w) => loi.push(format!(
                    "{cach}: {ma} chưa có bản công khai, không được tính phiếu"
                )),
                Some(_) => {}
            }
            if !v.du(&["page", "quote"]) {
                loi.push(format!("{cach}: phiếu thiếu page hoặc quote"));
            } else if v.o("page").chu().starts_with(ANH) && !v.o("note").co() {
                loi.push(format!(
                    "{cach}: phiếu đọc trên ảnh ({}) phải có note nói tờ nào, chép thế nào",
                    v.o("page").chu()
                ));
            }
        }
    }
}

/// Lỗi của `doi_chieu.yaml`.
pub(crate) fn kiem(d: &Value, works: &Value, thu_muc: &Value) -> Vec<String> {
    let biet = theo_ma(works);
    let mut loi = Vec::new();
    let mut da_co = HashSet::new();
    let mut co_phieu = HashSet::new();
    for muc in d.o("items").ds() {
        if !da_co.insert(muc.o("id").chu()) {
            loi.push(format!("{}: id trùng", muc.o("id").chu()));
        }
        kiem_muc(muc, &biet, &mut loi);
        co_phieu.extend(cac_phieu(muc).map(|(_, v)| v.o("source_id").chu()));
    }
    let mut ghi_ly_do = HashSet::new();
    for r in ["not_used", "single_source"]
        .iter()
        .flat_map(|k| d.o(k).ds())
    {
        let ma = r.o("source_id").chu();
        ghi_ly_do.insert(ma);
        if !r.o("ly_do").co() || !biet.get(ma).is_some_and(|w| cong_khai(w)) {
            loi.push(format!(
                "not_used, single_source: {ma} thiếu ly_do, không có trong works.yaml hoặc chưa có bản công khai"
            ));
        }
    }
    for r in d.o("not_used").ds() {
        let ma = r.o("source_id").chu();
        if co_phieu.contains(ma) {
            loi.push(format!("not_used: {ma} đã có phiếu"));
        }
    }
    // Sách nào có bản công khai cũng phải có phiếu hoặc có lý do chưa dùng.
    for w in works.o("works").ds() {
        let ma = w.o("id").chu();
        if cong_khai(w) && !co_phieu.contains(ma) && !ghi_ly_do.contains(ma) {
            loi.push(format!(
                "{ma}: có bản công khai mà không có phiếu, cũng không ghi ở not_used hay single_source"
            ));
        }
    }
    let trong_thu_muc: HashSet<&str> = thu_muc
        .o("works")
        .ds()
        .iter()
        .map(|w| w.o("han").chu())
        .collect();
    for r in d.o("thu_muc_da_doc").ds() {
        if !trong_thu_muc.contains(r.o("han").chu()) || !r.o("ly_do").co() {
            loi.push(format!(
                "thu_muc_da_doc: {} không có trong thu_muc.yaml hoặc thiếu ly_do",
                r.o("han").chu()
            ));
        }
    }
    for (id, trang) in d.o("wikisource_khac").cap() {
        if !da_co.contains(id.as_str()) || !trang.co() {
            loi.push(format!(
                "wikisource_khac: {id} không phải id của một điểm đối chiếu, hoặc rỗng"
            ));
        }
    }
    loi
}

/// `Tên Việt (chữ Hán)` của một sách.
fn ten_sach(biet: &HashMap<&str, &Value>, ma: &str) -> String {
    biet.get(ma).map_or_else(String::new, |w| {
        format!("{} ({})", w.o("vi").chu(), w.o("han").chu())
    })
}

fn ve_muc(ra: &mut Vec<String>, d: &Value, muc: &Value, biet: &HashMap<&str, &Value>) {
    let id = muc.o("id").chu();
    ra.extend([
        String::new(),
        format!("<a id=\"{id}\"></a>"),
        format!("### {}", muc.o("ten").chu()),
        String::new(),
        format!("Câu hỏi: {}", muc.o("hoi").chu()),
        String::new(),
    ]);
    if muc.o("khk_ref").co() {
        ra.extend([
            format!("Chỗ tính trong KHK: `{}`", muc.o("khk_ref").chu()),
            String::new(),
        ]);
    }
    let phieu = dem_phieu(muc);
    for (r, (khoa, so)) in muc.o("readings").ds().iter().zip(&phieu) {
        let dau = if *khoa == muc.o("chon").chu() {
            " (KHK chọn)"
        } else {
            ""
        };
        ra.extend([
            format!(
                "**Cách {khoa}{dau}: {}.** {so} sách.",
                chu_cua(r.o("value"))
            ),
            String::new(),
        ]);
        for v in r.o("votes").ds() {
            let ghi = v.o("note").chu();
            ra.push(format!(
                "- {}, trang `{}`: 「{}」{}{ghi}",
                ten_sach(biet, v.o("source_id").chu()),
                v.o("page").chu(),
                v.o("quote").chu(),
                if ghi.is_empty() { "" } else { " " },
            ));
        }
        ra.push(String::new());
    }
    let cach = if muc.o("suy_luan").co() {
        "quyết bằng suy luận, "
    } else {
        ""
    };
    ra.push(format!(
        "**Kết luận ({cach}{}).** {}",
        tra(&DOI, muc.o("change").chu()).to_lowercase(),
        mot_dong(muc.o("ly_do").chu())
    ));
    let khac = d.o("wikisource_khac").o(id).cac_chu();
    if !khac.is_empty() {
        ra.extend([
            String::new(),
            format!(
                "Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): {}.",
                khac.join("; ")
            ),
        ]);
    }
}

/// Phần cuối: sách đã dùng, sách chưa dùng được và lý do.
fn ve_sach(ra: &mut Vec<String>, d: &Value, works: &Value, biet: &HashMap<&str, &Value>) {
    let muc = d.o("items").ds();
    let sach: BTreeSet<&str> = muc
        .iter()
        .flat_map(|m| cac_phieu(m).map(|(_, v)| v.o("source_id").chu()))
        .collect();
    let de = |ra: &mut Vec<String>, chu: &str| {
        ra.extend([String::new(), format!("## {chu}"), String::new()]);
    };
    de(ra, "Sách đã dùng để đối chiếu");
    for b in sach {
        let so = muc
            .iter()
            .filter(|m| cac_phieu(m).any(|(_, v)| v.o("source_id").chu() == b))
            .count();
        ra.push(format!("- {}: {so} điểm", ten_sach(biet, b)));
    }
    if d.o("single_source").co() {
        de(ra, "Môn chưa đối chiếu chéo được");
        ra.extend([
            "Các môn dưới đây mới có một sách có bản công khai, nên chưa có gì để so.".to_owned(),
            String::new(),
        ]);
        for r in d.o("single_source").ds() {
            ra.push(format!(
                "- {}: chỉ có {}. {}",
                tra(&MON, r.o("mon").chu()),
                ten_sach(biet, r.o("source_id").chu()),
                r.o("ly_do").chu()
            ));
        }
    }
    if d.o("not_used").co() {
        de(
            ra,
            "Sách có bản công khai nhưng chưa góp được vào phép tính",
        );
        for r in d.o("not_used").ds() {
            ra.push(format!(
                "- {}: {}",
                ten_sach(biet, r.o("source_id").chu()),
                mot_dong(r.o("ly_do").chu())
            ));
        }
    }
    if d.o("thu_muc_da_doc").co() {
        de(ra, "Sách nền đã đọc mà chưa có điểm chung với phép tính");
        for r in d.o("thu_muc_da_doc").ds() {
            ra.push(format!("- {}: {}", r.o("han").chu(), r.o("ly_do").chu()));
        }
        if d.o("thu_muc_con_lai").co() {
            ra.extend([String::new(), mot_dong(d.o("thu_muc_con_lai").chu())]);
        }
    }
    let con: Vec<&Value> = works
        .o("works")
        .ds()
        .iter()
        .filter(|w| !cong_khai(w))
        .collect();
    if !con.is_empty() {
        de(ra, "Sách chưa có bản công khai");
        ra.extend([
            "Chưa đọc được nên không tính phiếu, chỉ giữ tên trong sổ nguồn.".to_owned(),
            String::new(),
        ]);
        for w in con {
            ra.push(format!("- {} ({})", w.o("vi").chu(), w.o("han").chu()));
        }
    }
}

/// Nội dung `docs/DOI_CHIEU_SACH.md`.
pub(crate) fn ve() -> Result<String, Loi> {
    let d = doc(duong::DOI_CHIEU)?;
    let works = doc(duong::WORKS)?;
    let biet = theo_ma(&works);
    let muc = d.o("items").ds();
    let dem = |f: &dyn Fn(&Value) -> bool| muc.iter().filter(|m| f(m)).count();
    let so_sach = muc
        .iter()
        .flat_map(|m| cac_phieu(m).map(|(_, v)| v.o("source_id").chu()))
        .collect::<HashSet<_>>()
        .len();
    let mut ra = vec![
        "# Đối chiếu chéo giữa các sách".to_owned(),
        String::new(),
        LOI_DAU.replace("{nguon}", duong::DOI_CHIEU),
        String::new(),
        format!(
            "Ngày đọc các bản chép: {}. {CACH_CHEP}",
            chu_cua(d.o("access_date"))
        ),
        String::new(),
        format!("**Cách chọn.** {}", mot_dong(d.o("rule").chu())),
        String::new(),
        format!(
            "Đã đối chiếu {} điểm trên {so_sach} bộ sách. {} điểm có sách chép khác nhau; {} điểm số sách không phân định được, phải quyết bằng suy luận; {} điểm làm thay đổi phép tính của KHK.",
            muc.len(),
            dem(&|m| m.o("readings").ds().len() > 1),
            dem(&|m| m.o("suy_luan").co()),
            dem(&|m| ["added", "changed"].contains(&m.o("change").chu())),
        ),
        String::new(),
        "## Tóm tắt".to_owned(),
        String::new(),
        "| Môn | Điểm đối chiếu | Số sách theo từng cách | KHK dùng | Kết quả |".to_owned(),
        "|---|---|---|---|---|".to_owned(),
    ];
    let theo_mon = |k: &'static str| muc.iter().filter(move |m| m.o("mon").chu() == k);
    for (k, ten) in MON {
        for m in theo_mon(k) {
            let phieu: Vec<String> = dem_phieu(m)
                .iter()
                .map(|(k, n)| format!("{k}: {n}"))
                .collect();
            let khk = m.o("khk").chu();
            ra.push(format!(
                "| {ten} | [{}](#{}) | {} | {} | {} |",
                m.o("ten").chu(),
                m.o("id").chu(),
                phieu.join(", "),
                if khk == "none" { "chưa có" } else { khk },
                tra(&DOI, m.o("change").chu())
            ));
        }
    }
    for (k, ten) in MON {
        if theo_mon(k).next().is_some() {
            ra.extend([String::new(), format!("## {ten}")]);
        }
        for m in theo_mon(k) {
            ve_muc(&mut ra, &d, m, &biet);
        }
    }
    ve_sach(&mut ra, &d, &works, &biet);
    ra.push(String::new());
    Ok(ra.join("\n"))
}

const LOI_DAU: &str = "File này sinh tự động từ `{nguon}` bằng `cargo run -q -p khk-cong-cu -- sinh` (trong `rust/`). Đừng sửa tay.";
const CACH_CHEP: &str = "Mọi câu trích chép đúng từng chữ từ bản chép trên zh.wikisource, kể cả chữ giản thể và chữ bản chép viết nhầm; kiểm lại bằng `--online`. Câu trích từ một hàng bảng của Wikisource bỏ ký hiệu bảng `|`. Phiếu có trang bắt đầu bằng `archive.org/` là chép tay từ ảnh bản khắc (không có bản chữ để máy kiểm); ghi chú của phiếu nói tờ nào.";

#[cfg(test)]
mod tests {
    use serde_yaml_ng::Value;

    use super::kiem;
    use crate::duong;
    use crate::gia::{Gia, doc};

    fn ba_so() -> [Value; 3] {
        [duong::DOI_CHIEU, duong::WORKS, duong::THU_MUC].map(|t| doc(t).unwrap())
    }

    fn loi_khi(doi: impl FnOnce(&mut Value)) -> String {
        let [mut d, works, thu_muc] = ba_so();
        doi(&mut d);
        kiem(&d, &works, &thu_muc).join("\n")
    }

    #[test]
    fn bang_hop_le() {
        assert_eq!(loi_khi(|_| ()), "");
    }

    #[test]
    fn khong_da_so_thi_phai_ghi_suy_luan() {
        let loi = loi_khi(|d| {
            let ds = d["items"].as_sequence_mut().unwrap();
            let m = ds
                .iter_mut()
                .find(|m| m.o("id").chu() == "bt_truong_sinh_tho")
                .unwrap();
            m.as_mapping_mut().unwrap().remove("suy_luan").unwrap();
        });
        assert!(
            loi.contains("bt_truong_sinh_tho: cách chọn không phải đa số"),
            "{loi}"
        );
    }

    #[test]
    fn sach_chua_dinh_vi_khong_co_phieu() {
        let loi = loi_khi(|d| {
            let v =
                serde_yaml_ng::from_str("{source_id: ziping_zhenquan, page: x, quote: y}").unwrap();
            d["items"][0]["readings"][0]["votes"]
                .as_sequence_mut()
                .unwrap()
                .push(v);
        });
        assert!(
            loi.contains("ziping_zhenquan chưa có bản công khai"),
            "{loi}"
        );
    }
}
