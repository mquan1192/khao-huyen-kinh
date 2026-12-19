//! Bảng của engine (YAML trong `artifact/ENGINE`), đã đổi sang `data/xjbf.json` bởi
//! `rust/tools/sinh_trach_nhat.py` và nhúng vào tệp chạy.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use serde::Deserialize;

/// Nội dung `data/xjbf.json`.
pub(crate) const XJBF_JSON: &str = include_str!("../data/xjbf.json");

/// Một tháng của bảng tháng 協紀 (`MONTH_FACTOR_PROFILE_XJBF_V20_31`): chi tháng và các thần sát theo tháng.
#[derive(Debug, Deserialize)]
pub(crate) struct Thang {
    pub(crate) month_branch: String,
    /// Các khóa còn lại (`天徳`, `月破`, …) → can, chi hoặc quẻ; `null` khi sách để trống.
    #[serde(flatten)]
    pub(crate) muc: BTreeMap<String, Option<String>>,
}

/// Tập theo mùa; thiếu mùa là `null` (engine gặp `KeyError` và bỏ qua thần sát đó).
#[derive(Debug, Deserialize)]
pub(crate) struct TheoMua {
    pub(crate) spring: Option<Vec<String>>,
    pub(crate) summer: Option<Vec<String>>,
    pub(crate) autumn: Option<Vec<String>>,
    pub(crate) winter: Option<Vec<String>>,
}

/// Công thức một thần sát (`FACTOR_FORMULAS_XJBF_V3` rồi `V4_C17`).
#[derive(Debug, Deserialize)]
#[serde(tag = "rule_type", content = "rule")]
pub(crate) enum Luat {
    #[serde(rename = "MONTH_GANZHI_LOOKUP")]
    ThangCanChi(Vec<Option<String>>),
    #[serde(rename = "MONTH_STEM_LOOKUP")]
    ThangCan(Vec<Option<String>>),
    #[serde(rename = "MONTH_BRANCH_LOOKUP")]
    ThangChi(Vec<Option<String>>),
    #[serde(rename = "MONTH_GANZHI_SET")]
    ThangTapCanChi(Vec<Option<Vec<String>>>),
    #[serde(rename = "MONTH_STEM_SET")]
    ThangTapCan(Vec<Option<Vec<String>>>),
    #[serde(rename = "MONTH_BRANCH_SET")]
    ThangTapChi(Vec<Option<Vec<String>>>),
    #[serde(rename = "SEASON_STEM_SET")]
    MuaCan(TheoMua),
    #[serde(rename = "SEASON_BRANCH_SET")]
    MuaChi(TheoMua),
    #[serde(rename = "SEASON_GANZHI_SET")]
    MuaCanChi(TheoMua),
    #[serde(rename = "SEXAGENARY_SET")]
    TapCanChi(Vec<String>),
    #[serde(rename = "DAY_BRANCH_SET")]
    TapChi(Vec<String>),
    #[serde(rename = "MONTH_TRIAD_OTHER_BRANCHES")]
    TamHop(Vec<Vec<String>>),
}

/// Một thần sát có công thức.
#[derive(Debug, Deserialize)]
pub(crate) struct CongThuc {
    pub(crate) factor: String,
    #[serde(flatten)]
    pub(crate) luat: Luat,
}

/// Nghi kỵ của một nhóm việc (`ACTION_RULES_V11_FULL_CANDIDATE`).
#[derive(Debug, Deserialize)]
pub(crate) struct Viec {
    pub(crate) actions: Vec<String>,
    pub(crate) yi: Vec<String>,
    pub(crate) ji: Vec<String>,
    /// Loại của từng điều kiện (`LUNAR_DAY_JI`, `SUBACTION_JI`, …).
    pub(crate) conditions: Vec<String>,
    pub(crate) default_policy: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Tep {
    thang: Vec<Thang>,
    kien_tru: Vec<String>,
    cong_thuc: Vec<CongThuc>,
    viec: Vec<Viec>,
    bang_gio: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

/// Các bảng đã nạp.
#[derive(Debug)]
pub(crate) struct DuLieu {
    /// 12 tháng, chỉ số 0 là tháng 1.
    pub(crate) thang: Vec<Thang>,
    /// Vòng 建除 (12 mục).
    pub(crate) kien_tru: Vec<String>,
    pub(crate) cong_thuc: Vec<CongThuc>,
    viec: Vec<Viec>,
    theo_viec: HashMap<String, usize>,
    /// Bảng giờ quyển 32 đã kiểm: can chi ngày → (chi giờ, thần sát) theo thứ tự trong sách.
    pub(crate) bang_gio: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

impl DuLieu {
    /// Nghi kỵ của một việc (việc đầu tiên khớp, như `by_action` của engine).
    pub(crate) fn viec(&self, ten: &str) -> Option<&Viec> {
        self.theo_viec.get(ten).map(|&i| &self.viec[i])
    }
}

/// Bảng nhúng, nạp một lần.
///
/// # Panics
/// Khi tệp nhúng hỏng; test `du_lieu_nap_duoc` giữ cho việc này không xảy ra.
pub(crate) fn du_lieu() -> &'static DuLieu {
    static DL: OnceLock<DuLieu> = OnceLock::new();
    DL.get_or_init(|| {
        let t: Tep = serde_json::from_str(XJBF_JSON).expect("data/xjbf.json đúng dạng");
        let mut theo_viec = HashMap::new();
        for (i, v) in t.viec.iter().enumerate() {
            for a in &v.actions {
                let cu = theo_viec.insert(a.clone(), i);
                assert!(cu.is_none(), "việc trùng trong bảng nghi kỵ: {a}");
            }
        }
        assert_eq!(t.thang.len(), 12, "bảng tháng đủ 12 tháng");
        assert_eq!(t.kien_tru.len(), 12, "vòng 建除 đủ 12 mục");
        DuLieu {
            thang: t.thang,
            kien_tru: t.kien_tru,
            cong_thuc: t.cong_thuc,
            viec: t.viec,
            theo_viec,
            bang_gio: t.bang_gio,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::du_lieu;

    #[test]
    fn du_lieu_nap_duoc() {
        let d = du_lieu();
        assert_eq!(d.cong_thuc.len(), 63);
        assert!(d.viec("嫁娶").is_some());
        assert_eq!(d.bang_gio.len(), 4);
    }
}
