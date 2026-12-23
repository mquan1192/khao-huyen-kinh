//! Kiểm kho tri thức: thẻ cổ thư, phong thủy, văn khấn, Lục Nhâm.

use std::collections::{BTreeSet, HashSet};

use crate::yaml::Value;

use crate::duong;
use crate::gia::{Gia, Loi, cac_tep_yaml, doc, doc_chu};
use crate::so_nguon::theo_ma;

const CAN: &str = "甲乙丙丁戊己庚辛壬癸";
const CHI: &str = "子丑寅卯辰巳午未申酉戌亥";
const HANH: &str = "木火土金水";
const QUAI: &str = "乾坎艮震巽離坤兌";
const LOAI_CAU: [&str; 3] = ["cat", "hung", "ghi"];
/// Tên người viết dữ liệu dùng để nói rõ điều gì chưa có sách ghi.
const CHUA_CO_SACH: &str = "chưa có sách";

fn tep(ten: &str) -> Result<Value, Loi> {
    doc(&format!("{}/{ten}.yaml", duong::TRI_THUC))
}

fn tap(v: &Value) -> HashSet<&str> {
    v.cac_chu().into_iter().collect()
}

fn cac_ma<'a>(ds: &'a Value, khoa: &str) -> HashSet<&'a str> {
    ds.ds().iter().map(|m| m.o(khoa).chu()).collect()
}

/// Mọi lỗi của kho tri thức.
pub(crate) fn kiem() -> Result<Vec<String>, Loi> {
    let mut loi = kiem_the(&tep("cards")?, &doc(duong::WORKS)?);
    loi.extend(PhongThuy::doc()?.kiem());
    loi.extend(kiem_van_khan()?);
    loi.extend(kiem_luc_nham()?);
    loi.extend(kiem_khuon_mat(&tep("tuong_phap/khuon_mat")?));
    loi.extend(kiem_khoa_hoc()?);
    Ok(loi)
}

// ---- Thẻ cổ thư ----

/// Tên sao và tứ hóa mà môn Tử Vi trả ra; khóa của thẻ Tử Vi phải nằm trong đây.
const SAO_TU_VI: &str = "紫微 天機 太陽 武曲 天同 廉貞 天府 太陰 貪狼 巨門 天相 天梁 七殺 破軍 文昌 文曲 左輔 右弼 天馬 \
    祿存 擎羊 陀羅 地劫 天空 天刑 天姚 龍池 鳳閣 台輔 封誥 紅鸞 天喜 天魁 天鉞 火星 鈴星 化祿 化權 化科 化忌";
const THAP_THAN: [&str; 10] = [
    "比肩", "劫財", "食神", "傷官", "偏財", "正財", "七殺", "正官", "偏印", "正印",
];

fn khoa_bat_tu(k: &str) -> bool {
    let c: Vec<char> = k.chars().collect();
    match c[..] {
        [can] => CAN.contains(can),
        [can, '日', chi, '月'] => CAN.contains(can) && CHI.contains(chi),
        _ => THAP_THAN.contains(&k) || ["陽刃", "月令", "大運"].contains(&k),
    }
}

fn kiem_the(d: &Value, works: &Value) -> Vec<String> {
    let sach = theo_ma(works);
    let sao: Vec<&str> = SAO_TU_VI.split_whitespace().collect();
    let the = d.o("cards").ds();
    let mut loi = Vec::new();
    let mut da_co = HashSet::new();
    for c in the {
        let id = c.o("id").chu();
        if !da_co.insert(id) {
            loi.push(format!("cards: {id} trùng mã"));
        }
        for k in [
            "id",
            "mon",
            "keys",
            "kind",
            "source_id",
            "page",
            "locator",
            "quote",
            "vi",
        ] {
            if !c.o(k).co() {
                loi.push(format!("cards: {id} thiếu {k}"));
            }
        }
        if !sach.contains_key(c.o("source_id").chu()) {
            loi.push(format!("cards: {id} source_id không có trong works.yaml"));
        }
        let tu_vi = match c.o("mon").chu() {
            "tu_vi" => true,
            "bat_tu" => false,
            m => {
                loi.push(format!("cards: {id} mon lạ {m}"));
                continue;
            }
        };
        if c.o("unpunctuated").co() {
            if !c.o("page").chu().contains("四庫全書本") {
                loi.push(format!(
                    "cards: {id} unpunctuated chỉ dùng cho bản Tứ Khố không chấm câu"
                ));
            }
        } else if !c.o("quote").chu().ends_with('。') {
            loi.push(format!("cards: {id} quote phải là câu trọn vẹn"));
        }
        for k in c.o("keys").cac_chu() {
            if !(if tu_vi {
                sao.contains(&k)
            } else {
                khoa_bat_tu(k)
            }) {
                loi.push(format!("cards: {id} khóa {k} không môn nào trả ra"));
            }
        }
    }
    let ban_dich = d.o("translation");
    if ban_dich.o("reviewed").as_bool() != Some(true) && !ban_dich.o("note").chu().contains("chưa")
    {
        loi.push("cards: translation thiếu ghi chú trạng thái hiệu đính".to_owned());
    }
    let tra = |k: &str| {
        the.iter()
            .filter(|c| c.o("keys").cac_chu().contains(&k))
            .count()
    };
    for k in sao.iter().take(14).chain(&THAP_THAN) {
        if tra(k) == 0 {
            loi.push(format!("cards: chưa có thẻ nào cho {k}"));
        }
    }
    // 窮通寶鑑: mỗi can ngày, mỗi tháng sinh đúng một thẻ; riêng Ất tháng Sửu bản chép không có câu mở.
    for can in CAN.chars() {
        for chi in CHI.chars() {
            let k = format!("{can}日{chi}月");
            let co: Vec<&str> = the
                .iter()
                .filter(|c| c.o("kind").chu() == "dieu_hau" && c.o("keys").cac_chu().contains(&&*k))
                .map(|c| c.o("source_id").chu())
                .collect();
            let can_co: &[&str] = if (can, chi) == ('乙', '丑') {
                &[]
            } else {
                &["qiongtong_baojian"]
            };
            if co != can_co {
                loi.push(format!(
                    "cards: {k} phải có đúng một thẻ điều hậu, đang có {co:?}"
                ));
            }
        }
    }
    loi
}

