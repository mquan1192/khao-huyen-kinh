//! Bát Tự (Tử Bình): tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, nạp âm,
//! thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát.
//!
//! Bản Rust của `bat_tu_cli.py` (schema `KHK_BAT_TU_CLI_V1`) và
//! `bo_sung.py`, cộng chín operator Bát Tự của engine (Run22504-28104).
//!
//! - Lịch (tiết khí, tứ trụ, số ngày tới tiết) lấy từ [`khk_lich`].
//! - Không có "dụng thần phổ quát": cường nhược và hỷ kỵ chỉ có khi người dùng khai.
//! - Đầu ra là `TRADITIONAL_RULE`, không phải lời dự đoán.

mod bang;
pub mod bo_sung;
pub mod can_chi;
pub mod engine;

use std::fmt;

use khk_lich::thoi_gian::{Moc, US_PER_DAY, micro_cua_gio, so_ngay};
use khk_lich::{LateZiRule, LichError, Sex, days_to_relevant_jie, four_pillars, terms_in_year};
use serde_json::{Map, Value, json};

use crate::bo_sung::Tru;
use crate::can_chi::{CAN, CHI, CanChi, Hanh, can_duong, hanh_can, hanh_chi};
use crate::engine::{CuongNhuoc, HyKy, ThapThan, ten_god};

/// Schema của kết quả.
pub const SCHEMA: &str = "KHK_BAT_TU_CLI_V1";
/// Lượt engine có tệp checksum mà bản Python kiểm.
pub const ENGINE_RUN: u32 = 42854;
/// Chín operator engine bản Python nạp (đường dẫn trong `artifact/ENGINE`).
pub const ENGINE_MODULES: [&str; 9] = [
    "CURRENT_RUN22504/BAZI/ten_gods_e2.py",
    "CURRENT_RUN22554/BAZI/month_command_e2.py",
    "CURRENT_RUN22604/BAZI/strength_profile_e2.py",
    "CURRENT_RUN22704/BAZI/profile_router_e2.py",
    "CURRENT_RUN22754/BAZI/personal_envelope_e2.py",
    "CURRENT_RUN27954/BAZI/dayun_start_k2.py",
    "CURRENT_RUN28004/BAZI/dayun_pillars_k2.py",
    "CURRENT_RUN28054/BAZI/xingyun_profile_k2.py",
    "CURRENT_RUN28104/BAZI/dayun_liunian_overlay_k2.py",
];

/// Tàng can theo 淵海子平「又地支藏遁歌」: bản khí đứng đầu.
const HIDDEN_STEMS: [&[usize]; 12] = [
    &[9],
    &[5, 9, 7],
    &[0, 2, 4],
    &[1],
    &[4, 1, 9],
    &[2, 6, 4],
    &[3, 5],
    &[5, 1, 3],
    &[6, 8, 4],
    &[7],
    &[4, 7, 3],
    &[8, 0],
];
const TROPICAL_YEAR_DAYS: f64 = 365.2422;
const NEAR_JIE_US: i64 = 2 * 3600 * 1_000_000;
const US_PER_HOUR: i64 = 3_600_000_000;

/// Lỗi khi lập lá số.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoiBatTu {
    /// Lỗi có mã, kèm câu hỏi lại người dùng (`InputError` của bản Python).
    Ma {
        /// Mã lỗi.
        code: String,
        /// Lời báo.
        message: String,
        /// Câu cần hỏi lại người dùng.
        ask_user: Vec<&'static str>,
    },
    /// Đầu vào làm bản Python sập (lỗi không bắt); CLI báo `INPUT_INVALID`.
    DauVaoHong(String),
}

impl LoiBatTu {
    /// Lỗi có mã.
    pub fn ma(code: &str, message: impl Into<String>, ask_user: Vec<&'static str>) -> Self {
        Self::Ma {
            code: code.to_owned(),
            message: message.into(),
            ask_user,
        }
    }
}

