//! Các operator Bát Tự của engine KHK (Run22504-28104), chép lại logic từ
//! `artifact/ENGINE/CURRENT_RUN*/BAZI/*.py`. Bản Python nạp các tệp đó sau khi kiểm SHA-256;
//! bản Rust biên dịch sẵn logic nên không đọc tệp lúc chạy.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::can_chi::{CanChi, can_duong, hanh_can};

/// Thập thần (`ten_gods_e2.ten_god`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThapThan {
    /// 比肩.
    TyKien,
    /// 劫財.
    KiepTai,
    /// 食神.
    ThucThan,
    /// 傷官.
    ThuongQuan,
    /// 偏財.
    ThienTai,
    /// 正財.
    ChinhTai,
    /// 七殺.
    ThatSat,
    /// 正官.
    ChinhQuan,
    /// 偏印.
    ThienAn,
    /// 正印.
    ChinhAn,
}

impl ThapThan {
    /// Chữ Hán.
    pub fn han(self) -> &'static str {
        match self {
            ThapThan::TyKien => "比肩",
            ThapThan::KiepTai => "劫財",
            ThapThan::ThucThan => "食神",
            ThapThan::ThuongQuan => "傷官",
            ThapThan::ThienTai => "偏財",
            ThapThan::ChinhTai => "正財",
            ThapThan::ThatSat => "七殺",
            ThapThan::ChinhQuan => "正官",
            ThapThan::ThienAn => "偏印",
            ThapThan::ChinhAn => "正印",
        }
    }

    /// Tên Việt (`TEN_GOD_VI` của CLI).
    pub fn vi(self) -> &'static str {
        match self {
            ThapThan::TyKien => "Tỷ Kiên",
            ThapThan::KiepTai => "Kiếp Tài",
            ThapThan::ThucThan => "Thực Thần",
            ThapThan::ThuongQuan => "Thương Quan",
            ThapThan::ThienTai => "Thiên Tài",
            ThapThan::ChinhTai => "Chính Tài",
            ThapThan::ThatSat => "Thất Sát",
            ThapThan::ChinhQuan => "Chính Quan",
            ThapThan::ThienAn => "Thiên Ấn",
            ThapThan::ChinhAn => "Chính Ấn",
        }
    }

    /// `{"han", "vi"}` như `_tg` của CLI.
    pub fn json(self) -> Value {
        json!({"han": self.han(), "vi": self.vi()})
    }
}

/// Thập thần của can `khac` so với can ngày `nhat_chu`.
pub fn ten_god(nhat_chu: usize, khac: usize) -> ThapThan {
    let (de, oe) = (hanh_can(nhat_chu), hanh_can(khac));
    let cung = can_duong(nhat_chu) == can_duong(khac);
    let chon = |a, b| if cung { a } else { b };
    if de == oe {
        chon(ThapThan::TyKien, ThapThan::KiepTai)
    } else if de.sinh() == oe {
        chon(ThapThan::ThucThan, ThapThan::ThuongQuan)
    } else if de.khac() == oe {
        chon(ThapThan::ThienTai, ThapThan::ChinhTai)
    } else if oe.khac() == de {
        chon(ThapThan::ThatSat, ThapThan::ChinhQuan)
    } else {
        // Còn lại: hành kia sinh nhật chủ.
        chon(ThapThan::ThienAn, ThapThan::ChinhAn)
    }
}

/// Nguyệt lệnh (`month_command_e2.assess`): profile, thập thần tháng, trạng thái, tín hiệu.
#[derive(Debug, Clone)]
pub struct NguyetLenh {
    /// Thập thần của bản khí chi tháng.
    pub month_ten_god: ThapThan,
    /// Trạng thái.
    pub state: &'static str,
    /// Các tín hiệu, theo thứ tự quy tắc.
    pub signals: Vec<&'static str>,
}