// ---- Phong thủy ----

/// Sao du niên theo chữ trong câu quyết, và hành của sao.
const HANH_SAO: [(char, char); 8] = [
    ('生', '木'),
    ('天', '土'),
    ('延', '金'),
    ('伏', '木'),
    ('禍', '土'),
    ('六', '水'),
    ('五', '火'),
    ('絕', '金'),
];

/// Quan hệ ngũ hành của sao với phương nó rơi vào.
fn quan_he(sao: char, cung: char) -> &'static str {
    let vi_tri = |h: char| HANH.chars().position(|x| x == h).unwrap_or(5);
    match (vi_tri(cung) + 5 - vi_tri(sao)) % 5 {
        0 => "ty_hoa",
        1 => "sao_sinh_cung",
        2 => "sao_khac_cung",
        3 => "cung_khac_sao",
        _ => "cung_sinh_sao",
    }
}

/// Quy tắc Huyền Không mà phép tính dẫn tới.
const QUY_TAC: [&str; 32] = [
    "van_20",
    "van_ban",
    "phi_tinh",
    "dao_son_dao_huong",
    "ky_thuong_son",
    "nhap_tu",
    "phuc_ngam",
    "phan_ngam_5",
    "the_quai",
    "kiem_sai",
    "nguong_do",
    "thanh_mon",
    "thanh_mon_quyet",
    "thanh_mon_chinh",
    "thanh_mon_han",
    "linh_chinh",
    "linh_chinh_5",
    "linh_chinh_5_q5",
    "ngu_hoang_tu_tao",
    "thai_tue",
    "thuy_phap",
    "thuy_phap_dong_nguyen",
    "thuy_phap_tuong_dac",
    "thuy_phap_sai",
    "da_kiep",
    "da_kiep_dung",
    "da_kiep_suc",
    "da_kiep_tru",
    "hop_thap",
    "tam_ban",
    "sao_thang",
    "sao_thang_5",
];
/// Số cung Lạc thư của tám quái.
const LAC_THU: [(&str, i64); 8] = [
    ("坎", 1),
    ("坤", 2),
    ("震", 3),
    ("巽", 4),
    ("乾", 6),
    ("兌", 7),
    ("艮", 8),
    ("離", 9),
];

struct PhongThuy {
    tep: Vec<(String, Value)>,
    loi: Vec<String>,
}

impl PhongThuy {
    fn doc() -> Result<Self, Loi> {
        let tep = cac_tep_yaml(&format!("{}/phong_thuy", duong::TRI_THUC))?
            .into_iter()
            .map(|t| Ok((t.clone(), tep(&format!("phong_thuy/{t}"))?)))
            .collect::<Result<_, Loi>>()?;
        Ok(Self {
            tep,
            loi: Vec::new(),
        })
    }