impl fmt::Display for LoiBatTu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ma { code, message, .. } => write!(f, "{code}: {message}"),
            Self::DauVaoHong(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for LoiBatTu {}

impl From<LichError> for LoiBatTu {
    fn from(e: LichError) -> Self {
        if e.code == "OFFSET_INVALID" {
            return Self::DauVaoHong(e.detail);
        }
        Self::ma(e.code, e.to_string(), Vec::new())
    }
}

/// Đầu vào đã chuẩn hóa (bước `normalize` của bản Python).
#[derive(Debug, Clone)]
pub struct DauVao {
    /// Giờ sinh đồng hồ nơi sinh.
    pub gio_sinh: Moc,
    /// Giới tính.
    pub gioi: Sex,
    /// Múi giờ đã khai.
    pub utc_offset: Option<f64>,
    /// Quy tắc giờ Tý muộn, chỉ có khi sinh 23:xx.
    pub late_zi_rule: Option<LateZiRule>,
    /// Năm xem lưu niên.
    pub query_year: Option<i32>,
    /// Cường nhược người dùng khai.
    pub strength_state: Option<CuongNhuoc>,
    /// Hỷ kỵ người dùng khai.
    pub natal_xiji: Option<HyKy>,
}

/// Số micro giây của `timedelta(**{đơn vị: x})` trong `CPython`, `he_so` là số micro giây mỗi đơn vị:
/// phần nguyên nhân chính xác, phần lẻ nhân bằng số thực rồi làm tròn nửa về chẵn.
pub fn micro_timedelta(x: f64, he_so: i64) -> Option<i64> {
    if !x.is_finite() || x.abs() > 1e12 {
        return None;
    }
    let nguyen = x.trunc();
    let le = x - nguyen;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "đã kiểm |x| <= 1e12, phần nguyên đổi chính xác"
    )]
    let mut tong = i128::from(nguyen as i64) * i128::from(he_so);
    if le == 0.0 {
        return i64::try_from(tong).ok();
    }
    #[expect(clippy::cast_precision_loss, reason = "như PyLong_AsDouble(factor)")]
    let dnum = he_so as f64 * le;
    let phan_nguyen = dnum.trunc();
    let du = dnum - phan_nguyen;
    #[expect(clippy::cast_possible_truncation, reason = "|dnum| < he_so")]
    {
        tong += i128::from(phan_nguyen as i64);
    }
    if du != 0.0 {
        let mut tron = du.round();
        #[expect(clippy::float_cmp, reason = "CPython so đúng bằng 0.5")]
        let giua = (tron - du).abs() == 0.5;
        if giua {
            let le_tong = if tong & 1 == 1 { 1.0 } else { 0.0 };
            #[expect(clippy::manual_midpoint, reason = "giữ đúng phép tính của CPython")]
            let nua = (du + le_tong) * 0.5;
            tron = 2.0 * nua.round() - le_tong;
        }
        #[expect(clippy::cast_possible_truncation, reason = "|tron| <= 1")]
        {
            tong += i128::from(tron as i64);
        }
    }
    i64::try_from(tong).ok()
}

/// `round(x, n)` của Python (làm tròn đúng trên giá trị nhị phân, nửa về chẵn).
pub fn py_round(x: f64, n: usize) -> f64 {
    format!("{x:.n$}").parse().unwrap_or(x)
}

fn ngay_str(m: Moc) -> String {
    let n = m.ngay();
    format!("{}-{:02}-{:02}", n.nam, n.thang, n.ngay)
}

/// Bản Python trừ múi giờ bằng `datetime`; ra ngoài năm 1..9999 thì `OverflowError`.
fn kiem_tran(local: Moc, offset: Option<f64>) -> Result<(), LoiBatTu> {
    let off = offset.unwrap_or(khk_lich::DEFAULT_UTC_OFFSET);
    if !(-12.0..=14.0).contains(&off) {
        return Ok(());
    }
    let Some(us) = micro_cua_gio(off) else {
        return Ok(());
    };
    let dau = so_ngay(1, 1, 1) * US_PER_DAY;
    let cuoi = (so_ngay(9999, 12, 31) + 1) * US_PER_DAY;
    let utc = local.micro() - us;
    if utc < dau || utc >= cuoi {
        return Err(LoiBatTu::DauVaoHong("date value out of range".into()));
    }
    Ok(())
}

