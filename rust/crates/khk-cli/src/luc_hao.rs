//! `khk luc-hao`: cùng hợp đồng với `skills/khk-luc-hao/scripts/luc_hao_cli.py`.

use std::fmt::Write as _;

use khk_dich::{
    BRANCHES, Hanh, Hao, LucThan, Que, branch_han, branch_hanh, branch_index, branch_vi, clash,
    combine, element_relation, hexagram, kin, label_vi, que_thuan, signal_vi, six_spirits,
    spirit_han, spirit_vi, temporal, useful_route,
};
use khk_lich::thoi_gian::Moc;
use serde_json::{Map, Value, json};

use crate::dich_chung::{
    LoiDich, chay_tho, chu, chu_loi, dem_phai, dong_ghi_chu, ds_chu, dung, hanh_vi, str_py,
    strip_py, tinh_tu_tru,
};
use crate::py;

const SCHEMA: &str = "KHK_LUC_HAO_CLI_V1";
const NAJIA_NOTE: &str = "NAJIA_EDITORIAL_LAYER: ghi chú nguồn, không phải lỗi. Bảng nạp giáp KHK dùng do người chép Wikisource thêm vào đầu sách, đã so với 八卦各宮全圖 và khớp cả 64 quẻ (trừ 5 chỗ chép lỗi), và được 10 sách cổ xác nhận: 御定星厯考原, 欽定協紀辨方書, 易學啟蒙通釋, 易通變, 增刪卜易, 遁甲演義, 靈城精義, 天原發微, 催官篇, 三命通會. Riêng địa chi của hào hai, hào ba chỉ 增刪卜易 nêu trực tiếp";

/// (vạch, hào động) của một giá trị hào; khóa đã `strip().lower()`.
fn gia_tri_hao(k: &str) -> Option<(u8, bool)> {
    Some(match k {
        "6" | "老陰" | "ㄨ" | "x" => (0, true),
        "7" | "少陽" | "⚊" => (1, false),
        "8" | "少陰" | "⚋" => (0, false),
        "9" | "老陽" | "○" | "o" => (1, true),
        _ => return None,
    })
}

fn rel_vi(r: &str) -> &'static str {
    match r {
        "SAME" => "cùng hành với hào",
        "B_GENERATES_A" => "sinh cho hào",
        "A_GENERATES_B" => "được hào sinh (hào bị hao)",
        "B_CONTROLS_A" => "khắc hào",
        _ => "bị hào khắc",
    }
}

fn parse_lines(raw: &Map<String, Value>) -> Result<([u8; 6], Vec<u8>), LoiDich> {
    let Some(Value::Array(ds)) = raw
        .get("lines")
        .filter(|v| v.as_array().is_some_and(|a| a.len() == 6))
    else {
        return Err(LoiDich::dich(
            "LINES_REQUIRED",
            "lines cần đúng 6 hào, từ hào sơ (dưới) lên hào thượng",
            &[
                "Anh/chị gieo được 6 hào nào, kể từ hào dưới cùng lên? Mỗi hào là lão dương, thiếu dương, \
               thiếu âm hay lão âm (hoặc 9/7/8/6)?",
            ],
        ));
    };
    let mut bits = [0u8; 6];
    let mut moving = Vec::new();
    for (i, v) in ds.iter().enumerate() {
        let s = str_py(v);
        let t = strip_py(&s);
        let Some((b, mv)) = gia_tri_hao(&t.to_lowercase()).or_else(|| gia_tri_hao(t)) else {
            let n = i + 1;
            return Err(LoiDich::dich(
                "LINE_VALUE_INVALID",
                format!("hào {n}: '{s}' không hợp lệ (6/7/8/9, 老陽/少陽/少陰/老陰, ○/⚊/⚋/ㄨ)"),
                &[&format!(
                    "Hào {n} là lão dương, thiếu dương, thiếu âm hay lão âm?"
                )],
            ));
        };
        bits[i] = b;
        if mv {
            moving.push(u8::try_from(i + 1).expect("hào 1..=6"));
        }
    }
    Ok((bits, moving))
}

/// Nguyệt kiến, nhật thần và phần JSON của `time` trước khi thêm tuần không, lục thần.
struct NguCanh {
    month_branch: usize,
    day_branch: usize,
    day_index60: usize,
    khai_tay: bool,
    json: Map<String, Value>,
}