/// Xét nguyệt lệnh với thập thần của các can lộ.
pub fn month_command(thang: ThapThan, hien: &[ThapThan]) -> NguyetLenh {
    let co = |t: ThapThan| hien.contains(&t);
    let tai = co(ThapThan::ChinhTai) || co(ThapThan::ThienTai);
    let mut s: Vec<&'static str> = Vec::new();
    match thang {
        ThapThan::ChinhQuan => {
            if co(ThapThan::ThuongQuan) {
                s.push("官逢傷: FAILURE_RISK");
            }
            if tai || co(ThapThan::ChinhAn) || co(ThapThan::ThienAn) {
                s.push("官逢財印: FORMATION_SUPPORT");
            }
        }
        ThapThan::ChinhTai | ThapThan::ThienTai => {
            if co(ThapThan::ChinhQuan) {
                s.push("財生官: FORMATION_SUPPORT");
            }
            if co(ThapThan::ThucThan) {
                s.push("財逢食生: FORMATION_SUPPORT");
            }
            if co(ThapThan::KiepTai) {
                s.push("財逢劫: FAILURE_RISK");
            }
        }
        ThapThan::ThucThan => {
            if co(ThapThan::ThienAn) {
                s.push("食逢梟: FAILURE_RISK");
            }
            if tai {
                s.push("食神生財: FORMATION_SUPPORT");
            }
        }
        ThapThan::ThatSat => {
            if co(ThapThan::ThucThan) {
                s.push("煞逢食制: CONTROL_SUPPORT");
            }
            if tai && !co(ThapThan::ThucThan) {
                s.push("煞逢財無制: FAILURE_RISK");
            }
        }
        _ => s.push("PROFILE_REQUIRES_DETAILED_RULE_BODY"),
    }
    let rui_ro = s.iter().any(|x| x.contains("FAILURE_RISK"));
    let ho_tro = s.iter().any(|x| x.contains("SUPPORT"));
    let state = match (rui_ro, ho_tro) {
        (true, true) => "MIXED_REQUIRES_RESCUE_ANALYSIS",
        (true, false) => "FAILURE_RISK",
        (false, true) => "FORMATION_SUPPORTED",
        (false, false) => "REVIEW",
    };
    NguyetLenh {
        month_ten_god: thang,
        state,
        signals: s,
    }
}

/// Mức vượng nhược người dùng khai (`strength_state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CuongNhuoc {
    /// `STRONG`.
    Strong,
    /// `WEAK`.
    Weak,
    /// `EXTREME_STRONG`.
    ExtremeStrong,
    /// `EXTREME_WEAK`.
    ExtremeWeak,
}

impl CuongNhuoc {
    /// Đọc đúng một trong bốn giá trị.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "STRONG" => Some(Self::Strong),
            "WEAK" => Some(Self::Weak),
            "EXTREME_STRONG" => Some(Self::ExtremeStrong),
            "EXTREME_WEAK" => Some(Self::ExtremeWeak),
            _ => None,
        }
    }
}

/// `strength_profile_e2.assess_strength`; `None` là `UNRESOLVED`.
pub fn assess_strength(state: Option<CuongNhuoc>) -> Value {
    let p = "DITIANSUI_STRENGTH_V1";
    match state {
        Some(CuongNhuoc::Strong) => json!({
            "profile": p, "traditional_tendency": "宜洩宜傷", "auto_prescription": false}),
        Some(CuongNhuoc::Weak) => json!({
            "profile": p, "traditional_tendency": "喜幫喜助", "auto_prescription": false}),
        Some(CuongNhuoc::ExtremeStrong | CuongNhuoc::ExtremeWeak) => json!({
            "profile": p, "traditional_tendency": "極端不可按普通扶抑直接反推",
            "auto_prescription": false, "review_required": true}),
        None => json!({
            "profile": p, "traditional_tendency": "UNRESOLVED",
            "auto_prescription": false, "review_required": true}),
    }
}

/// Profile khởi đại vận.
pub const DAYUN_PROFILE: &str = "YUANHAI_DAYUN_START_K2";

/// Tuổi khởi vận (`dayun_start_k2.start_age`): 3 ngày thành 1 năm, giữ phần lẻ.
pub fn start_age(days_to_relevant_jie: f64) -> f64 {
    days_to_relevant_jie / 3.0
}