fn tokens(gz: CanChi, nhat_chu: usize) -> Vec<String> {
    vec![
        CAN[gz.can].to_owned(),
        CHI[gz.chi].to_owned(),
        gz.han(),
        hanh_can(gz.can).en().to_owned(),
        hanh_chi(gz.chi).en().to_owned(),
        ten_god(nhat_chu, gz.can).han().to_owned(),
    ]
}

fn sap() -> LoiBatTu {
    LoiBatTu::DauVaoHong("natal_xiji: favorable_tokens / unfavorable_tokens không đọc được".into())
}

/// Lập lá Bát Tự; kết quả là JSON giống hệt bản Python (`ok: true`).
///
/// # Errors
/// Lỗi lịch (`YEAR_OUT_OF_RANGE`, `UTC_OFFSET_INVALID`, ...) thành [`LoiBatTu::Ma`]; đầu vào
/// làm bản Python sập thành [`LoiBatTu::DauVaoHong`].
#[expect(
    clippy::too_many_lines,
    reason = "theo sát hàm build của bản Python để dễ đối chiếu"
)]
pub fn lap(dv: &DauVao) -> Result<Value, LoiBatTu> {
    kiem_tran(dv.gio_sinh, dv.utc_offset)?;
    let chart = four_pillars(dv.gio_sinh, dv.utc_offset, dv.late_zi_rule)?;
    let jie = days_to_relevant_jie(dv.gio_sinh, dv.gioi, dv.utc_offset)?;
    let p = &chart.pillars;
    let gz4 = [
        CanChi::tu_lich(&p.year),
        CanChi::tu_lich(&p.month),
        CanChi::tu_lich(&p.day),
        CanChi::tu_lich(&p.hour),
    ];
    let tru: [Tru; 4] = [
        ("year", gz4[0]),
        ("month", gz4[1]),
        ("day", gz4[2]),
        ("hour", gz4[3]),
    ];
    let nhat_chu = gz4[2].can;
    let khoa_lich = [&p.year, &p.month, &p.day, &p.hour];
    let extra = bo_sung::enrich(&tru);

    let mut pillars = Map::new();
    let mut visible_tg: Vec<ThapThan> = Vec::new();
    for (i, (k, g)) in tru.iter().enumerate() {
        let hidden: Vec<Value> = HIDDEN_STEMS[g.chi]
            .iter()
            .enumerate()
            .map(|(j, h)| {
                json!({"stem": CAN[*h], "element": hanh_can(*h).vi(),
                       "ten_god": ten_god(nhat_chu, *h).json(), "main_qi": j == 0,
                       "revealed": gz4.iter().any(|x| x.can == *h)})
            })
            .collect();
        let mut entry = json!({
            "ganzhi": khoa_lich[i].han, "vi": khoa_lich[i].vi, "stem": CAN[g.can],
            "branch": CHI[g.chi], "stem_element": hanh_can(g.can).vi(),
            "branch_element": hanh_chi(g.chi).vi(), "hidden_stems": hidden});
        if *k == "day" {
            entry["stem_ten_god"] = json!({"han": "日主", "vi": "Nhật chủ"});
        } else {
            let tg = ten_god(nhat_chu, g.can);
            entry["stem_ten_god"] = tg.json();
            visible_tg.push(tg);
        }
        if let Value::Object(m) = &mut entry {
            m.extend(extra.pillars[i].clone());
        }
        pillars.insert((*k).to_owned(), entry);
    }

    // Nguyệt lệnh: bản khí chi tháng.
    let month_main = HIDDEN_STEMS[gz4[1].chi][0];
    let month_tg = ten_god(nhat_chu, month_main);
    let nl = engine::month_command(month_tg, &visible_tg);
    let month_cmd = json!({
        "profile": "ZIPING_MONTH_COMMAND_V1", "month_ten_god": nl.month_ten_god.han(),
        "state": nl.state, "signals": nl.signals, "month_main_qi": CAN[month_main],
        "present_basis": "thập thần các can lộ (năm, tháng, giờ)"});

    // Đếm hành thô: 4 can + bản khí 4 chi.
    let mut dem = [0_u32; 5];
    for g in gz4 {
        dem[hanh_can(g.can) as usize] += 1;
        dem[hanh_can(HIDDEN_STEMS[g.chi][0]) as usize] += 1;
    }
    let counts: Map<String, Value> = Hanh::TAT_CA
        .iter()
        .map(|h| (h.vi().to_owned(), Value::from(dem[*h as usize])))
        .collect();

    let mut strength = engine::assess_strength(dv.strength_state);
    strength["state_source"] = Value::from(if dv.strength_state.is_some() {
        "USER_DECLARED"
    } else {
        "NOT_DETERMINED_BY_KHK"
    });

    // Đại vận.
    let chieu = if jie.direction == "FORWARD" {
        engine::Chieu::Thuan
    } else {
        engine::Chieu::Nghich
    };
    let age0 = engine::start_age(jie.days_to_relevant_jie);
    // Tám vận đầu; năm xem muộn hơn thì thêm cho tới vận chứa năm ấy (người trên khoảng 80 tuổi). Tới
    // hết tháng 2 năm sau vì năm Bát Tự kéo tới Lập Xuân.
    let den = dv
        .query_year
        .map_or(i64::MIN, |qy| so_ngay(qy + 1, 3, 1) * US_PER_DAY);
    let seq = engine::progress(gz4[1], chieu, 60);
    // Bản Python đọc lại giờ UTC từ chuỗi `chart["utc"]` (bỏ phần dưới giây).
    let birth_utc = Moc::tu_micro(lap_moc(&chart.utc)?);
    let offset = chart.input.utc_offset;
    let lech_gio = micro_timedelta(offset, US_PER_HOUR)
        .ok_or_else(|| LoiBatTu::DauVaoHong("utc_offset".into()))?;
    let at_age = |age: f64| -> Result<Moc, LoiBatTu> {
        let d = micro_timedelta(age * TROPICAL_YEAR_DAYS, US_PER_DAY)
            .ok_or_else(|| LoiBatTu::DauVaoHong("tuổi khởi vận".into()))?;
        Ok(birth_utc.cong_micro(lech_gio).cong_micro(d))
    };
    let mut dayun: Vec<(CanChi, Moc, Value)> = Vec::new();
    for (i, gz) in seq.iter().enumerate() {
        let a = age0 + f64::from(u32::try_from(10 * i).unwrap_or(0));
        let bat_dau = at_age(a)?;
        if i >= 8 && bat_dau.micro() > den {
            break;
        }
        let v = json!({
            "index": i + 1, "ganzhi": gz.han(), "vi": gz.vi(),
            "stem_ten_god": ten_god(nhat_chu, gz.can).json(), "nap_am": bo_sung::nap_am(*gz),
            "truong_sinh": bo_sung::truong_sinh(nhat_chu, gz.chi),
            "start_age_years": py_round(a, 4), "approx_start_local": ngay_str(bat_dau)});
        dayun.push((*gz, bat_dau, v));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "tuổi khởi vận không âm và nhỏ (dưới 11 năm)"
    )]
    let yrs = age0.trunc() as u32;
    let months = (age0 - f64::from(yrs)) * 12.0;
    let dayun_info = json!({
        "profile": engine::DAYUN_PROFILE, "direction": jie.direction,
        "relevant_jie": jie.relevant_jie,
        "days_to_relevant_jie": py_round(jie.days_to_relevant_jie, 6),
        "start_age_years": py_round(age0, 6),
        "start_age_vi": format!("{yrs} tuổi {months:.1} tháng (tuổi thực)"),
        "rounding_policy": "NONE_PRESERVE_FRACTION",
        "rule": "三日折一年 (Uyên Hải); 1 ngày = 4 tháng",
        "pillars": dayun.iter().map(|d| d.2.clone()).collect::<Vec<_>>()});

    let mut out = json!({
        "ok": true, "schema": SCHEMA,
        "normalized_input": {
            "birth_time": chart.input.local, "utc_offset": offset,
            "sex": if dv.gioi == Sex::Male { "MALE" } else { "FEMALE" },
            "late_zi_rule": chart.input.late_zi_rule, "query_year": dv.query_year},
        "day_master": {"stem": CAN[nhat_chu], "element": hanh_can(nhat_chu).vi(),
                       "polarity": if can_duong(nhat_chu) { "Dương" } else { "Âm" }},
        "pillars": pillars,
        "month_command": month_cmd,
        "element_tally_raw": {"basis": "4 can + bản khí 4 chi, mỗi chữ 1", "counts": counts,
                              "note": "đếm thô để tham khảo, KHÔNG phải kết luận vượng nhược"},
        "strength": strength,
        "tuan_khong": extra.tuan_khong,
        "relations": extra.relations,
        "than_sat": extra.than_sat,
        "than_sat_tham_khao": extra.than_sat_tham_khao,
        "dayun": dayun_info,
        "jie_context": chart.jie,
    });

    // Lưu niên.
    if let Some(qy) = dv.query_year {
        out["liunian"] = luu_nien(qy, offset, nhat_chu, &tru, &dayun, dv.natal_xiji.as_ref())?;
    }

    let profiles = [
        json!({"profile": "YUANHAI_TENGOD_V1", "state": "COMPUTED"}),
        out["month_command"].clone(),
        out["strength"].clone(),
        json!({"profile": engine::DAYUN_PROFILE, "state": "READY"}),
    ];
    out["reading_envelope"] = engine::envelope(&profiles);
    out["profile_composition"] = engine::compose(&profiles);

    let mut warnings: Vec<String> = Vec::new();
    let truoc = birth_utc.micro() - lap_moc(&chart.jie.previous.utc)?;
    let sau = lap_moc(&chart.jie.next.utc)? - birth_utc.micro();
    if truoc.min(sau) < NEAR_JIE_US {
        warnings.push(
            "BORN_NEAR_JIE: sinh cách giờ giao tiết chưa tới 2 giờ; giờ sinh lệch một chút là trụ tháng có thể đổi (cả trụ năm, nếu tiết đó là Lập Xuân)".into(),
        );
    }
    if nl.signals.contains(&"PROFILE_REQUIRES_DETAILED_RULE_BODY") {
        warnings.push(format!(
            "MONTH_COMMAND_RULE_BODY_PENDING: QMystic chưa có quy tắc chi tiết cho nguyệt lệnh {}; chỉ nêu dữ kiện, không luận thành cách hay phá cách",
            month_tg.han()
        ));
    } else if nl.signals.is_empty() {
        warnings.push(format!(
            "MONTH_COMMAND_NO_SIGNAL: với nguyệt lệnh {}, các can hiện trên bốn trụ không khớp quy tắc thành cách hay phá cách nào QMystic đang có",
            month_tg.han()
        ));
    }
    warnings.push(
        "TRUE_SOLAR_TIME_NOT_APPLIED: dùng giờ đồng hồ nơi sinh, chưa chỉnh theo giờ Mặt Trời thực"
            .into(),
    );
    out["warnings"] = json!(warnings);
    out["ruleset"] = json!({
        "calendar_profile": khk_lich::PROFILE_ID,
        "hidden_stems": {"source_id": "yuanhai_ziping", "section": "又地支藏遁歌",
            "main_qi_rule": "bản khí = tàng can cùng hành với địa chi (quy ước QMystic, cần đối chiếu Tử Bình Chân Thuyên)"},
        "year_boundary": "立春", "month_boundary": "節", "hour_boundary": "23:00 mở giờ Tý",
        "dayun_start_profile": engine::DAYUN_PROFILE,
        "bo_sung": bo_sung::ruleset(),
    });
    out["boundaries"] = json!({"rule_type": "TRADITIONAL_RULE", "predictive_claim": false,
        "empirical_claim": false, "universal_useful_god": false, "majority_vote": false});
    out["engine_integrity"] = json!({
        "checksum_file": format!("CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"),
        "verified_modules": ENGINE_MODULES});
    Ok(out)
}