fn time_context(raw: &Map<String, Value>) -> Result<NguCanh, LoiDich> {
    if dung(raw.get("month_branch")) || dung(raw.get("day_ganzhi")) {
        let mb = raw.get("month_branch").map_or(String::new(), str_py);
        let dg = raw.get("day_ganzhi").map_or(String::new(), str_py);
        let idx = (0..60usize)
            .find(|i| format!("{}{}", khk_dich::stem_han(i % 10), branch_han(i % 12)) == dg);
        // `mb not in BRANCHES` là phép thử chuỗi con.
        let Some(idx) = idx.filter(|_| BRANCHES.contains(mb.as_str())) else {
            return Err(LoiDich::dich(
                "TIME_CONTEXT_INVALID",
                "month_branch là 1 địa chi, day_ganzhi là can chi ngày hợp lệ (vd 乙卯)",
                &[],
            ));
        };
        // Chuỗi rỗng hay nhiều chi qua được phép thử trên rồi sập ở `BRANCH_ELEMENT[mb]`.
        let Some(m) = branch_index(&mb) else {
            return Err(LoiDich::Sap("KeyError month_branch".into()));
        };
        let json = json!({"source": "USER_DECLARED", "month_branch": mb, "day_ganzhi": dg, "day_index60": idx});
        let Value::Object(json) = json else {
            unreachable!("json! object literal")
        };
        return Ok(NguCanh {
            month_branch: m,
            day_branch: idx % 12,
            day_index60: idx,
            khai_tay: true,
            json,
        });
    }
    let ct = raw.get("cast_time");
    if !dung(ct) {
        return Err(LoiDich::dich(
            "CAST_TIME_REQUIRED",
            "cần thời điểm gieo quẻ để lấy nguyệt kiến và nhật thần",
            &["Anh/chị gieo quẻ lúc nào (ngày giờ dương lịch, giờ đồng hồ nơi gieo)?"],
        ));
    }
    let loi_gio = || {
        LoiDich::dich(
            "CAST_TIME_INVALID",
            "cast_time phải dạng YYYY-MM-DD HH:MM",
            &[],
        )
    };
    let n = py::strptime_ngay_gio(&str_py(ct.unwrap_or(&Value::Null))).ok_or_else(loi_gio)?;
    let local = Moc::tu_ngay_gio(n.nam, n.thang, n.ngay, n.gio, n.phut, 0).ok_or_else(loi_gio)?;
    let td = tinh_tu_tru(
        raw,
        local,
        "Gieo từ 23:00 tới 23:59: tính sang ngày hôm sau (next_day) hay giữ ngày cũ (same_day)?",
        "Gieo ở múi giờ nào (UTC+7, UTC+8…)?",
    )?;
    let fp = &td.tu_tru;
    let p = &fp.pillars;
    let json = json!({
        "source": "KHK_LICH", "cast_time": fp.input.local, "utc_offset": td.utc_offset,
        "year_ganzhi": p.year.han, "month_ganzhi": p.month.han, "month_branch": p.month.branch,
        "day_ganzhi": p.day.han, "day_index60": p.day.index60, "hour_ganzhi": p.hour.han,
        "jie_previous": fp.jie.previous.han,
    });
    let Value::Object(json) = json else {
        unreachable!("json! object literal")
    };
    Ok(NguCanh {
        month_branch: branch_index(p.month.branch).expect("trụ tháng có chi hợp lệ"),
        day_branch: p.day.index60 % 12,
        day_index60: p.day.index60,
        khai_tay: false,
        json,
    })
}

/// 旬空: hai chi không có trong tuần của ngày.
fn xunkong(day_index60: usize) -> [usize; 2] {
    let head = day_index60 - day_index60 % 10;
    [(head + 10) % 12, (head + 11) % 12]
}

fn line_context(branch: usize, hanh: Hanh, mb: usize, db: usize, void: [usize; 2]) -> Value {
    let sig = temporal(branch, mb, db);
    json!({
        "signals": sig,
        "signals_vi": sig.iter().map(|s| signal_vi(s)).collect::<Vec<_>>(),
        "month_relation": element_relation(hanh, branch_hanh(mb)),
        "day_relation": element_relation(hanh, branch_hanh(db)),
        "month_combine": combine(branch) == mb,
        "day_combine": combine(branch) == db,
        "xunkong": void.contains(&branch),
    })
}