/// Chiều đại vận.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chieu {
    /// `FORWARD`: dương nam, âm nữ.
    Thuan,
    /// `REVERSE`.
    Nghich,
}

/// Tám (hay `count`) trụ đại vận tính từ trụ tháng (`dayun_pillars_k2.progress`).
pub fn progress(tru_thang: CanChi, chieu: Chieu, count: usize) -> Vec<CanChi> {
    let idx = tru_thang.vi_tri();
    (1..=count)
        .map(|i| {
            let j = if chieu == Chieu::Thuan {
                (idx + i) % 60
            } else {
                (idx + 60 * count - i) % 60
            };
            CanChi::tu_vi_tri(j)
        })
        .collect()
}

/// Tập token của hỷ kỵ người dùng khai: các chuỗi, cộng cờ "có phần tử không phải chuỗi"
/// (`str()` của phần tử đó không bao giờ trùng token của vận, chỉ làm tập khác rỗng).
#[derive(Debug, Clone, Default)]
pub struct TapToken {
    /// Các phần tử là chuỗi.
    pub chuoi: BTreeSet<String>,
    /// Có phần tử không phải chuỗi.
    pub co_khac: bool,
}

impl TapToken {
    fn rong(&self) -> bool {
        self.chuoi.is_empty() && !self.co_khac
    }
}

/// Hỷ kỵ gốc người dùng khai (`natal_xiji`). Tập `None` nghĩa là bản Python sập khi đọc
/// (ví dụ `favorable_tokens` là số).
#[derive(Debug, Clone)]
pub struct HyKy {
    /// `profile_id` nguyên văn.
    pub profile_id: Value,
    /// `favorable_tokens`.
    pub thuan: Option<TapToken>,
    /// `unfavorable_tokens`.
    pub nghich: Option<TapToken>,
}

const XINGYUN_PROFILE: &str = "ZIPING_ZHENQUAN_XINGYUN_K2";

/// `xingyun_profile_k2.evaluate`; `None` khi bản Python sập.
pub fn xingyun(tokens: &[String], hk: &HyKy) -> Option<Value> {
    let fav = hk.thuan.as_ref()?;
    let bad = hk.nghich.as_ref()?;
    if fav.rong() && bad.rong() {
        return Some(
            json!({"state": "UNRESOLVED_NATAL_XIJI", "profile": XINGYUN_PROFILE,
                           "natal_profile": hk.profile_id}),
        );
    }
    let toks: BTreeSet<&String> = tokens.iter().collect();
    let hit = |t: &TapToken| -> Vec<String> {
        toks.iter()
            .filter(|x| t.chuoi.contains(x.as_str()))
            .map(|x| (*x).clone())
            .collect()
    };
    let (hit_f, hit_b) = (hit(fav), hit(bad));
    let state = match (hit_f.is_empty(), hit_b.is_empty()) {
        (false, false) => "MIXED_XIJI_INTERACTION",
        (false, true) => "SUPPORTS_NATAL_FAVORABLE",
        (true, false) => "ACTIVATES_NATAL_UNFAVORABLE",
        (true, true) => "NO_CLASSIFIED_INTERACTION",
    };
    Some(
        json!({"state": state, "profile": XINGYUN_PROFILE, "natal_profile": hk.profile_id,
                "favorable_hits": hit_f, "unfavorable_hits": hit_b, "probability": null,
                "guaranteed_outcome": false}),
    )
}

/// `dayun_liunian_overlay_k2.overlay`.
pub fn overlay(dayun: &Value, liunian: &Value) -> Value {
    let st = |v: &Value| {
        v.get("state")
            .and_then(Value::as_str)
            .unwrap_or("UNRESOLVED")
            .to_owned()
    };
    let (ds, ys) = (st(dayun), st(liunian));
    let good = "SUPPORTS_NATAL_FAVORABLE";
    let bad = "ACTIVATES_NATAL_UNFAVORABLE";
    let state = if ds == good && ys == good {
        "COMPOUND_SUPPORT_SIGNAL"
    } else if ds == bad && ys == bad {
        "COMPOUND_ADVERSE_SIGNAL"
    } else if (ds == good && ys == bad) || (ds == bad && ys == good) {
        "MIXED_TIMING_SIGNAL"
    } else {
        "PARTIAL_OR_UNRESOLVED_TIMING"
    };
    json!({"state": state, "profile": "BAZI_TIMING_OVERLAY_K2", "dayun": dayun, "liunian": liunian,
           "deterministic_event": false, "probability": null,
           "claim_boundary": "TRADITIONAL_TIMING_INTERACTION_NOT_EMPIRICAL_FORECAST"})
}