    fn t(&self, ten: &str) -> Value {
        self.tep
            .iter()
            .find(|(t, _)| t == ten)
            .map_or(Value::Null, |(_, v)| v.clone())
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "như assert!: điều phải đúng và lời báo"
    )]
    fn can(&mut self, dung: bool, loi: impl FnOnce() -> String) {
        if !dung {
            self.loi.push(loi());
        }
    }

    fn kiem(mut self) -> Vec<String> {
        let nguon = self.t("nguon");
        let ma = cac_ma(nguon.o("nguon"), "id");
        for m in [
            "tnk", "dttt", "tnnc", "xkbf", "yhj", "tttkh", "pvl", "tas", "htk", "qtdl", "bst",
            "tbk", "tkd", "tlk", "slqj", "lbk",
        ] {
            self.can(ma.contains(m), || format!("phong_thuy/nguon: thiếu {m}"));
        }
        for t in [
            "the_dat",
            "bo_tri",
            "cai_tao",
            "noi_hinh",
            "ngu_hanh",
            "huyen_khong",
        ] {
            let n = self.t(t).o("nguon").chu().to_owned();
            self.can(ma.contains(&*n), || {
                format!("{t}: nguồn {n} không có trong nguon.yaml")
            });
        }
        self.son();
        self.bang_kiem("the_dat");
        self.bang_kiem("noi_hinh");
        self.bang_kiem("the_nuoc");
        self.bo_tri();
        self.ngu_hanh();
        self.cai_tao();
        self.boi_mach(&ma);
        self.huyen_khong(&ma);
        self.thuoc_lo_ban(&ma);
        self.loi
    }

    fn son(&mut self) {
        let d = self.t("son24");
        let son = d.o("son").ds();
        let vong: String = son.iter().map(|s| s.o("han").chu()).collect();
        self.can(
            vong == "壬子癸丑艮寅甲卯乙辰巽巳丙午丁未坤申庚酉辛戌乾亥",
            || "son24: phải đủ 24 sơn, đúng thứ tự vòng của tnk".to_owned(),
        );
        for (i, s) in (0_i64..).zip(son) {
            let han = s.o("han").chu();
            self.can(s.o("tam").so() == (345 + 15 * i) % 360, || {
                format!("son24: {han} sai tâm")
            });
            let que = "坎艮震巽離坤兌乾"
                .chars()
                .nth(usize::try_from(i / 3).unwrap_or(0));
            self.can(s.o("que").chu().chars().next() == que, || {
                format!("son24: {han} sai quái")
            });
        }
    }

    /// Bảng câu sách để người xem đánh dấu: mã không trùng, đủ trường, nhóm và loại có thật.
    fn bang_kiem(&mut self, ten: &str) {
        let d = self.t(ten);
        let nhom = cac_ma(d.o("nhom"), "key");
        let mut da_co = HashSet::new();
        for m in d.o("muc").ds() {
            let id = m.o("id").chu();
            let dung = da_co.insert(id)
                && nhom.contains(m.o("nhom").chu())
                && LOAI_CAU.contains(&m.o("loai").chu())
                && m.du(&["id", "han", "viec", "dich"]);
            self.can(dung, || {
                format!("{ten}: {id} trùng mã, thiếu trường hoặc sai nhóm, loại")
            });
        }
    }

    fn bo_tri(&mut self) {
        let d = self.t("bo_tri");
        let viec = [
            "o", "trach", "cua", "loi", "gieng", "bep", "coi_xay", "chuong", "nuoc",
        ];
        let quai: BTreeSet<String> = QUAI.chars().map(String::from).collect();
        let co: BTreeSet<String> = d.o("cung").cac_khoa().into_iter().collect();
        self.can(co == quai, || "bo_tri: phải đủ 8 cung".to_owned());
        for x in d.o("nguyen_tac").ds() {
            self.can(x.du(&["id", "han", "dich"]), || {
                format!("bo_tri: nguyên tắc {} thiếu trường", x.o("id").chu())
            });
        }
        for k in ["dong", "tay"] {
            self.can(d.o("vo_chong").o(k).du(&["ten", "han", "dich"]), || {
                format!("bo_tri: vo_chong.{k} thiếu trường")
            });
        }
        for (g, c) in d.o("cung").cap() {
            let nhom = if "震巽坎離".contains(&*g) {
                "dong"
            } else {
                "tay"
            };
            self.can(c.o("nhom").chu() == nhom, || {
                format!("bo_tri: {g} sai nhóm")
            });
            let quyet: Vec<char> = c.o("quyet").chu().chars().collect();
            self.can(
                quyet.len() == 8 && c.o("quyet").chu().starts_with(&*g),
                || format!("bo_tri: {g} câu quyết phải 8 chữ, mở bằng tên cung"),
            );
            let mut co: Vec<&str> = c.o("muc").ds().iter().map(|m| m.o("viec").chu()).collect();
            let mut can = viec.to_vec();
            co.sort_unstable();
            can.sort_unstable();
            self.can(co == can, || {
                format!("bo_tri: {g} phải có đủ 9 việc, mỗi việc một mục")
            });
            // Sao sách gọi tên phải khớp câu quyết du niên của chính cung đó, đếm theo vòng tám quái.
            let vi_tri = |p: &str| QUAI.chars().position(|x| p == x.to_string());
            let goc = vi_tri(&g).unwrap_or(0);
            let sao_o = |p: &str| match (vi_tri(p)? + 8 - goc) % 8 {
                0 => Some('伏'),
                n => quyet.get(n).copied(),
            };
            for m in c.o("muc").ds() {
                let ten = m.o("viec").chu();
                let dung = d.o("viec").o(ten).co() || d.o("viec").cac_chu().contains(&ten);
                self.can(dung && m.du(&["han", "dich"]), || {
                    format!("bo_tri: {g}/{ten} thiếu trường")
                });
                let (phuong, sao) = (m.o("phuong").cac_chu(), m.o("sao").ds());
                let khop = phuong.len() == sao.len()
                    && phuong.iter().zip(sao).all(|(p, s)| {
                        vi_tri(p).is_some() && (s.is_null() || s.chu().chars().next() == sao_o(p))
                    });
                self.can(khop, || {
                    format!("bo_tri: {g}/{ten} phương và sao không khớp câu quyết")
                });
            }
        }
    }

    fn ngu_hanh(&mut self) {
        let d = self.t("ngu_hanh");
        let ca = d.o("ca").ds();
        let doi: HashSet<(&str, &str)> = ca
            .iter()
            .map(|c| (c.o("sao").chu(), c.o("cung").chu()))
            .collect();
        self.can(ca.len() == 25 && doi.len() == 25, || {
            "ngu_hanh: phải đủ 25 ca, mỗi cặp hành sao và hành phương một ca".to_owned()
        });
        for c in ca {
            let (sao, cung) = (c.o("sao").chu(), c.o("cung").chu());
            let mot = |s: &str| s.chars().next().filter(|h| HANH.contains(*h));
            let dung = mot(sao)
                .zip(mot(cung))
                .is_some_and(|(a, b)| quan_he(a, b) == c.o("quan_he").chu());
            self.can(dung, || format!("ngu_hanh: {sao} vào {cung} sai quan hệ"));
            let ket = ["tot", "xau", "tron_khong"].contains(&c.o("ket").chu());
            self.can(ket && c.du(&["han", "dich"]), || {
                format!("ngu_hanh: {sao} vào {cung} thiếu trường")
            });
            for (k, v) in c.o("theo_sao").cap() {
                let dung = HANH_SAO
                    .iter()
                    .any(|(s, h)| k == s.to_string() && sao == h.to_string())
                    && ["tot", "xau"].contains(&v.chu());
                self.can(dung, || {
                    format!("ngu_hanh: {sao} vào {cung} theo_sao {k} sai")
                });
            }
        }
    }

    /// Điều kiện `khi` chỉ dùng khóa đã biết và chỉ trỏ tới mục có thật.
    fn khi_dung(&self, khi: &Value, khoa: &[&str]) -> bool {
        let co_muc = |ten: &str| {
            let d = self.t(ten);
            tap(khi.o(ten)).is_subset(&cac_ma(d.o("muc"), "id"))
        };
        khi.cac_khoa().iter().all(|k| khoa.contains(&&**k))
            && ["the_dat", "noi_hinh", "the_nuoc"]
                .iter()
                .all(|t| co_muc(t))
            && tap(khi.o("sao_xau"))
                .iter()
                .all(|s| ["cua", "o", "cao"].contains(s))
    }

    fn cai_tao(&mut self) {
        for c in self.t("cai_tao").o("muc").ds() {
            let id = c.o("id").chu();
            let dung = c.du(&["id", "ten", "han", "dich", "quyen", "muc_sach"])
                && (c.o("loai").is_null() || c.o("loai").chu() == "tran");
            self.can(dung, || format!("cai_tao: {id} thiếu trường hoặc loai lạ"));
            let khi = self.khi_dung(
                c.o("khi"),
                &["sao_xau", "bep_tot", "khac_nhom", "the_dat", "noi_hinh"],
            );
            self.can(khi, || format!("cai_tao: {id} khi sai"));
        }
        let d = self.t("tuc_le");
        self.can(d.o("nhan").chu().contains(CHUA_CO_SACH), || {
            "tuc_le: nhãn phải ghi chưa có sách".to_owned()
        });
        let mut da_co = HashSet::new();
        for v in d.o("muc").ds() {
            let id = v.o("id").chu();
            let dung = da_co.insert(id) && v.du(&["id", "ten", "han", "tuc", "sach", "luu_y"]);
            self.can(dung, || format!("tuc_le: {id} trùng mã hoặc thiếu trường"));
            let khi = self.khi_dung(v.o("khi"), &["the_dat", "noi_hinh"]);
            self.can(khi, || format!("tuc_le: {id} khi sai"));
        }
        let du_hanh = HANH.chars().all(|h| d.o("mau_hanh").o(&h.to_string()).co());
        self.can(!da_co.contains("mau_menh") || du_hanh, || {
            "tuc_le: mau_hanh phải đủ năm hành".to_owned()
        });
    }

    fn boi_mach(&mut self, nguon: &HashSet<&str>) {
        for m in self.t("the_nuoc").o("muc").ds() {
            let dung = nguon.contains(m.o("nguon").chu()) && m.du(&["quyen", "muc_sach"]);
            self.can(dung, || {
                format!("the_nuoc: {} thiếu nguồn", m.o("id").chu())
            });
        }
        let d = self.t("boi_mach");
        let muc = d.o("muc").ds();
        let mut da_co = HashSet::new();
        for m in muc {
            let id = m.o("id").chu();
            let du = da_co.insert(id)
                && m.du(&[
                    "id", "nhom", "ten", "han", "dich", "goc", "ban", "muc_sach", "nguon",
                ]);
            self.can(du, || format!("boi_mach: {id} trùng mã hoặc thiếu trường"));
            let goc = m.o("goc").chu();
            let dung = ["duong", "am", "chung"].contains(&goc)
                && [1, 2].contains(&m.o("ban").so())
                && nguon.contains(m.o("nguon").chu());
            self.can(dung, || {
                format!("boi_mach: {id} sai gốc, số bản hoặc nguồn")
            });
            let khi = self.khi_dung(m.o("khi"), &["the_dat", "the_nuoc"]);
            self.can(khi, || format!("boi_mach: {id} khi sai"));
            self.can(
                goc != "am" || m.o("nhom").chu() != "cach_boi" || m.o("nay").co(),
                || format!("boi_mach: {id} gốc âm trạch phải có dòng nay nói cách hiểu cho đất ở"),
            );
        }
        self.can(
            cac_ma(d.o("nhom"), "key") == cac_ma(d.o("muc"), "nhom"),
            || "boi_mach: nhóm lạ hoặc nhóm không có mục".to_owned(),
        );
        let tt = d.o("truyen_thuyet");
        self.can(tt.o("nhan").chu().contains(CHUA_CO_SACH), || {
            "boi_mach: nhãn truyền thuyết phải ghi chưa có sách".to_owned()
        });
        for v in tt.o("muc").ds() {
            self.can(v.du(&["id", "ten", "han", "ke", "sach", "luu_y"]), || {
                format!("boi_mach: truyền thuyết {} thiếu trường", v.o("id").chu())
            });
        }
    }

    fn huyen_khong(&mut self, nguon: &HashSet<&str>) {
        let (d, son24) = (self.t("huyen_khong"), self.t("son24"));
        let son = son24.o("son").ds();
        // Ba sơn của một cung theo thứ tự vòng là địa, thiên, nhân nguyên.
        for (vi_tri, x) in ["dia", "thien", "nhan"].into_iter().enumerate() {
            let nl = d.o("nguyen_long").o(x);
            let mut co: Vec<char> = [nl.o("am").chu(), nl.o("duong").chu()]
                .concat()
                .chars()
                .collect();
            let mut can: Vec<char> = son
                .iter()
                .skip(vi_tri)
                .step_by(3)
                .flat_map(|s| s.o("han").chu().chars())
                .collect();
            co.sort_unstable();
            can.sort_unstable();
            self.can(co == can, || {
                format!(
                    "huyen_khong: {x} nguyên phải là sơn thứ {} của mỗi cung",
                    vi_tri + 1
                )
            });
        }
        let the = d.o("the_quai_sao").o("sao");
        let dung = the.cap().len() == 24
            && son
                .iter()
                .all(|s| [1, 2, 6, 7, 9].contains(&the.o(s.o("han").chu()).so()));
        self.can(dung, || {
            "huyen_khong: the_quai_sao phải đủ 24 sơn, sao là 1, 2, 6, 7, 9".to_owned()
        });
        // Sách: 13 sơn có sao thế khác số cung của chính sơn đó, 11 sơn không.
        let khac = son
            .iter()
            .filter(|s| !LAC_THU.contains(&(s.o("que").chu(), the.o(s.o("han").chu()).so())))
            .count();
        self.can(khac == 13, || {
            "huyen_khong: số sơn có sao thế khác số cung phải là 13 (論起星)".to_owned()
        });
        let co = cac_ma(d.o("quy_tac"), "id");
        for q in QUY_TAC {
            self.can(co.contains(q), || format!("huyen_khong: thiếu quy tắc {q}"));
        }
        for r in d.o("quy_tac").ds() {
            let n = r.o("nguon").as_str().unwrap_or(d.o("nguon").chu());
            let dung = r.du(&["id", "ten", "han", "dich", "quyen", "muc"]) && nguon.contains(n);
            self.can(dung, || {
                format!(
                    "huyen_khong: quy tắc {} thiếu trường hoặc nguồn lạ",
                    r.o("id").chu()
                )
            });
        }
        for k in ["da_kiep_nen_trong", "da_kiep_khong_dung"] {
            for x in d.o(k).ds() {
                let dung = son.iter().any(|s| s.o("han") == x.o("son"))
                    && (1..=9).contains(&x.o("van").so());
                self.can(dung, || format!("huyen_khong: {k} có cục lạ {x:?}"));
            }
        }
    }

    fn thuoc_lo_ban(&mut self, nguon: &HashSet<&str>) {
        let d = self.t("thuoc_lo_ban");
        let cung = d.o("cung").ds();
        let ten: String = cung.iter().map(|c| c.o("han").chu()).collect();
        let dung = ten == "財病離義官劫害吉"
            && cung.iter().zip(1..).all(|(c, i)| c.o("so").so() == i)
            && d.o("mat_sau").o("cung").ds().len() == 8
            && cung.iter().filter(|c| c.o("tot").co()).count() == 4;
        self.can(dung, || {
            "thuoc_lo_ban: phải có 8 cung 財病離義官劫害吉 theo thứ tự, 4 cung tốt, 8 cung mặt sau"
                .to_owned()
        });
        for c in cung {
            self.can(c.du(&["vi", "lbk", "slqj", "nghia", "sao"]), || {
                format!("thuoc_lo_ban: cung {} thiếu trường", c.o("han").chu())
            });
        }
        let bang = [
            d.o("do_dai"),
            d.o("cach_dung"),
            d.o("ap_bach").o("cau"),
            d.o("thuoc_khac"),
            d.o("doi_chieu"),
        ];
        for x in bang.into_iter().flat_map(Gia::ds) {
            let n = x.o("nguon").as_str().unwrap_or("slqj");
            self.can(nguon.contains(n), || {
                format!("thuoc_lo_ban: nguồn {n} không có trong nguon.yaml")
            });
        }
        self.can(d.o("nhan_tuc_le").chu().contains(CHUA_CO_SACH), || {
            "thuoc_lo_ban: nhãn thước ngày nay phải ghi chưa có sách".to_owned()
        });
        for t in d.o("thuoc_nay").ds() {
            self.can(t.du(&["id", "cm", "dung", "cung", "so_sach"]), || {
                format!("thuoc_lo_ban: thước {} thiếu trường", t.o("id").chu())
            });
        }
        // Mỗi cung dài 1 tấc 8 phân, hết 8 cung thì đếm lại.
        for v in d.o("vi_du").o("lbk").o("muc").ds() {
            let tac = v.o("tac").as_f64().unwrap_or_default();
            let so = (tac / 1.8).floor() % 8.0 + 1.0;
            self.can(v.o("cung").as_f64() == Some(so), || {
                format!(
                    "thuoc_lo_ban: ví dụ {tac} tấc không ra cung {}",
                    v.o("cung").so()
                )
            });
        }
    }
}