fn change_relation(orig: &Hao, changed: &Hao) -> Value {
    let r = element_relation(orig.hanh, changed.hanh);
    let mut tags = Vec::new();
    if r == "B_GENERATES_A" {
        tags.push("回頭生");
    }
    if r == "B_CONTROLS_A" {
        tags.push("回頭克");
    }
    if clash(orig.branch) == changed.branch {
        tags.push("回頭沖");
    }
    if combine(orig.branch) == changed.branch {
        tags.push("化合");
    }
    json!({"relation": r, "relation_vi": rel_vi(r), "tags": tags, "scope": "SAME_POSITION_ONLY"})
}

/// 卦身 (quái thân) theo 火珠林 六亲根源.
fn quai_than(main: &Que) -> Value {
    let w = usize::from(main.world_line);
    let yang = main.lines[w - 1].yang;
    let branch = ((if yang { 0 } else { 6 }) + w - 1) % 12;
    let at: Vec<u8> = main
        .lines
        .iter()
        .filter(|l| l.branch == branch)
        .map(|l| l.line)
        .collect();
    json!({
        "branch": branch_han(branch), "branch_vi": branch_vi(branch), "world_line_yang": yang, "lines": at,
        "source": {"source_id": "huozhulin", "section": "六亲根源", "text": "阳世则从子月起，阴世还当午月生，此即卦身也"},
        "variant": {"source_id": "zengshan_buyi", "text": "野鶴曰卦身亦不驗﹐亦用世爻",
                    "vi": "Tăng San Bốc Dịch nói quái thân không nghiệm, chỉ dùng hào Thế"},
        "also_used_by": ["易林補遺 (gọi là 月卦, 「凡卦身之身，用之爲重」)", "黄金策 (「世與卦身，以和為貴」)"],
        "doi_chieu": "lh_quai_than",
    })
}

enum DungThan {
    Kin(LucThan),
    The,
}

impl DungThan {
    fn han(&self) -> &'static str {
        match self {
            Self::Kin(k) => k.han(),
            Self::The => "世",
        }
    }
}