/// Micro giây của chuỗi UTC `%Y-%m-%dT%H:%M:%SZ` do `khk-lich` in.
fn lap_moc(s: &str) -> Result<i64, LoiBatTu> {
    let so = |a: usize, z: usize| s.get(a..z).and_then(|x| x.parse::<u32>().ok());
    (|| {
        Moc::tu_ngay_gio(
            i32::try_from(so(0, 4)?).ok()?,
            so(5, 7)?,
            so(8, 10)?,
            so(11, 13)?,
            so(14, 16)?,
            so(17, 19)?,
        )
    })()
    .map(Moc::micro)
    .ok_or_else(|| LoiBatTu::DauVaoHong(format!("mốc tiết không đọc được: {s}")))
}

fn luu_nien(
    qy: i32,
    offset: f64,
    nhat_chu: usize,
    tru: &[Tru; 4],
    dayun: &[(CanChi, Moc, Value)],
    xiji: Option<&HyKy>,
) -> Result<Value, LoiBatTu> {
    let lichun = terms_in_year(i128::from(qy))?
        .into_iter()
        .find(|t| t.longitude == 315)
        .ok_or_else(|| LoiBatTu::DauVaoHong(format!("không có Lập Xuân năm {qy}")))?;
    let idx = usize::try_from((i64::from(qy) - 4).rem_euclid(60)).unwrap_or(0);
    let gz = CanChi::tu_vi_tri(idx);
    let giua_nam = Moc::tu_micro(so_ngay(qy, 7, 1) * US_PER_DAY).ngay();
    let current = dayun
        .iter()
        .rev()
        .find(|(_, m, _)| m.ngay() <= giua_nam)
        .map(|(g, _, _)| *g);
    let mut ln = json!({
        "year": qy, "ganzhi": gz.han(), "starts_at_lichun_local": lichun.to_dict(offset)?.local,
        "stem_ten_god": ten_god(nhat_chu, gz.can).json(), "nap_am": bo_sung::nap_am(gz),
        "truong_sinh": bo_sung::truong_sinh(nhat_chu, gz.chi),
        "relations": bo_sung::relations_with("liunian", gz, tru),
        "than_sat_hits": bo_sung::than_sat_hits_for(gz, tru),
        "dayun_in_effect_mid_year": current.map_or_else(|| "BEFORE_FIRST_DAYUN".to_owned(), CanChi::han),
    });
    if let Some(dy) = current {
        ln["dayun_relations"] = json!(bo_sung::relations_with("dayun", dy, tru));
        ln["dayun_than_sat_hits"] = json!(bo_sung::than_sat_hits_for(dy, tru));
    }
    ln["xingyun"] = match xiji {
        Some(hk) => {
            let dy_eval = match current {
                Some(dy) => engine::xingyun(&tokens(dy, nhat_chu), hk).ok_or_else(sap)?,
                None => json!({"state": "UNRESOLVED"}),
            };
            let ln_eval = engine::xingyun(&tokens(gz, nhat_chu), hk).ok_or_else(sap)?;
            let ov = engine::overlay(&dy_eval, &ln_eval);
            json!({"dayun": dy_eval, "liunian": ln_eval, "overlay": ov,
                   "xiji_source": "USER_DECLARED"})
        }
        None => json!({"state": "UNRESOLVED_NATAL_XIJI",
            "note": "QMystic không tự định hỷ kỵ, dụng thần; chỉ tính khi người xem hoặc thầy khai (natal_xiji)"}),
    };
    Ok(ln)
}

#[cfg(test)]
mod tests {
    use super::{micro_timedelta, py_round};

    #[test]
    fn timedelta_nhu_cpython() {
        assert_eq!(micro_timedelta(7.0, 3_600_000_000), Some(25_200_000_000));
        assert_eq!(micro_timedelta(-5.75, 3_600_000_000), Some(-20_700_000_000));
        // timedelta(days=1e-11) == timedelta(microseconds=1) (0.864 µs làm tròn lên).
        assert_eq!(micro_timedelta(1e-11, 86_400_000_000), Some(1));
        assert_eq!(
            micro_timedelta(0.5 / 86_400_000_000.0, 86_400_000_000),
            Some(0)
        );
    }

    #[test]
    fn lam_tron_nhu_python() {
        assert!((py_round(7.123_456_789, 6) - 7.123_457).abs() < 1e-12);
        assert!((py_round(0.125, 2) - 0.12).abs() < 1e-12);
    }
}