// ---- Văn khấn ----

/// Các đoạn nằm giữa `mo` và `dong` gần nhất.
fn trong_ngoac(s: &str, mo: char, dong: char) -> impl Iterator<Item = &str> {
    s.split(mo)
        .skip(1)
        .filter_map(move |x| x.split_once(dong).map(|(t, _)| t))
}

fn moi_chu<'a>(v: &'a Value, ra: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => ra.push(s),
        Value::Sequence(ds) => ds.iter().for_each(|x| moi_chu(x, ra)),
        Value::Mapping(m) => m.values().for_each(|x| moi_chu(x, ra)),
        _ => {}
    }
}

fn kiem_van_khan() -> Result<Vec<String>, Loi> {
    let nguon = tep("van_khan/nguon")?;
    let mut loi = kiem_hanh_khien(&nguon, &tep("van_khan/hanh_khien")?);
    for t in cac_tep_yaml(&format!("{}/van_khan/bai", duong::TRI_THUC))? {
        let b = tep(&format!("van_khan/bai/{t}"))?;
        loi.extend(kiem_bai(&nguon, &t, &b));
    }
    Ok(loi)
}

fn kiem_hanh_khien(so: &Value, hk: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let nguon = cac_ma(so.o("nguon"), "id");
    for n in so.o("nguon").ds() {
        let co_url = n.o("url").chu().starts_with("http");
        if !match n.o("loai").chu() {
            "co_thu" | "bao" | "dia_phuong" => co_url,
            l => l == "sach_in",
        } {
            loi.push(format!(
                "van_khan/nguon: {} loai lạ hoặc thiếu url",
                n.o("id").chu()
            ));
        }
    }
    let chi = "Tý Sửu Dần Mão Thìn Tỵ Ngọ Mùi Thân Dậu Tuất Hợi";
    if hk.o("nam").cac_khoa().join(" ") != chi {
        loi.push("hanh_khien: phải đủ 12 chi theo thứ tự Tý đến Hợi".to_owned());
    }
    for (nam, v) in hk.o("nam").cap() {
        if v.cap().len() != 3 || !v.du(&["hanh_khien", "hanh_binh", "phan_quan"]) {
            loi.push(format!("hanh_khien: năm {nam} thiếu trường"));
        }
    }
    for db in hk.o("di_ban").ds() {
        let (nam, muc, chon) = (db.o("nam").chu(), db.o("muc").chu(), db.o("chon"));
        let phieu = db.o("phieu").cap();
        let nhieu = phieu.iter().map(|(_, v)| v.ds().len()).max();
        if hk.o("nam").o(nam).o(muc) != chon
            || Some(db.o("phieu").o(chon.chu()).ds().len()) != nhieu
        {
            loi.push(format!(
                "hanh_khien: {nam}/{muc} không chọn cách nhiều phiếu nhất"
            ));
        }
        for i in phieu.iter().flat_map(|(_, v)| v.cac_chu()) {
            if !nguon.contains(i) {
                loi.push(format!("hanh_khien: phiếu {i} không có trong nguon.yaml"));
            }
        }
    }
    for i in hk.o("nguon_doi_chieu").cac_chu() {
        if !nguon.contains(i) {
            loi.push(format!("hanh_khien: nguồn {i} không có trong nguon.yaml"));
        }
    }
    loi
}