fn alias_dung_than(k: &str) -> Option<DungThan> {
    Some(match k {
        "父母" | "phụ mẫu" => DungThan::Kin(LucThan::PhuMau),
        "兄弟" | "huynh đệ" => DungThan::Kin(LucThan::HuynhDe),
        "官鬼" | "quan quỷ" => DungThan::Kin(LucThan::QuanQuy),
        "妻財" | "thê tài" => DungThan::Kin(LucThan::TheTai),
        "子孫" | "tử tôn" => DungThan::Kin(LucThan::TuTon),
        "世" | "thế" => DungThan::The,
        _ => return None,
    })
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => unreachable!("json! object literal"),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "một hàm dựng kết quả như `build` của bản Python"
)]
fn build(raw: &Map<String, Value>) -> Result<Value, LoiDich> {
    let question = raw.get("question").map_or(String::new(), str_py);
    let question = strip_py(&question);
    if question.is_empty() {
        return Err(LoiDich::dich(
            "QUESTION_REQUIRED",
            "cần câu hỏi cụ thể; một quẻ chỉ cho một việc",
            &["Anh/chị muốn hỏi việc gì? Mỗi quẻ chỉ hỏi một việc, nói càng cụ thể càng tốt."],
        ));
    }
    let (bits, moving) = parse_lines(raw)?;
    let tc = time_context(raw)?;
    let (mb, db) = (tc.month_branch, tc.day_branch);
    let void = xunkong(tc.day_index60);
    let spirits = six_spirits(tc.day_index60 % 10);

    let main = hexagram(bits);
    let pal_el = main.cung().hanh;
    let mut main_json = main.json();
    if let Some(Value::Array(ls)) = main_json.get_mut("lines") {
        for ((l, ln), &sp) in ls.iter_mut().zip(&main.lines).zip(&spirits) {
            let Value::Object(m) = l else { continue };
            m.insert("moving".into(), json!(moving.contains(&ln.line)));
            m.insert("spirit".into(), json!(spirit_han(sp)));
            m.insert("spirit_vi".into(), json!(spirit_vi(sp)));
            m.insert(
                "time".into(),
                line_context(ln.branch, ln.hanh, mb, db, void),
            );
        }
    }

    let mut changed_json = Value::Null;
    if !moving.is_empty() {
        let mut cb = bits;
        for &i in &moving {
            cb[usize::from(i) - 1] = 1 - cb[usize::from(i) - 1];
        }
        let changed = hexagram(cb);
        // Lục thân của quẻ biến tính theo hành cung quẻ chủ.
        let ch_lines: Vec<(LucThan, String)> = changed
            .lines
            .iter()
            .map(|l| {
                let k = kin(pal_el, l.hanh);
                (k, label_vi(k, l.branch, l.hanh))
            })
            .collect();
        let mut cj = changed.json();
        if let Some(Value::Array(ls)) = cj.get_mut("lines") {
            for (l, (k, lb)) in ls.iter_mut().zip(&ch_lines) {
                if let Value::Object(m) = l {
                    m.insert("kin".into(), json!(k.han()));
                    m.insert("kin_vi".into(), json!(k.vi()));
                    m.insert("label_vi".into(), json!(lb));
                }
            }
        }
        if let Some(Value::Array(ls)) = main_json.get_mut("lines") {
            for &i in &moving {
                let i = usize::from(i) - 1;
                let (o, c) = (&main.lines[i], &changed.lines[i]);
                let (ck, clabel) = &ch_lines[i];
                let mut rel = obj(change_relation(o, c));
                let mut ct = obj(json!({
                    "branch": branch_han(c.branch), "element": c.hanh.ma(), "kin": ck.han(), "label_vi": clabel,
                }));
                ct.append(&mut rel);
                ct.insert("time".into(), line_context(c.branch, c.hanh, mb, db, void));
                if let Value::Object(m) = &mut ls[i] {
                    m.insert("changes_to".into(), Value::Object(ct));
                }
            }
        }
        changed_json = Value::Object(cj);
    }

    // Dụng thần
    let mut dung_than: Option<DungThan> = None;
    let mut nguon: Option<&str> = None;
    let u = strip_py(&raw.get("useful").map_or(String::new(), str_py)).to_lowercase();
    if !u.is_empty() {
        let goc = raw.get("useful").map_or(String::new(), str_py);
        dung_than = alias_dung_than(&u).or_else(|| alias_dung_than(strip_py(&goc)));
        if dung_than.is_none() {
            return Err(LoiDich::dich(
                "USEFUL_INVALID",
                "useful là 父母/兄弟/官鬼/妻財/子孫 hoặc 世",
                &[],
            ));
        }
        nguon = Some("USER_DECLARED");
    } else if dung(raw.get("question_category")) {
        let cat = str_py(raw.get("question_category").unwrap_or(&Value::Null));
        let Some(k) = useful_route(&cat) else {
            return Err(LoiDich::dich(
                "USEFUL_CATEGORY_UNKNOWN",
                "question_category không có trong bảng 用神章 của engine",
                &[
                    "Việc anh/chị hỏi thuộc loại nào: cha mẹ/giấy tờ/nhà, công danh/chồng, anh em/bạn, \
                   tiền bạc/vợ, con cái/thuốc? Hay hỏi cho chính mình (lấy hào Thế)?",
                ],
            ));
        };
        dung_than = Some(DungThan::Kin(k));
        nguon = Some("ENGINE_ZENSHAN_BUYI_USEFUL_GOD_V1");
    }

    let mut useful_block =
        obj(json!({"kin": dung_than.as_ref().map(DungThan::han), "source": nguon}));
    let mut warnings: Vec<String> = Vec::new();
    match &dung_than {
        Some(DungThan::The) => {
            useful_block.insert("lines".into(), json!([main.world_line]));
        }
        Some(DungThan::Kin(k)) => {
            let present: Vec<u8> = main
                .lines
                .iter()
                .filter(|l| l.kin == *k)
                .map(|l| l.line)
                .collect();
            useful_block.insert("lines".into(), json!(present));
            if present.len() > 1 {
                warnings.push(
                    "USEFUL_MULTIPLE: dụng thần có ở nhiều hào; 增刪卜易 có phép chọn (hào động, hào trì Thế, \
                     hào không vong…) nhưng KHK không tự chọn"
                        .into(),
                );
            }
            if present.is_empty() {
                let pure = que_thuan(main.palace);
                let fs = match pure.lines.iter().find(|l| l.kin == *k) {
                    None => {
                        json!({"state": "NOT_FOUND_IN_PALACE_PURE", "profile": khk_dich::PROFILE_MAIN})
                    }
                    Some(h) => {
                        let f = &main.lines[usize::from(h.line) - 1];
                        let (h_el, f_el) = (branch_hanh(h.branch), branch_hanh(f.branch));
                        json!({
                            "state": "HIDDEN_SPIRIT_LOCATED", "profile": khk_dich::PROFILE_MAIN,
                            "hidden": {"line": h.line, "kin": h.kin.han(), "branch": branch_han(h.branch),
                                       "element": h.hanh.ma()},
                            "flying": {"line": f.line, "kin": f.kin.han(), "branch": branch_han(f.branch)},
                            "line": h.line,
                            "hidden_label_vi": label_vi(*k, h.branch, h_el),
                            "flying_to_hidden": rel_vi(element_relation(h_el, f_el)),
                            "hidden_time": line_context(h.branch, h_el, mb, db, void),
                        })
                    }
                };
                useful_block.insert("fushen".into(), fs);
            }
        }
        None => warnings.push(
            "USEFUL_NOT_CHOSEN: chưa chọn dụng thần; muốn luận quẻ thì cần hỏi lại người gieo"
                .into(),
        ),
    }
    warnings.push(NAJIA_NOTE.into());
    if tc.khai_tay {
        warnings.push(
            "TIME_CONTEXT_USER_DECLARED: nguyệt kiến và nhật thần do người gieo tự khai, KHK không tính từ lịch"
                .into(),
        );
    }

    let mut time = tc.json;
    time.insert(
        "xunkong".into(),
        json!(void.iter().map(|&b| branch_han(b)).collect::<Vec<_>>()),
    );
    time.insert(
        "xunkong_vi".into(),
        json!(void.iter().map(|&b| branch_vi(b)).collect::<Vec<_>>()),
    );
    time.insert(
        "six_spirits_bottom_to_top".into(),
        json!(spirits.iter().map(|&s| spirit_han(s)).collect::<Vec<_>>()),
    );

    Ok(json!({
        "ok": true, "schema": SCHEMA, "question": question,
        "time": time, "main": main_json, "changed": changed_json, "moving_lines": moving,
        "useful": useful_block, "quai_than": quai_than(&main),
        "ruleset": {"source_id": "zengshan_buyi", "palace_rule": "安世應要領 (増刪卜易, Wikisource)",
                    "names": "増刪卜易/3/八卦各宮全圖", "month": "nguyệt kiến theo tiết (節)",
                    "changed_kin": "lục thân quẻ biến theo hành cung quẻ chủ",
                    "change_scope": "變爻生克沖合本位動爻，不及他爻"},
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "auto_verdict": false, "predictive_claim": false,
                       "empirical_claim": false,
                       "auto_useful_god": nguon == Some("ENGINE_ZENSHAN_BUYI_USEFUL_GOD_V1")},
        "warnings": warnings,
    }))
}

