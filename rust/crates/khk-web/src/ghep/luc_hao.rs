//! Phần xét sâu của Lục Hào (`POST /phan/luc-hao`) và 14 quẻ trong sách (`POST /phan/que-mau`).
//!
//! Phép xét ở [`khk_dich::luc_hao_sau`]; nghĩa và câu sách lấy từ `du-lieu/tri-thuc/luc_hao/`. Kết quả chỉ
//! dùng cho trang, `POST /api/luc-hao` giữ nguyên. Không kết luận việc thành hay hỏng.

use khk_dich::luc_hao_sau::{
    Cho, DauHieu, LyDo, Ngam, Xet, quai_than_an, que_ten_gon, ung_ky, xet,
};
use khk_dich::{Que, branch_han, branch_index, branch_vi, clash, hexagram};
use khk_tri_thuc::luc_hao as du_lieu;
use serde_json::{Value, json};

/// Dấu hiệu ghi thêm vào từng hào; các dấu hiệu khác bảng hào đã có sẵn.
fn nhan_hao(d: DauHieu) -> Option<&'static str> {
    match d {
        DauHieu::TienThan => Some("tiến thần"),
        DauHieu::ThoaiThan => Some("thoái thần"),
        DauHieu::AmDong => Some("ám động"),
        DauHieu::NhatPha => Some("nhật phá"),
        DauHieu::NhatHop => Some("ngày hợp"),
        _ => None,
    }
}

fn que_tu_json(v: &Value) -> Option<Que> {
    let b: Vec<u8> = v
        .get("bits")?
        .as_array()?
        .iter()
        .filter_map(|x| x.as_u64().map(|x| u8::from(x == 1)))
        .collect();
    b.try_into().ok().map(hexagram)
}

fn chi_so(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|x| usize::try_from(x).ok())
}

/// "hào 3", "hào 3 và 5", "hào 1, 3 và 5".
fn cho_hao(ds: &[usize]) -> String {
    let so: Vec<String> = ds.iter().map(|i| (i + 1).to_string()).collect();
    match so.split_last() {
        None => String::new(),
        Some((c, [])) => format!("hào {c}"),
        Some((c, dau)) => format!("hào {} và {c}", dau.join(", ")),
    }
}

fn cho_ngam(c: Cho) -> &'static str {
    match c {
        Cho::Trong => "quẻ trong",
        Cho::Ngoai => "quẻ ngoài",
        Cho::CaHai => "cả quẻ trong và quẻ ngoài",
    }
}

/// Tên Việt của sách thay cho tên Hán, "trang" thay cho tên dự án, trong lời ghi và chỗ trích.
fn ten_sach(s: &str) -> String {
    s.replace("增刪卜易", "Tăng San Bốc Dịch")
        .replace("卜筮正宗", "Bốc Phệ Chính Tông")
        .replace("易林補遺", "Dịch Lâm Bổ Di")
        .replace("; KHK", "; trang")
        .replace("KHK", "Trang")
}

/// Chỗ trích để hiện: ảnh khắc gỗ trên archive.org là các quyển Bốc Phệ Chính Tông.
fn cho_trich(trang: &str) -> String {
    if let Some((_, to)) = trang.split_once(", ")
        && trang.starts_with("archive.org/")
    {
        return format!("Bốc Phệ Chính Tông, bản khắc gỗ, {to}");
    }
    match trang.split_once('/') {
        Some((sach, muc)) => format!("{}, mục {}", ten_sach(sach), muc.replace('又', " phụ ")),
        None => ten_sach(trang),
    }
}

fn nguon(v: &Value) -> Vec<Value> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|n| {
            json!({"han_van": n["han_van"], "trang": cho_trich(n["trang"].as_str().unwrap_or_default())})
        })
        .collect()
}

/// Một luật kèm chỗ nó xảy ra trong quẻ.
fn luat(l: &Value, cho: &str) -> Value {
    let chu = |k: &str| ten_sach(l[k].as_str().unwrap_or_default());
    json!({
        "ten": l["ten"], "han": l["han"], "cho": cho, "y": chu("y"), "luu_y": chu("luu_y"),
        "nguon": nguon(&l["nguon"]),
    })
}