/// `profile_router_e2.compose`.
pub fn compose(profiles: &[Value]) -> Value {
    let names: Vec<Value> = profiles
        .iter()
        .map(|x| x.get("profile").cloned().unwrap_or(Value::Null))
        .collect();
    let mut khac: Vec<String> = names.iter().map(Value::to_string).collect();
    khac.sort();
    khac.dedup();
    json!({"state": "MULTI_PROFILE_READING", "profiles": names, "merged_rule": false,
           "conflict_preserved": khac.len() > 1})
}

/// `personal_envelope_e2.build` với `focus='GENERAL'`.
pub fn envelope(profiles: &[Value]) -> Value {
    if profiles.is_empty() {
        return json!({"state": "INSUFFICIENT_PROFILE_OUTPUT", "advice": []});
    }
    let names: Vec<Value> = profiles
        .iter()
        .map(|x| x.get("profile").cloned().unwrap_or(Value::Null))
        .collect();
    let unresolved: Vec<&Value> = profiles
        .iter()
        .filter(|x| {
            let s = x.get("state").and_then(Value::as_str).unwrap_or("");
            s.starts_with("UNRESOLVED") || s.starts_with("BLOCKED")
        })
        .collect();
    json!({"state": "BOUNDED_TRADITIONAL_READING", "focus": "GENERAL", "profiles": names,
           "claim_boundary": "TRADITIONAL_INTERPRETATION_NOT_FACT_OR_FORECAST",
           "guarantees": false, "unresolved": unresolved})
}

#[cfg(test)]
mod tests {
    use super::{CanChi, Chieu, ThapThan, month_command, progress, ten_god};

    #[test]
    fn thap_than_nhu_engine() {
        // 庚 ngày: 庚 比肩, 辛 劫財, 癸 傷官, 丙 七殺, 丁 正官, 甲 偏財, 戊 偏印.
        assert_eq!(ten_god(6, 6), ThapThan::TyKien);
        assert_eq!(ten_god(6, 7), ThapThan::KiepTai);
        assert_eq!(ten_god(6, 9), ThapThan::ThuongQuan);
        assert_eq!(ten_god(6, 2), ThapThan::ThatSat);
        assert_eq!(ten_god(6, 3), ThapThan::ChinhQuan);
        assert_eq!(ten_god(6, 0), ThapThan::ThienTai);
        assert_eq!(ten_god(6, 4), ThapThan::ThienAn);
        assert_eq!(ten_god(6, 5), ThapThan::ChinhAn);
    }

    #[test]
    fn dai_van_thuan_nghich() {
        let thang = CanChi::tu_vi_tri(17); // 辛巳
        let thuan: Vec<String> = progress(thang, Chieu::Thuan, 4)
            .into_iter()
            .map(CanChi::han)
            .collect();
        assert_eq!(thuan, ["壬午", "癸未", "甲申", "乙酉"]);
        let nghich: Vec<String> = progress(thang, Chieu::Nghich, 2)
            .into_iter()
            .map(CanChi::han)
            .collect();
        assert_eq!(nghich, ["庚辰", "己卯"]);
    }

    #[test]
    fn nguyet_lenh_that_sat() {
        let r = month_command(
            ThapThan::ThatSat,
            &[ThapThan::TyKien, ThapThan::KiepTai, ThapThan::ThuongQuan],
        );
        assert_eq!(r.state, "REVIEW");
        assert_eq!(r.signals, Vec::<&str>::new());
    }
}