/// Chỗ trống người dùng tự điền.
const TU_DIEN: [&str; 5] = ["tin_chu", "dia_chi", "ho", "nguoi_mat", "ten_be"];
/// Chỗ trống KHK tự điền theo ngày.
const TU_TINH: [&str; 4] = ["ngay_am", "thang_am", "nam_am", "ngay_can_chi"];
/// Chỗ trống chỉ bài giao thừa mới có.
const GIAO_THUA: [&str; 8] = [
    "nam_cu", "nam_moi", "hk_cu", "hb_cu", "pq_cu", "hk_moi", "hb_moi", "pq_moi",
];

fn kiem_bai(so: &Value, ten: &str, b: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let nguon = cac_ma(so.o("nguon"), "id");
    let mut can = |dung: bool, cau: &str| {
        if !dung {
            loi.push(format!("van_khan/{ten}: {cau}"));
        }
    };
    can(b.o("id").chu() == ten, "id phải trùng tên tệp");
    for k in [
        "id", "ten", "nhom", "ngay", "khi_cung", "sam_le", "trinh_tu", "bai_khan", "nguon",
        "tin_cay",
    ] {
        can(!b.o(k).is_null(), &format!("thiếu {k}"));
    }
    can(
        b.o("thu_tu").is_null() || b.o("thu_tu").as_i64().is_some(),
        "thu_tu phải là số nguyên",
    );
    can(
        ["tet", "vong_doi", "thuong_ky", "nha_dat"].contains(&b.o("nhom").chu()),
        "nhom lạ",
    );
    let kieu = b.o("ngay").o("kieu").chu();
    can(
        [
            "am_co_dinh",
            "giao_thua",
            "hang_thang",
            "ngay_mat",
            "tu_chon",
            "tiet_khi",
        ]
        .contains(&kieu),
        "ngay.kieu lạ",
    );
    can(
        ["co_thu", "sach_in", "tuc_le"].contains(&b.o("tin_cay").chu()),
        "tin_cay lạ",
    );
    for n in b.o("nguon").cac_chu() {
        can(
            nguon.contains(n),
            &format!("nguồn {n} không có trong nguon.yaml"),
        );
    }
    let sach_in: HashSet<&str> = so
        .o("nguon")
        .ds()
        .iter()
        .filter(|n| n.o("loai").chu() == "sach_in")
        .map(|n| n.o("id").chu())
        .collect();
    let doc_duoc = b
        .o("nguon")
        .cac_chu()
        .iter()
        .filter(|n| !sach_in.contains(**n))
        .count();
    can(
        doc_duoc >= 2,
        "cần ít nhất 2 nguồn đọc được (không tính sach_in)",
    );
    let mien = b.o("sam_le").cac_khoa();
    can(
        mien.iter()
            .all(|m| ["chung", "nam", "bac", "trung"].contains(&&**m)),
        "sam_le chỉ có chung, nam, bac, trung",
    );
    // Mã nguồn trích trong lời ghi, ví dụ (vne_tao).
    let mut chu = Vec::new();
    moi_chu(b, &mut chu);
    let la_ma = |s: &&str| {
        s.contains('_')
            && !s.starts_with('_')
            && s.chars().all(|c| c.is_ascii_lowercase() || c == '_')
    };
    for m in chu
        .iter()
        .flat_map(|s| trong_ngoac(s, '(', ')'))
        .filter(la_ma)
    {
        can(
            nguon.contains(m),
            &format!("trích nguồn ({m}) không có trong nguon.yaml"),
        );
    }
    for bk in b.o("bai_khan").ds() {
        for k in trong_ngoac(bk.o("loi").chu(), '{', '}') {
            let dung = TU_DIEN.contains(&k)
                || TU_TINH.contains(&k)
                || (kieu == "giao_thua" && GIAO_THUA.contains(&k));
            can(
                dung,
                &format!(
                    "{}: chỗ trống {{{k}}} lạ hoặc chỉ dùng cho giao thừa",
                    bk.o("id").chu()
                ),
            );
        }
    }
    loi
}