/// Chạy một yêu cầu (`--input`, `--jsonl`).
pub(crate) fn run_tho(dau_vao: Result<&str, String>) -> Value {
    chay_tho(SCHEMA, dau_vao, build)
}

/// `TAG_VI` của Python: nhãn hào biến kèm lời Việt.
fn tag_vi(t: &str) -> String {
    match t {
        "回頭生" => "回頭生, quay lại sinh hào".into(),
        "回頭克" => "回頭克, quay lại khắc hào".into(),
        "回頭沖" => "回頭沖, quay lại xung hào".into(),
        "化合" => "化合, hóa ra hợp với hào".into(),
        x => x.into(),
    }
}

/// Phần đầu bản chữ: câu hỏi, ngày tháng, quẻ chủ và quẻ biến.
fn dau_chu(r: &Value) -> String {
    let (main, doi, tg) = (&r["main"], &r["changed"], &r["time"]);
    let mut head = format!(
        "Hỏi: {}\nNgày {}, tháng {} (nguyệt kiến); tuần không {}\nQuẻ chủ: {} ({}), cung {} {}",
        chu(&r["question"]),
        chu(&tg["day_ganzhi"]),
        chu(&tg["month_branch"]),
        ds_chu(&tg["xunkong"]).concat(),
        chu(&main["name"]),
        chu(&main["name_vi"]),
        chu(&main["palace"]),
        chu(&main["stage_han"]),
    );
    if dung(Some(doi)) {
        let _ = write!(
            head,
            " → quẻ biến: {} ({}), cung {} {}",
            chu(&doi["name"]),
            chu(&doi["name_vi"]),
            chu(&doi["palace"]),
            chu(&doi["stage_han"]),
        );
    } else {
        head.push_str(" (tĩnh)");
    }
    head.push('\n');
    head
}