fn chu_ly_do(l: LyDo, chi: usize, hao: usize) -> &'static str {
    match l {
        LyDo::Tinh => "hào tĩnh",
        LyDo::Dong => "hào động",
        LyDo::HoaTien => "hóa tiến thần",
        LyDo::HoaThoai => "hóa thoái thần",
        LyDo::TuanKhong if chi == hao => "ra khỏi tuần không",
        LyDo::TuanKhong => "xung thì hết không",
        LyDo::NguyetPha => "bù chỗ nguyệt phá",
        LyDo::BiHop => "mở chỗ bị hợp",
    }
}

/// Các ngày có thể ứng của từng hào dụng thần.
fn ung_ky_json(chu: &Que, bien: Option<&Que>, x: &Xet, dung: &[usize]) -> Vec<Value> {
    dung.iter()
        .map(|&i| {
            let l = &chu.lines[i];
            let ngay: Vec<Value> = ung_ky(chu, x, bien, i)
                .into_iter()
                .map(|(chi, ly)| {
                    let quan_he = if chi == l.branch {
                        "cùng chi với hào"
                    } else if chi == clash(l.branch) {
                        "xung với hào"
                    } else {
                        "hợp với hào"
                    };
                    let ly: Vec<&str> = ly.into_iter().map(|k| chu_ly_do(k, chi, l.branch)).collect();
                    json!({"chi": branch_vi(chi), "han": branch_han(chi), "quan_he": quan_he, "ly_do": ly.join(", ")})
                })
                .collect();
            json!({"ten": format!("Hào {}, {}", l.line, l.label_vi()), "ngay": ngay})
        })
        .collect()
}

/// Chỗ luật `l` xảy ra trong quẻ; `None` khi không có.
fn cho_luat(l: &Value, chu: &Que, bien: Option<&Que>, x: &Xet, dung: &[usize]) -> Option<String> {
    let co = |ma: &str| {
        l["may"]
            .as_array()
            .is_some_and(|a| a.iter().any(|m| m.as_str() == Some(ma)))
    };
    let hao: Vec<usize> = (0..6)
        .filter(|&i| x.hao[i].iter().any(|d| co(d.ma())))
        .collect();
    if !hao.is_empty() {
        return Some(cho_hao(&hao));
    }
    if let Some(n) = x.ngam.iter().copied().find(|n: &Ngam| co(n.ma())) {
        return Some(cho_ngam(n.cho()).to_owned());
    }
    let hao_dong: Vec<usize> = bien.map_or_else(Vec::new, |b| {
        (0..6)
            .filter(|&i| b.lines[i].yang != chu.lines[i].yang)
            .collect()
    });
    match l["id"].as_str().unwrap_or_default() {
        "xung_hop" => match bien {
            Some(b) if chu.liu_he && b.liu_chong => Some("quẻ lục hợp hóa lục xung".to_owned()),
            Some(b) if chu.liu_chong && b.liu_he => Some("quẻ lục xung hóa lục hợp".to_owned()),
            _ => None,
        },
        "doc_phat" if hao_dong.len() == 1 => Some(format!("chỉ hào {} động", hao_dong[0] + 1)),
        "doc_phat" if hao_dong.len() == 5 => (0..6)
            .find(|i| !hao_dong.contains(i))
            .map(|i| format!("chỉ hào {} tĩnh", i + 1)),
        "luong_hien" if dung.len() > 1 => Some(cho_hao(dung)),
        _ => None,
    }
}