// ---- Lục Nhâm ----

/// Bảng đủ mười hai tướng, mười hai thần. Phép tính và lá số trong sách do test của `khk-tam-thuc` kiểm.
fn kiem_luc_nham() -> Result<Vec<String>, Loi> {
    let mut loi = Vec::new();
    let tuong = tep("luc_nham/thien_tuong")?;
    let tuong = tuong.o("tuong").ds();
    let ten: String = tuong.iter().map(|t| t.o("chu").chu()).collect();
    if ten != "貴蛇雀合勾龍空虎常玄陰后"
        || tuong.iter().any(|t| t.o("cung").cac_khoa().concat() != CHI)
    {
        loi.push("luc_nham/thien_tuong: thiếu tướng hoặc thiếu cung".to_owned());
    }
    let than = tep("luc_nham/nguyet_tuong")?;
    let than = than.o("than").ds();
    let chi: HashSet<&str> = than.iter().map(|t| t.o("chi").chu()).collect();
    if than.len() != 12 || !CHI.chars().all(|c| chi.contains(&*c.to_string())) {
        loi.push("luc_nham/nguyet_tuong: phải đủ mười hai thần".to_owned());
    }
    Ok(loi)
}

// ---- Bản đồ khuôn mặt ----

/// Tuổi 1 đến 99 mỗi tuổi đúng một vùng, vùng nằm trong khung hình, bên và cung có thật, đủ mười hai cung.
fn kiem_khuon_mat(d: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let so = |v: &Value| v.as_i64().unwrap_or_default();
    let cung: HashSet<&str> = d.o("cung").ds().iter().map(|c| c.o("ma").chu()).collect();
    if cung.len() != 12 {
        loi.push(format!("khuon_mat: có {} cung, phải là 12", cung.len()));
    }
    let mut tuoi: Vec<i64> = Vec::new();
    for v in d.o("vung").ds() {
        let ten = v.o("vi").chu();
        tuoi.extend(so(v.o("tu"))..=so(v.o("den")));
        let cho: Vec<i64> = v.o("cho").ds().iter().map(so).collect();
        if !matches!(cho[..], [x, y] if (0..=400).contains(&x) && (0..=468).contains(&y)) {
            loi.push(format!("khuon_mat: {ten} nằm ngoài hình"));
        }
        if !["giua", "trai", "phai", "vanh"].contains(&v.o("ben").chu()) {
            loi.push(format!("khuon_mat: {ten} sai bên"));
        }
        if v.get("cung").is_some_and(|c| !cung.contains(c.chu())) {
            loi.push(format!("khuon_mat: {ten} trỏ tới cung không có"));
        }
    }
    tuoi.sort_unstable();
    if !tuoi.into_iter().eq(1..=99) {
        loi.push("khuon_mat: tuổi 1 đến 99 phải có đúng một vùng".to_owned());
    }
    loi
}

