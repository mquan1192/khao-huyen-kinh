//! Chọn thẻ lời sách hợp với lá số (`_cards` của bản Python).

use serde_json::{Value, json};

use crate::the_sach::THE;
use crate::{chuoi, ten_than_vi};

/// Một thẻ của `du-lieu/tri-thuc/cards.yaml` (chỉ các trường Sổ vận mệnh dùng).
#[derive(Debug, Clone, Copy)]
pub(crate) struct The {
    pub(crate) id: &'static str,
    pub(crate) mon: &'static str,
    pub(crate) source_id: &'static str,
    pub(crate) page: &'static str,
    pub(crate) locator: &'static str,
    pub(crate) quote: &'static str,
    pub(crate) vi: &'static str,
    pub(crate) keys: &'static [&'static str],
}

/// Mười thập thần viết chữ Hán (`TEN_GOD_HAN`).
const THAP_THAN_HAN: [&str; 10] = [
    "比肩", "劫財", "食神", "傷官", "偏財", "正財", "七殺", "正官", "偏印", "正印",
];

/// Chữ Hán của tứ hóa (`SIHUA_HAN`).
fn tu_hoa_han(loai: &str) -> Option<&'static str> {
    match loai {
        "Hóa Lộc" => Some("化祿"),
        "Hóa Quyền" => Some("化權"),
        "Hóa Khoa" => Some("化科"),
        "Hóa Kỵ" => Some("化忌"),
        _ => None,
    }
}

/// Thẻ lời sách theo thứ tự: sao chính ô Mệnh, tứ hóa năm sinh, rồi Bát Tự; mỗi thẻ một lần.
pub(crate) fn chon_the(tu_vi: &Value, bat_tu: Option<&Value>) -> Vec<Value> {
    let mut muon: Vec<(&str, String, String)> = Vec::new();
    let chart = &tu_vi["chart"];
    let menh = chart["palaces"]
        .as_array()
        .and_then(|a| a.iter().find(|p| p["name_vi"] == "Mệnh"));
    if let Some(menh) = menh {
        for s in menh["main_stars"].as_array().into_iter().flatten() {
            muon.push((
                "tu_vi",
                chuoi(&s["han"]).to_owned(),
                format!("Sao chính ở ô Mệnh ({})", chuoi(&s["vi"])),
            ));
        }
    }
    for s in chart["year_sihua"].as_array().into_iter().flatten() {
        let loai = chuoi(&s["type"]);
        muon.push((
            "tu_vi",
            tu_hoa_han(loai).unwrap_or_default().to_owned(),
            format!("{loai} năm sinh vào {}", chuoi(&s["star_vi"])),
        ));
    }
    if let Some(bz) = bat_tu {
        let mtg = chuoi(&bz["month_command"]["month_ten_god"]);
        let ngay = &bz["pillars"]["day"];
        let dm = chuoi(&ngay["stem"]);
        let can_ngay = chuoi(&ngay["vi"]).split_whitespace().next().unwrap_or("");
        muon.push((
            "bat_tu",
            dm.to_owned(),
            format!("Nhật chủ của lá số (can ngày {can_ngay})"),
        ));
        let mb = chuoi(&bz["pillars"]["month"]["branch"]);
        muon.push((
            "bat_tu",
            format!("{dm}日{mb}月"),
            "Can ngày sinh trong tháng này, theo sách Cùng Thông Bảo Giám (sách nói chung cho mọi người \
             cùng can ngày và tháng sinh; QMystic không tự chọn dụng thần)"
                .to_owned(),
        ));
        muon.push((
            "bat_tu",
            "月令".to_owned(),
            "Cách xem nguyệt lệnh".to_owned(),
        ));
        if THAP_THAN_HAN.contains(&mtg) {
            muon.push((
                "bat_tu",
                mtg.to_owned(),
                format!(
                    "Nguyệt lệnh của lá số ({})",
                    ten_than_vi(mtg).unwrap_or(mtg)
                ),
            ));
        }
        muon.push((
            "bat_tu",
            "大運".to_owned(),
            "Cách tính vận 10 năm (đại vận)".to_owned(),
        ));
    }
    let mut da_co: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for (mon, khoa, vi_sao) in &muon {
        for t in &THE {
            if t.mon == *mon && t.keys.contains(&khoa.as_str()) && !da_co.contains(&t.id) {
                da_co.push(t.id);
                out.push(
                    json!({"why": vi_sao, "id": t.id, "source_id": t.source_id, "page": t.page,
                                "locator": t.locator, "quote": t.quote, "vi": t.vi}),
                );
            }
        }
    }
    out
}