/// Phần đổi của hào động: `→ nhãn (nhãn biến hoặc quan hệ)`.
fn doi_chu(ct: &Value) -> String {
    if !dung(Some(ct)) {
        return String::new();
    }
    let tags: Vec<String> = ds_chu(&ct["tags"]).iter().map(|x| tag_vi(x)).collect();
    let nhan = if tags.is_empty() {
        chu(&ct["relation_vi"])
    } else {
        tags.join(", ")
    };
    format!(" → {} ({nhan})", chu(&ct["label_vi"]))
}

/// Một dòng hào của quẻ chủ.
fn dong_hao(hao: &Value) -> String {
    let duong = dung(hao.get("yang"));
    let mark = match (dung(hao.get("moving")), duong) {
        (true, true) => "○",
        (true, false) => "ㄨ",
        (false, true) => "⚊",
        (false, false) => "⚋",
    };
    let tag = if dung(hao.get("shi")) {
        "Thế"
    } else if dung(hao.get("ying")) {
        "Ứng"
    } else {
        ""
    };
    let mut extra = ds_chu(&hao["time"]["signals_vi"]);
    if dung(hao["time"].get("xunkong")) {
        extra.push("tuần không".into());
    }
    let mut ket = format!(
        "{} {} {}{}{} {mark} {}{}",
        chu(&hao["line"]),
        dem_phai(&chu(&hao["spirit_vi"]), 10),
        chu(&hao["kin"]),
        chu(&hao["branch"]),
        hanh_vi(&chu(&hao["element"])),
        dem_phai(tag, 3),
        doi_chu(&hao["changes_to"]),
    );
    if !extra.is_empty() {
        let _ = write!(ket, "  [{}]", extra.join(", "));
    }
    ket
}

/// Bản chữ của kết quả (`render_text` của `luc_hao_cli.py`), không kể dòng xuống cuối do `print`.
pub(crate) fn ve_chu(r: &Value) -> String {
    if !dung(r.get("ok")) {
        return chu_loi(r);
    }
    let rows: Vec<String> = r["main"]["lines"]
        .as_array()
        .map_or_else(Vec::new, |a| a.iter().rev().map(dong_hao).collect());
    let q = &r["quai_than"];
    let vi_tri = if dung(q.get("lines")) {
        format!("ở hào {}", ds_chu(&q["lines"]).join(", "))
    } else {
        "không hiện trên quẻ".into()
    };
    format!(
        "{}{}\nQuái thân (theo Hỏa Châu Lâm): {} {}, {vi_tri}. Dịch Lâm Bổ Di và Hoàng Kim Sách cũng dùng; Tăng San Bốc Dịch cho là không nghiệm, chỉ dùng hào Thế.\n{}",
        dau_chu(r),
        rows.join("\n"),
        chu(&q["branch"]),
        chu(&q["branch_vi"]),
        dong_ghi_chu(r),
    )
}

#[cfg(test)]
mod tests {
    use super::run_tho;

    #[test]
    fn que_mau() {
        let v = run_tho(Ok(
            r#"{"question":"Hỏi việc","cast_time":"2026-11-22 09:30","lines":[7,8,9,7,6,8],"useful":"妻財"}"#,
        ));
        assert_eq!(v["ok"], true);
        assert_eq!(v["moving_lines"], serde_json::json!([3, 5]));
        let v = run_tho(Ok("[]"));
        assert_eq!(v["error"]["code"], "INVALID_INPUT");
    }
}