/// Dữ liệu trang Khoa học: đủ hướng, giờ, tháng, sao; mã nguồn và mã câu sách phải có thật.
fn kiem_khoa_hoc() -> Result<Vec<String>, Loi> {
    let [nang, nghien, phieu, thu] =
        ["nang_gio", "nghien_cuu", "phieu_nha", "thu_mu"].map(|t| tep(&format!("khoa_hoc/{t}")));
    let (nang, nghien, phieu) = (nang?, nghien?, phieu?);
    let mut loi = kiem_nang_gio(&nang);
    let nguon = cac_ma(nghien.o("nguon"), "id");
    let mut dung: Vec<&str> = nghien
        .o("mon")
        .ds()
        .iter()
        .flat_map(|m| m.o("nguon").ds().iter().map(Value::chu))
        .collect();
    dung.extend(
        nghien
            .o("hinh")
            .o("suc_khoe")
            .ds()
            .iter()
            .map(|x| x.o("nguon").chu()),
    );
    if phieu.o("muc").ds().len() != 12 {
        loi.push("khoa_hoc: phiếu xem nhà phải có 12 mục".to_owned());
    }
    for m in phieu.o("muc").ds() {
        let id = m.o("id").chu();
        dung.extend(m.get("nguon").map(Value::chu));
        let Some(sach) = m.get("sach") else { continue };
        let co = match sach.cac_chu()[..] {
            [t, ma] => doc_chu(&format!("{}/phong_thuy/{t}.yaml", duong::TRI_THUC))?
                .contains(&format!("id: {ma}")),
            _ => false,
        };
        if !co {
            loi.push(format!("khoa_hoc: mục {id} trỏ tới câu sách không có"));
        }
        if !["cung", "mot_phan", "trai"].contains(&m.o("hop").chu()) {
            loi.push(format!("khoa_hoc: mục {id} sai hop"));
        }
    }
    for ma in dung {
        if !nguon.contains(ma) {
            loi.push(format!("khoa_hoc: không có nguồn {ma}"));
        }
    }
    loi.extend(kiem_thu_mu(&thu?));
    Ok(loi)
}

fn kiem_nang_gio(d: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    for noi in d.o("noi").ds() {
        let ten = noi.o("ten").chu();
        let que: HashSet<&str> = cac_ma(noi.o("huong"), "que");
        if que.len() != 8
            || !que
                .iter()
                .all(|q| QUAI.contains(q) && d.o("cach_che").o(q).co())
        {
            loi.push(format!("khoa_hoc: {ten} thiếu hướng hoặc cách che"));
        }
        if noi.o("mat_troi").ds().len() != 14 {
            loi.push(format!("khoa_hoc: {ten} thiếu giờ mặt trời"));
        }
        for h in noi.o("huong").ds() {
            if h.o("nang_theo_gio").ds().len() != 14 || h.o("gio_theo_thang").ds().len() != 12 {
                loi.push(format!(
                    "khoa_hoc: {ten} {} thiếu giờ hoặc tháng",
                    h.o("phuong").chu()
                ));
            }
        }
    }
    loi
}