/// Phần xét sâu của kết quả `POST /api/luc-hao`: `hao` (dấu hiệu thêm của sáu hào), `than_an` (hào ẩn
/// mang quái thân), `luat` (các luật gặp trong quẻ), `ung_ky`. `null` khi kết quả thiếu quẻ hoặc ngày.
pub(crate) fn sau(r: &Value) -> Value {
    let Some(chu) = que_tu_json(&r["main"]) else {
        return Value::Null;
    };
    let bien = que_tu_json(&r["changed"]);
    let bien = bien.as_ref();
    let (Some(thang), Some(ngay)) = (
        r["time"]["month_branch"].as_str().and_then(branch_index),
        chi_so(&r["time"]["day_index60"]),
    ) else {
        return Value::Null;
    };
    let x = xet(&chu, bien, thang, ngay);
    let dung: Vec<usize> = r["useful"]["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(chi_so)
        .filter(|i| (1..=6).contains(i))
        .map(|i| i - 1)
        .collect();
    let bo_luat = du_lieu()["quy_tac"]["luat"].as_array();
    let tim = |id: &str| {
        bo_luat
            .into_iter()
            .flatten()
            .find(|l| l["id"].as_str() == Some(id))
    };
    let mut cac_luat: Vec<Value> = bo_luat
        .into_iter()
        .flatten()
        .filter_map(|l| cho_luat(l, &chu, bien, &x, &dung).map(|cho| luat(l, &cho)))
        .collect();
    let phuc = &r["useful"]["fushen"]["line"];
    if let (Some(l), Some(i)) = (tim("phuc_than"), chi_so(phuc)) {
        cac_luat.push(luat(l, &format!("dưới hào {i}")));
    }
    let hao: Vec<Vec<&str>> = x
        .hao
        .iter()
        .map(|d| d.iter().filter_map(|&d| nhan_hao(d)).collect())
        .collect();
    let ung = if dung.is_empty() {
        Value::Null
    } else {
        json!({
            "hao": ung_ky_json(&chu, bien, &x, &dung),
            "luat": tim("ung_ky").map(|l| luat(l, "")),
        })
    };
    json!({"hao": hao, "than_an": quai_than_an(&chu), "luat": cac_luat, "ung_ky": ung})
}

/// Quẻ trong sách theo mã.
pub(crate) fn mau(id: &str) -> Option<&'static Value> {
    du_lieu()["que_mau"]["que"]
        .as_array()?
        .iter()
        .find(|m| m["id"].as_str() == Some(id))
}

/// Thân yêu cầu `POST /api/luc-hao` của một quẻ trong sách.
pub(crate) fn dau_vao_mau(m: &Value) -> Option<Value> {
    let chu = que_ten_gon(m["que"].as_str()?)?;
    let bien = m["bien"].as_str().and_then(que_ten_gon);
    // 6 lão âm động, 7 thiếu dương, 8 thiếu âm, 9 lão dương động.
    let hao: Vec<u8> = (0..6)
        .map(|i| {
            let dong = bien.as_ref().is_some_and(|b| b.bits[i] != chu.bits[i]);
            match (chu.bits[i], dong) {
                (1, false) => 7,
                (1, true) => 9,
                (_, false) => 8,
                (_, true) => 6,
            }
        })
        .collect();
    Some(json!({
        "question": m["hoi"], "month_branch": m["thang"], "day_ganzhi": m["ngay"], "lines": hao,
    }))
}

/// Chỗ trích của một quẻ trong sách, đã đổi sang tên Việt.
pub(crate) fn mau_de_hien(m: &Value) -> Value {
    json!({"hoi": m["hoi"], "y": m["y"], "ket_qua": m["ket_qua"], "nguon": nguon(&m["nguon"])})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cho_hao_va_cho_trich() {
        assert_eq!(cho_hao(&[2]), "hào 3");
        assert_eq!(cho_hao(&[0, 2, 4]), "hào 1, 3 và 5");
        assert_eq!(
            cho_trich("增刪卜易/26又3"),
            "Tăng San Bốc Dịch, mục 26 phụ 3"
        );
        assert_eq!(
            cho_trich("archive.org/2_20260507_202605, tờ 14"),
            "Bốc Phệ Chính Tông, bản khắc gỗ, tờ 14"
        );
    }

    #[test]
    fn quai_mau_doi_dung_quai() {
        // 恆 sang 大過 chỉ hào 5 động (âm hóa dương).
        let v = dau_vao_mau(mau("thi_hoi_hang").expect("có quẻ")).expect("dựng được");
        assert_eq!(v["lines"], json!([8, 7, 7, 7, 6, 8]));
        assert!(mau("khong_co").is_none());
    }

    #[test]
    fn sau_thieu_du_lieu_thi_null() {
        assert!(sau(&json!({})).is_null());
    }
}