/// Mỗi câu thử mù có lời của đủ mười bốn chính tinh và ít nhất năm lời khác nhau.
fn kiem_thu_mu(d: &Value) -> Vec<String> {
    let sao: Vec<&str> = SAO_TU_VI.split_whitespace().take(14).collect();
    let mut loi = Vec::new();
    if d.o("cau").ds().len() != 12 {
        loi.push("khoa_hoc: thử mù phải có 12 câu".to_owned());
    }
    for c in d.o("cau").ds() {
        let id = c.o("id").chu();
        let l = c.o("loi");
        if let Some(s) = sao.iter().find(|s| !l.o(s).co()) {
            loi.push(format!("khoa_hoc: câu {id} thiếu lời của {s}"));
        }
        let khac: HashSet<&str> = sao.iter().map(|s| l.o(s).chu()).collect();
        if khac.len() < 5 {
            loi.push(format!("khoa_hoc: câu {id} có ít hơn 5 lời khác nhau"));
        }
    }
    loi
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chữ của một tệp tri thức, để sửa sai rồi đọc lại.
    fn chu_tep(ten: &str) -> String {
        doc_chu(&format!("{}/{ten}.yaml", duong::TRI_THUC)).unwrap()
    }

    #[test]
    fn khuon_mat_du_tuoi() {
        let chu = chu_tep("tuong_phap/khuon_mat");
        for (cu, moi, loi) in [
            ("tu: 99", "tu: 99", ""),
            ("tu: 28", "tu: 29", "đúng một vùng"),
            ("cung: menh", "cung: khong", "cung không có"),
            ("ben: giua,", "ben: x,", "sai bên"),
        ] {
            let ra = kiem_khuon_mat(&crate::yaml::from_str(&chu.replacen(cu, moi, 1)).unwrap());
            if loi.is_empty() {
                assert!(ra.is_empty(), "{ra:?}");
            } else {
                assert!(ra.join("\n").contains(loi), "{cu}: {ra:?}");
            }
        }
    }

    #[test]
    fn thu_mu_du_sao() {
        let chu = chu_tep("khoa_hoc/thu_mu");
        let d = |c: &str| crate::yaml::from_str(c).unwrap();
        assert_eq!(kiem_thu_mu(&d(&chu)), Vec::<String>::new());
        let sai = kiem_thu_mu(&d(&chu.replacen("      破軍:", "      khac:", 1)));
        assert!(sai.join("\n").contains("thiếu lời của 破軍"), "{sai:?}");
        let sai = kiem_nang_gio(&d(
            &chu_tep("khoa_hoc/nang_gio").replacen("que: 坎", "que: 離", 1)
        ));
        assert!(sai.join("\n").contains("thiếu hướng"), "{sai:?}");
    }

    #[test]
    fn kho_tri_thuc_hop_le() {
        assert_eq!(kiem().unwrap(), Vec::<String>::new());
    }

    /// Sửa sai từng chỗ thì phải có đúng lời báo của chỗ đó.
    #[test]
    fn bat_cho_sai() {
        let sua = |ten: &str, cu: &str, moi: &str| {
            let mut p = PhongThuy::doc().unwrap();
            for (t, v) in &mut p.tep {
                if t == ten {
                    let chu = chu_tep(&format!("phong_thuy/{ten}"));
                    assert!(chu.contains(cu), "{ten} không có {cu}");
                    *v = crate::yaml::from_str(&chu.replacen(cu, moi, 1)).unwrap();
                }
            }
            p.kiem().join("\n")
        };
        for (ten, cu, moi, loi) in [
            ("son24", "tam: 15", "tam: 16", "sai tâm"),
            ("bo_tri", "nhom: tay", "nhom: dong", "sai nhóm"),
            (
                "ngu_hanh",
                "quan_he: ty_hoa",
                "quan_he: sao_sinh_cung",
                "sai quan hệ",
            ),
            (
                "huyen_khong",
                "- id: van_20",
                "- id: van_x",
                "thiếu quy tắc van_20",
            ),
            ("thuoc_lo_ban", "tac: 28", "tac: 26", "không ra cung"),
            ("the_dat", "loai: cat,", "loai: x,", "sai nhóm, loại"),
        ] {
            assert!(
                sua(ten, cu, moi).contains(loi),
                "{ten}: {}",
                sua(ten, cu, moi)
            );
        }
    }

    #[test]
    fn bat_the_sai() {
        let d = crate::yaml::from_str(
            "cards: [{id: a, mon: tu_vi, keys: [甲], source_id: x, quote: 甲乙}, {id: a, mon: khac}]",
        )
        .unwrap();
        let loi = kiem_the(&d, &Value::Null).join("\n");
        for can in [
            "trùng mã",
            "thiếu page",
            "source_id",
            "khóa 甲",
            "câu trọn vẹn",
            "mon lạ",
            "chưa có thẻ nào cho 紫微",
        ] {
            assert!(loi.contains(can), "{can}: {loi}");
        }
    }

    #[test]
    fn bat_bai_khan_sai() {
        let nguon = tep("van_khan/nguon").unwrap();
        let b = crate::yaml::from_str(
            "{id: khac, ngay: {kieu: hang_thang}, nguon: [vnpt], khi_cung: 'x (vne_khong_co)', bai_khan: [{id: b, loi: '{nam_cu} {la}'}]}",
        )
        .unwrap();
        let loi = kiem_bai(&nguon, "bai", &b).join("\n");
        for can in [
            "trùng tên tệp",
            "thiếu ten",
            "ít nhất 2 nguồn",
            "(vne_khong_co)",
            "{nam_cu}",
            "{la}",
        ] {
            assert!(loi.contains(can), "{can}: {loi}");
        }
    }
}
