//! Lập lá số và dựng JSON đầu ra, theo `build()` của `tuvi_cli.py`.

use khk_lich::am_lich::{self, AmLichError, LunarDate};
use khk_lich::thoi_gian::so_ngay_trong_thang;
use serde_json::{Map, Value, json};

use crate::can_chi::{CAN, CAN_VI, CHI, CHI_VI, dich, du};
use crate::do_sang::{self, do_sang};
use crate::dong_co::{self as dc, CHINH_TINH, TEN_CUNG, TU_HOA};
use crate::sao_phu::{self, ThongTin};
use crate::ten::{
    CUNG_VI, HOA_VI, TRANG_SINH_VI, cuc_vi, di_ban_khoi_viet, di_ban_tu_hoa, hanh_vi, luu_y_vi,
    sao_vi,
};
use crate::{
    DauVao, ENGINE_MODULES, ENGINE_RUN, GioTyMuon, GioiTinh, LoaiLich, Loi, LoiTuVi, RELEASE,
    SCHEMA,
};

const HOI_NGOAI_PHAM_VI: &str = "Năm sinh nằm ngoài phạm vi lịch đã kiểm chứng. Anh/chị có lá số hoặc ngày âm lịch \
                                 đã được xác nhận từ nguồn khác không?";
const HOI_NGAY_AM_SAI: &str = "Ngày âm lịch này không tồn tại (hoặc năm đó không có tháng nhuận đó). Anh/chị kiểm tra lại giúp em?";

/// Tuổi mụ lớn nhất nhận ở năm xem: người sinh 1900 xem năm 2100. Quá mức này là gõ nhầm năm.
const TUOI_TOI_DA: i128 = 201;

/// Đặt một cặp sao theo profile thứ cấp: (đối tượng JSON, profile, hai sao và ô, lưu ý engine).
type DatSao<'a> = (
    &'a mut Value,
    &'static str,
    [(&'static str, usize); 2],
    &'static str,
);

/// Lịch đã giải (`resolve_calendar`).
struct LichDaGiai {
    /// Ngày dương dùng để tính (năm, tháng, ngày); `None` khi chở ngày âm chưa kiểm.
    duong: Option<(i64, i64, i64)>,
    am: LunarDate,
    /// Profile âm lịch đã dùng để đổi ngày.
    profile: &'static str,
    sang_ngay: bool,
}

fn loi_lich(e: AmLichError) -> Loi {
    match e {
        AmLichError::NgoaiPhamVi(m) => {
            Loi::new("CALENDAR_HISTORICAL_BLOCKED", m, &[HOI_NGOAI_PHAM_VI])
        }
        AmLichError::KhongTonTai(m) => Loi::new("INVALID_LUNAR_DATE", m, &[HOI_NGAY_AM_SAI]),
    }
}

fn giai_lich(n: &DauVao) -> Result<LichDaGiai, Loi> {
    let ngoai = !(am_lich::PRE1968_MIN_YEAR..=am_lich::MAX_YEAR).contains(&n.nam);
    let sang = n.gio_ty_muon == Some(GioTyMuon::SangHomSau);
    if n.lich == LoaiLich::Am && ngoai {
        if sang {
            return Err(Loi::new(
                "CALENDAR_HISTORICAL_BLOCKED",
                "sinh sau 23 giờ tính sang hôm sau cần cộng ngày, mà năm này nằm ngoài phạm vi lịch đã kiểm chứng",
                &[
                    "Ngoài phạm vi lịch kiểm chứng em không tự cộng ngày được. Anh/chị cho em ngày âm lịch \
                   đã tính sẵn sau khi sang ngày (hoặc chọn giữ ngày cũ)?",
                ],
            ));
        }
        if !(1..=12).contains(&n.thang) || !(1..=30).contains(&n.ngay) {
            return Err(Loi::new(
                "INVALID_LUNAR_DATE",
                "tháng âm lịch phải từ 1 đến 12, ngày từ 1 đến 30",
                &[],
            ));
        }
        return Ok(LichDaGiai {
            duong: None,
            am: LunarDate {
                year: n.nam,
                month: n.thang,
                day: n.ngay,
                is_leap: n.thang_nhuan,
            },
            profile: am_lich::PROFILE_ID,
            sang_ngay: false,
        });
    }
    let (mut sd, mut sm, mut sy) = match n.lich {
        LoaiLich::Duong => (n.ngay, n.thang, n.nam),
        LoaiLich::Am => am_lich::lunar_to_solar_1900(LunarDate {
            year: n.nam,
            month: n.thang,
            day: n.ngay,
            is_leap: n.thang_nhuan,
        })
        .map_err(loi_lich)?,
    };
    if sang {
        (sd, sm, sy) = am_lich::add_days(sd, sm, sy, 1);
    }
    let (am, profile) = am_lich::solar_to_lunar_1900(sd, sm, sy).map_err(loi_lich)?;
    Ok(LichDaGiai {
        duong: Some((sy, sm, sd)),
        am,
        profile,
        sang_ngay: sang,
    })
}

/// Ngày dân sự `YYYY-MM-DD` mà engine đọc bằng `datetime.fromisoformat` có thật không.
fn ngay_dan_su_hop_le(nam: i64, thang: i64, ngay: i64) -> bool {
    let (Ok(y), Ok(m)) = (i32::try_from(nam), u32::try_from(thang)) else {
        return false;
    };
    (1..=9999).contains(&y)
        && (1..=12).contains(&m)
        && ngay >= 1
        && ngay <= i64::from(so_ngay_trong_thang(y, m))
}

fn can_chi_vi(can: usize, chi: usize) -> String {
    format!("{} {}", CAN_VI[can], CHI_VI[chi])
}

fn sao_json(han: &str, chi: usize, hoa: &[&str; 4], profile: Option<&str>) -> Value {
    let mut o = Map::new();
    o.insert("han".into(), json!(han));
    o.insert("vi".into(), json!(sao_vi(han)));
    if let Some(k) = hoa.iter().position(|s| *s == han) {
        o.insert("sihua".into(), json!(HOA_VI[k]));
    }
    if let Some(d) = do_sang(han, chi) {
        o.insert(
            "brightness".into(),
            json!({"han": d.han, "vi": d.vi, "rank": d.rank}),
        );
    }
    if let Some(p) = profile {
        o.insert("profile".into(), json!(p));
    }
    Value::Object(o)
}

fn i(v: usize) -> i64 {
    i64::try_from(v).expect("chỉ số nhỏ")
}

/// Lá số của một đầu vào đã chuẩn hóa; kết quả là JSON giống bản Python (có `"ok": true`).
///
/// # Errors
/// [`LoiTuVi::CoMa`] khi lịch ngoài phạm vi, ngày âm không có, năm xem trước năm sinh hoặc quá
/// xa năm sinh; [`LoiTuVi::Sap`] ở các ca bản Python sập.
#[expect(
    clippy::too_many_lines,
    reason = "giữ một mạch như build() của bản Python để dễ đối chiếu thứ tự lưu ý"
)]
pub fn lap_la_so(n: &DauVao) -> Result<Value, LoiTuVi> {
    let lich = giai_lich(n)?;
    let am = lich.am;
    let chua_kiem = lich.duong.is_none();
    let truoc_1968 = lich.profile == am_lich::PRE1968_PROFILE_ID;
    if chua_kiem && !ngay_dan_su_hop_le(n.nam, n.thang, n.ngay) {
        return Err(LoiTuVi::Sap("civil_datetime must be ISO-8601".to_owned()));
    }
    if n.sai_so_phut < 0 {
        return Err(LoiTuVi::Sap("uncertainty_minutes must be >= 0".to_owned()));
    }
    let (sy, sm, sd) = lich.duong.unwrap_or((n.nam, n.thang, n.ngay));
    let gio = du(i128::from(n.gio) + 1, 24) / 2 % 12;
    let gt = n.gioi_tinh;
    let can_nam = du(i128::from(am.year) - 4, 10);
    let chi_nam = du(i128::from(am.year) - 4, 12);

    // ---- natal_chart_engine.build_natal_chart
    let mut canh_bao: Vec<String> = Vec::new();
    let mut w = |s: &str| canh_bao.push(s.to_owned());
    if n.sai_so_phut != 0 {
        w("birth-time uncertainty requires sensitivity analysis across affected double-hours");
    }
    let (menh, than) = dc::menh_than(am, gio);
    let cung = dc::muoi_hai_cung(menh);
    let can_menh = dc::can_cung(can_nam, menh);
    let hanh = dc::nap_am(can_menh, menh);
    let cuc = dc::so_cuc(hanh);
    let tv = dc::tu_vi(cuc, am.day);
    let ct = dc::chinh_tinh(tv);
    w("rule reproduced from digital transcription; physical scan not yet collated");
    w("palace direction follows transcription phrase 男女俱從逆轉");
    w("Nayin table reproduced from transmitted Quanshu transcription");
    w("digital-transcription reconstruction; physical scan not yet collated");
    if cuc == 3 {
        w(
            "木三局 table contains a known raw-transcription defect; executable row uses cross-checked reconstruction",
        );
    }
    w("relative offsets reproduce the Quanshu 安南北斗諸星訣 digital transcription");
    let phu = dc::phu_tinh(can_nam, chi_nam, (!am.is_leap).then_some(am.month), gio);
    let (aux_status, aux_profile, aux_unresolved) = if am.is_leap {
        w(
            "leap month: month-dependent auxiliary stars left unresolved; 身命 following-month rule is not generalized",
        );
        (
            "PARTIAL_BLOCKED_LEAP_MONTH_AUX_PROFILE",
            "PARTIAL_AUX+QUANSHU_WIKISOURCE_CURRENT",
            json!(["左輔右弼", "天刑天姚"]),
        )
    } else {
        w("digital transcription; physical scan not yet collated");
        (
            "RESOLVED",
            "QUANSHU_WIKISOURCE_TRANSCRIPTION_AUX_V1+QUANSHU_WIKISOURCE_CURRENT",
            json!([]),
        )
    };
    let hoa = TU_HOA[can_nam];
    let trang_sinh = dc::trang_sinh(cuc, gt);

    let mut phu_theo_chi: [Vec<(&str, Option<&str>)>; 12] = Default::default();
    for (ten, b) in &phu {
        phu_theo_chi[*b].push((ten, None));
    }

    // ---- Khôi Việt, Hỏa Linh (Run6404)
    let (kv1, kv2) = dc::khoi_viet(can_nam);
    let (hl1, hl2) = dc::hoa_linh(chi_nam);
    let mut khoi_viet = json!({"unordered_pair": [CHI[kv1], CHI[kv2]], "profile": "QUANSHU_WIKISOURCE_KUIYUE_PAIR_V1",
                               "status": "PARTIAL_PAIR_ONLY_PRIMARY", "placed": false});
    let mut hoa_linh = json!({"unordered_start_pair": [CHI[hl1], CHI[hl2]],
                              "profile": "QUANSHU_WIKISOURCE_HUOLING_START_PAIR_V1",
                              "status": "PARTIAL_START_PAIR_PRIMARY", "placed": false});
    w("primary verse gives paired locations; star-to-branch order is not promoted here");
    w(
        "primary transcription gives two starts but does not by itself formalize birth-hour advancement",
    );
    if n.tuy_chon.phu_tinh_thu_cap {
        let h = i(gio);
        let dat: [DatSao<'_>; 2] = [
            (
                &mut khoi_viet,
                "OLD_VERSE_ORDERED_PRACTITIONER_V1",
                [("天魁", kv1), ("天鉞", kv2)],
                "ordered mapping comes from a secondary practitioner explanation, not scan-collated primary text",
            ),
            (
                &mut hoa_linh,
                "REINTERPRETED_HOUR_ADVANCE_SECONDARY_V1",
                [("火星", dich(hl1, h)), ("鈴星", dich(hl2, h))],
                "hour advancement is a modern/secondary interpretive profile",
            ),
        ];
        for (obj, profile, sao, luu_y) in dat {
            let mut vi_tri = Map::new();
            for (ten, b) in sao {
                phu_theo_chi[b].push((ten, Some(profile)));
                vi_tri.insert(ten.into(), json!(CHI[b]));
            }
            obj["placed"] = json!(true);
            obj["placed_profile"] = json!(profile);
            obj["placed_status"] = json!("BLOCKED_PROFILE_EXPLICITLY_ENABLED");
            obj["positions"] = Value::Object(vi_tri);
            w(luu_y);
        }
        w(
            "SECONDARY_AUX_PROFILE_ENABLED: Khôi, Việt, Hỏa, Linh được đặt theo cách của người đời sau \
           (tùy chọn đang bật); đây không phải nguyên văn Toàn Thư",
        );
    }

    // ---- Tạp diệu (sao_phu.py)
    let minor = sao_phu::an_sao(&ThongTin {
        can: can_nam,
        chi: chi_nam,
        thang: am.month,
        ngay: am.day,
        nhuan: am.is_leap,
        gioi_tinh: gt,
        sach_viet: n.tuy_chon.sao_sach_viet,
        gio,
        menh,
        than,
        no_boc: cung[7],
        tat_ach: cung[5],
        phu_tinh: &phu,
    });
    let mut minor_theo_chi: [Vec<Value>; 12] = Default::default();
    for st in &minor.stars {
        let mut o =
            json!({"id": st.id, "han": st.han, "vi": st.vi, "group": st.group, "tier": st.tier});
        if let Some(note) = st.note {
            o["note"] = json!(note);
        }
        minor_theo_chi[st.branch].push(o);
    }
    if n.tuy_chon.sao_sach_viet {
        w(
            "VN_STARS_ENABLED: các sao có dấu ᵛ đặt theo sách Việt (Tân Biên); Toàn Thư không có \
           bài đặt các sao này. Khi luận, tách riêng sao theo từng sách",
        );
    }
    if !minor.unresolved.is_empty() {
        let ds: Vec<String> = minor
            .unresolved
            .iter()
            .map(|u| format!("{}: {}", u.vi, u.reason))
            .collect();
        w(&format!(
            "MINOR_STARS_UNRESOLVED: chưa đặt được các sao sau. {}",
            ds.join("; ")
        ));
    }

    let dai_han = dc::dai_han(menh, cuc, gt, can_nam);
    w(
        "bureau-number start age is a common later operational profile; not asserted here as scan-collated Quanshu wording",
    );

    // ---- 12 cung
    let mut ten_theo_chi = [""; 12];
    for (k, b) in cung.iter().enumerate() {
        ten_theo_chi[*b] = CUNG_VI[k];
    }
    let palaces: Vec<Value> = cung
        .iter()
        .enumerate()
        .map(|(k, &b)| {
            let c = dc::can_cung(can_nam, b);
            let span = dai_han.iter().find(|s| s.palace == b);
            let main: Vec<Value> = CHINH_TINH
                .iter()
                .zip(ct)
                .filter(|(_, cb)| *cb == b)
                .map(|(ten, _)| sao_json(ten, b, &hoa, None))
                .collect();
            let aux: Vec<Value> = phu_theo_chi[b]
                .iter()
                .map(|(ten, p)| sao_json(ten, b, &hoa, *p))
                .collect();
            let gd = trang_sinh
                .iter()
                .position(|x| *x == b)
                .expect("vòng đủ 12 chi");
            json!({
                "name_vi": CUNG_VI[k], "name_han": TEN_CUNG[k],
                "branch": CHI[b], "branch_vi": CHI_VI[b],
                "can_chi": format!("{}{}", CAN[c], CHI[b]), "can_chi_vi": can_chi_vi(c, b),
                "is_than": b == than,
                "main_stars": main,
                "aux_stars": aux,
                "minor_stars": minor_theo_chi[b],
                "tuan": minor.tuan.contains(&b), "triet": minor.triet.contains(&b),
                "trang_sinh": TRANG_SINH_VI[gd],
                "dai_han": span.map(|s| json!({"age_start": s.age_start, "age_end": s.age_end})),
                "tam_phuong_tu_chinh": {
                    "doi_cung": ten_theo_chi[dich(b, 6)],
                    "tam_hop": [ten_theo_chi[dich(b, 4)], ten_theo_chi[dich(b, -4)]],
                },
            })
        })
        .collect();

    let year_sihua: Vec<Value> = hoa
        .iter()
        .enumerate()
        .map(|(k, s)| json!({"type": HOA_VI[k], "star_han": s, "star_vi": sao_vi(s)}))
        .collect();
    let chi_vi = |v: &[usize; 2]| -> Value { json!([CHI_VI[v[0]], CHI_VI[v[1]]]) };
    let chi_han = |v: &[usize; 2]| -> Value { json!([CHI[v[0]], CHI[v[1]]]) };
    let chart = json!({
        "menh": {"branch": CHI[menh], "branch_vi": CHI_VI[menh]},
        "than": {"branch": CHI[than], "branch_vi": CHI_VI[than], "palace_vi": ten_theo_chi[than]},
        "cuc": {"bureau": cuc, "name_vi": cuc_vi(cuc), "nayin_vi": hanh_vi(hanh),
                "menh_can_chi": format!("{}{}", CAN[can_menh], CHI[menh])},
        "menh_chu": minor.menh_chu, "than_chu": minor.than_chu,
        "tuan_triet": {"tuan": chi_han(&minor.tuan), "tuan_vi": chi_vi(&minor.tuan),
                       "triet": chi_han(&minor.triet), "triet_vi": chi_vi(&minor.triet)},
        "year_sihua": year_sihua,
        "palaces": palaces,
        "aux_status": aux_status,
        "khoi_viet_hoa_linh": {"khoi_viet": khoi_viet, "hoa_linh": hoa_linh},
        "brightness_profile": {"profile": do_sang::PROFILE_ID, "source_id": "ziwei_quanshu",
                               "locator": "紫微斗數全書/卷二, bảng 庙旺得地利益平和不得地落陷",
                               "url": "https://zh.wikisource.org/wiki/紫微斗數全書/卷二", "scan_verified": false,
                               "scale": "7 bậc: Miếu, Vượng, Đắc địa, Lợi ích, Bình hòa, Bất đắc địa, Hãm"},
        "aux_unresolved": aux_unresolved,
        "minor_star_profile": {"profile": sao_phu::PROFILE_ID, "vn_stars": n.tuy_chon.sao_sach_viet,
                               "tiers": sao_phu::nguon(n.tuy_chon),
                               "verses": sao_phu::bai_an(),
                               "unresolved": minor.unresolved.iter().map(sao_phu::DeNgo::json).collect::<Vec<_>>()},
    });

    // ---- Hạn theo năm xem
    let horoscope = match n.nam_xem {
        None => Value::Null,
        Some(qy) => {
            let q_can = du(qy - 4, 10);
            let q_chi = du(qy - 4, 12);
            let tuoi = qy.saturating_sub(i128::from(am.year)).saturating_add(1);
            if tuoi < 1 {
                return Err(
                    Loi::new("INVALID_INPUT", "năm xem (query_year) trước năm sinh", &[]).into(),
                );
            }
            if tuoi > TUOI_TOI_DA {
                return Err(Loi::new(
                    "INVALID_INPUT",
                    "năm xem (query_year) cách năm sinh quá 200 năm",
                    &[],
                )
                .into());
            }
            let co_tuoi = tuoi >= i128::from(cuc);
            let dai = if co_tuoi {
                let span = dai_han
                    .iter()
                    .find(|s| i128::from(s.age_start) <= tuoi && tuoi <= i128::from(s.age_end));
                // 12 đại hạn đi hết 12 cung ở tuổi mụ 121 đến 125 (tùy cục); sau đó chỉ còn tiểu hạn.
                span.map_or_else(
                    || json!({"status": "AFTER_LAST_DAI_HAN"}),
                    |span| {
                        json!({"index": span.index, "age_start": span.age_start, "age_end": span.age_end,
                               "palace": CHI[span.palace], "palace_vi": ten_theo_chi[span.palace]})
                    },
                )
            } else {
                json!({"status": "BEFORE_FIRST_DAI_HAN"})
            };
            w("流月/流日/流時 intentionally unresolved pending witness/profile collation");
            if co_tuoi {
                w("age-indexed 大限/小限 use explicitly named operational profiles");
            }
            let tieu = co_tuoi.then(|| {
                let b = dc::tieu_han(chi_nam, gt, tuoi);
                json!({"branch": CHI[b], "palace_vi": ten_theo_chi[b]})
            });
            let lu = dc::loc_ton(q_can);
            let dq = dc::dau_quan(q_chi, am.month, gio);
            let mut luu_sao = Map::new();
            let ten_luu = [
                ("tang_mon", "Tang Môn"),
                ("dieu_khach", "Điếu Khách"),
                ("bach_ho", "Bạch Hổ"),
                ("quan_phu", "Quan Phù"),
                ("thien_duc", "Thiên Đức"),
                ("nguyet_duc", "Nguyệt Đức"),
            ];
            for ((id, vi), (_, b)) in ten_luu.iter().zip(sao_phu::luu_nien(q_chi)) {
                luu_sao.insert(
                    (*id).into(),
                    json!({"vi": vi, "branch": CHI[b], "branch_vi": CHI_VI[b], "palace_vi": ten_theo_chi[b]}),
                );
            }
            luu_sao.insert("tier".into(), json!("TOAN_THU"));
            luu_sao.insert("note".into(), json!(sao_phu::NGUYET_DUC_NOTE));

            // Sao -> cung (sao gặp sau ghi đè, như dict comprehension của Python).
            let mut noi: Vec<(&str, usize)> = Vec::new();
            for &b in &cung {
                for (ten, cb) in CHINH_TINH.iter().zip(ct) {
                    if cb == b {
                        noi.push((ten, b));
                    }
                }
                noi.extend(phu_theo_chi[b].iter().map(|(t, _)| (*t, b)));
            }
            let items: Vec<Value> = TU_HOA[q_can]
                .iter()
                .enumerate()
                .map(|(k, s)| {
                    let p = noi.iter().rev().find(|(t, _)| t == s).map(|(_, b)| *b);
                    json!({"type": HOA_VI[k], "star_han": s, "star_vi": sao_vi(s),
                           "branch": p.map(|b| CHI[b]), "palace_vi": p.map(|b| ten_theo_chi[b])})
                })
                .collect();
            if let Some(v) = di_ban_tu_hoa(q_can) {
                w(&format!(
                    "TU_HOA_VARIANT_LUU_NIEN: năm xem can {}: các sách chép tứ hóa khác nhau; tứ hóa lưu niên \
                     ở đây dùng bảng Toàn Thư; {v}",
                    CAN_VI[q_can]
                ));
            }
            json!({
                "query_lunar_year": i64::try_from(qy).expect("năm xem đã giới hạn qua tuổi"),
                "year_can_chi_vi": can_chi_vi(q_can, q_chi),
                "nominal_age_tuoi_mu": i64::try_from(tuoi).expect("tuổi đã giới hạn"),
                "dai_han": dai,
                "tieu_han": tieu,
                "luu_nien": {"thai_tue": CHI[q_chi], "thai_tue_palace_vi": ten_theo_chi[q_chi],
                             "luu_loc_ton": CHI[lu], "luu_kinh_duong": CHI[dich(lu, 1)],
                             "luu_da_la": CHI[dich(lu, -1)]},
                "luu_nien_sao": luu_sao,
                "dau_quan": {"branch": CHI[dq], "palace_vi": ten_theo_chi[dq]},
                "luu_nguyet_nhat_thoi": "UNRESOLVED_PROFILE (QMystic chưa có nguồn đủ chứng)",
                "luu_nien_sihua": {
                    "stem": CAN[q_can], "stem_vi": CAN_VI[q_can], "items": items,
                    "basis": {
                        "rule_type": "COMMON_PRACTICE_BY_ANALOGY",
                        "table": "bảng tứ hóa sinh niên của QMystic (紫微斗數全書 quyển 2), áp cho can năm xem",
                        "source": "紫微斗數全書 卷二 安流禄流羊流陀诀: 假如己丑流年流禄在午、流羊在未、流陀在巳 (an sao lưu theo can năm xem)",
                        "note": "Toàn Thư không có bài an lưu niên tứ hóa riêng; đây là cách thông dụng của các phái về sau",
                    },
                },
            })
        }
    };

    if (n.phut >= 45 && n.gio % 2 == 0) || (n.phut <= 15 && n.gio % 2 == 1) || n.sai_so_phut != 0 {
        w(
            "HOUR_BOUNDARY_SENSITIVE: giờ sinh sát ranh giữa hai giờ, hoặc chưa chắc; \
           nên xem thêm lá số của giờ kề bên và so sánh trước khi kết luận",
        );
    }
    if let Some(kv) = di_ban_khoi_viet(can_nam) {
        w(&format!(
            "KHOI_VIET_VARIANT: năm can {}: {kv}. QMystic dùng cặp ô theo bản khắc Toàn Thư",
            CAN_VI[can_nam]
        ));
    }
    if let Some(v) = di_ban_tu_hoa(can_nam) {
        w(&format!(
            "TU_HOA_VARIANT: năm can {} thì các sách chép tứ hóa khác nhau. QMystic dùng Toàn Thư; {v}. \
             Khi so với sách hoặc phần mềm khác, cần nói rõ đang theo bản nào",
            CAN_VI[can_nam]
        ));
    }
    #[expect(clippy::float_cmp, reason = "so đúng như `!= 7` của Python")]
    if n.utc_offset != 7.0 && !(truoc_1968 && n.utc_offset == 8.0) {
        w(
            "NON_VN_TIMEZONE: ngày âm lịch tính theo lịch Việt Nam (UTC+7); sinh ở nơi khác múi giờ thì có thể lệch ngày",
        );
    }
    if truoc_1968 {
        w(
            "LUNAR_PRE1968_UTC8: người sinh trước năm 1968: ngày âm lịch tính theo múi giờ UTC+8, như lịch in ở Việt Nam thời đó; \
           từ 1901 khớp từng ngày với bảng của Đài thiên văn Hồng Kông",
        );
    }
    if let Some(nam) = lich
        .duong
        .and_then(|(y, m, d)| am_lich::lich_mien_nam_lech(d, m, y))
    {
        w(&format!(
            "LICH_MIEN_NAM_1968_1975: ngày này theo lịch miền Nam trước 30/04/1975 (múi giờ UTC+8) là ngày \
             {} tháng {} âm lịch, lệch một ngày với lịch QMystic dùng. Ngày âm ghi trong giấy tờ miền Nam \
             thời đó thì nên đổi ra ngày dương rồi nhập ngày dương",
            nam.day, nam.month
        ));
    }
    if chua_kiem {
        w(
            "UNVERIFIED_LUNAR_INPUT: ngày âm lịch do người xem tự nhập, nằm ngoài khoảng lịch QMystic kiểm được; \
           QMystic không tự đối chiếu được ngày này",
        );
    }
    w("TRUE_SOLAR_TIME_NOT_APPLIED: dùng giờ đồng hồ nơi sinh, chưa chỉnh theo giờ Mặt Trời thực");

    let mut luu_y: Vec<String> = Vec::new();
    for s in canh_bao.iter().map(|s| luu_y_vi(s)) {
        if !luu_y.contains(&s) {
            luu_y.push(s);
        }
    }

    let day_boundary = match n.gio_ty_muon {
        Some(GioTyMuon::SangHomSau) => "LATE_ZI_NEXT_DAY",
        Some(GioTyMuon::GiuNgay) => "LATE_ZI_SAME_DAY",
        None => "NOT_APPLICABLE_NOT_23H",
    };
    Ok(json!({
        "ok": true, "schema": SCHEMA, "release": RELEASE, "engine_run": ENGINE_RUN,
        "normalized_input": {
            "calendar_type": n.lich.ten(), "is_leap_month": n.thang_nhuan,
            "sex": if gt == GioiTinh::Nam { "M" } else { "F" },
            "late_zi_rule": n.gio_ty_muon.map(GioTyMuon::ten),
            "utc_offset": n.utc_offset,
            "query_year": n.nam_xem.map(|q| i64::try_from(q).expect("năm xem đã giới hạn qua tuổi")),
            "birth_time_uncertainty_minutes": n.sai_so_phut,
            "birth_time": format!("{:04}-{:02}-{:02} {:02}:{:02}", n.nam, n.thang, n.ngay, n.gio, n.phut),
        },
        "calendar": {
            "solar_date_used": (!chua_kiem).then(|| format!("{sy:04}-{sm:02}-{sd:02}")),
            "lunar": {"year": am.year, "year_can_chi_vi": can_chi_vi(can_nam, chi_nam),
                      "month": am.month, "day": am.day, "is_leap_month": am.is_leap},
            "hour_branch": CHI[gio], "hour_branch_vi": CHI_VI[gio],
            "late_zi_applied": lich.sang_ngay,
        },
        "ruleset": {
            "calendar": lich.profile,
            "hour_boundary": "DOUBLE_HOUR_ZI_23_00",
            "day_boundary": day_boundary,
            "leap_month": "QUANSHU_FOLLOWING_MONTH (Mệnh/Thân); sao phụ theo tháng để UNRESOLVED nếu tháng nhuận",
            "engine_profiles": {
                "birth_input": lich.profile,
                "命身": "QUANSHU_WIKISOURCE_TRANSCRIPTION", "十二宮": "QUANSHU_WIKISOURCE_TRANSCRIPTION",
                "五行局": "QUANSHU_WIKISOURCE_TRANSCRIPTION",
                "十四主星": "QUANSHU_TRANSCRIPTION_RECONSTRUCTED_CROSSCHECK_V1",
                "auxiliary": aux_profile, "四化": "QUANSHU_WIKISOURCE_CURRENT",
            },
            "dai_han": "COMMON_BUREAU_AGE_DECADAL_PROFILE_V1",
        },
        "chart": chart,
        "horoscope": horoscope,
        "self_check": {"fourteen_main_stars": true, "twelve_distinct_palaces": true,
                       "ziwei_tianfu_mirror_axis_yin_shen": (tv + dc::thien_phu(tv)) % 12 == 4,
                       "menh_is_first_palace": cung[0] == menh},
        "epistemic": {"class": "TRADITIONAL_RULE", "empirical_claim": false, "predictive_claim": false,
                      "scan_verified": false},
        "engine_integrity": {"verified_modules": ENGINE_MODULES,
                             "checksum_file": format!("CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256")},
        "warnings": luu_y,
    }))
}

#[cfg(test)]
mod tests {
    use super::lap_la_so;
    use crate::{DauVao, GioiTinh, LoaiLich, TuyChon};

    fn mau() -> DauVao {
        DauVao {
            lich: LoaiLich::Duong,
            nam: 1990,
            thang: 5,
            ngay: 15,
            gio: 14,
            phut: 30,
            thang_nhuan: false,
            gioi_tinh: GioiTinh::Nam,
            gio_ty_muon: None,
            utc_offset: 7.0,
            nam_xem: Some(2026),
            sai_so_phut: 0,
            tuy_chon: TuyChon::default(),
        }
    }

    #[test]
    fn la_so_mau_1990() {
        let v = lap_la_so(&mau()).expect("lập được");
        assert_eq!(v["calendar"]["lunar"]["day"], 21);
        assert_eq!(v["chart"]["menh"]["branch"], "戌");
        assert_eq!(v["chart"]["than"]["palace_vi"], "Phúc Đức");
        assert_eq!(v["chart"]["cuc"]["bureau"], 5);
        assert_eq!(v["horoscope"]["nominal_age_tuoi_mu"], 37);
    }

    #[test]
    fn sinh_truoc_1968() {
        // 15/06/1964 là mùng 6 tháng 5 năm Giáp Thìn; nhập ngày dương hay ngày âm ra cùng lá số.
        let mut n = mau();
        (n.nam, n.thang, n.ngay) = (1964, 6, 15);
        let duong = lap_la_so(&n).expect("lập được");
        let am = &duong["calendar"]["lunar"];
        assert_eq!(
            (&am["year"], &am["month"], &am["day"]),
            (&1964.into(), &5.into(), &6.into())
        );
        assert_eq!(
            duong["ruleset"]["calendar"],
            khk_lich::am_lich::PRE1968_PROFILE_ID
        );
        assert!(duong["warnings"].to_string().contains("LUNAR_PRE1968_UTC8"));
        (n.lich, n.thang, n.ngay) = (LoaiLich::Am, 5, 6);
        let v = lap_la_so(&n).expect("lập được");
        assert_eq!(v["calendar"]["solar_date_used"], "1964-06-15");
        assert_eq!(v["chart"], duong["chart"]);
        assert_eq!(v["horoscope"], duong["horoscope"]);
        // Sinh 23 giờ tính sang hôm sau, qua chỗ nối hai profile.
        (n.lich, n.nam, n.thang, n.ngay) = (LoaiLich::Duong, 1967, 12, 31);
        (n.gio, n.gio_ty_muon) = (23, Some(crate::GioTyMuon::SangHomSau));
        let v = lap_la_so(&n).expect("lập được");
        assert_eq!(v["calendar"]["solar_date_used"], "1968-01-01");
        assert_eq!(v["calendar"]["lunar"]["day"], 2);
    }

    #[test]
    fn lich_mien_nam_truoc_1975() {
        // 30/01/1968: lịch UTC+7 là mùng 2 Tết, lịch miền Nam là mùng 1.
        let mut n = mau();
        (n.nam, n.thang, n.ngay) = (1968, 1, 30);
        let v = lap_la_so(&n).expect("lập được");
        assert_eq!(v["calendar"]["lunar"]["day"], 2);
        assert!(
            v["warnings"]
                .to_string()
                .contains("là ngày 1 tháng 1 âm lịch")
        );
        n.thang = 5;
        let v = lap_la_so(&n).expect("lập được");
        assert!(!v["warnings"].to_string().contains("LICH_MIEN_NAM"));
    }

    #[test]
    fn nam_xem_truoc_nam_sinh() {
        let mut n = mau();
        n.nam_xem = Some(1980);
        assert!(lap_la_so(&n).is_err());
        n.nam_xem = Some(2191);
        assert!(lap_la_so(&n).is_err());
    }

    #[test]
    fn qua_muoi_hai_dai_han() {
        // Mọi người sinh từ 1900 xem được năm 2026 và 2100. Hết 12 đại hạn thì không gán ô nào, tiểu hạn
        // vẫn đi vòng 12 năm.
        for nam in 1900..=1912 {
            for ngay in 1..=28 {
                let mut n = mau();
                (n.nam, n.ngay, n.nam_xem) = (nam, ngay, Some(2026));
                let v = lap_la_so(&n).expect("lập được");
                let (h, cuc) = (&v["horoscope"], v["chart"]["cuc"]["bureau"].as_i64());
                let tuoi = h["nominal_age_tuoi_mu"].as_i64().expect("có tuổi");
                let het = tuoi > cuc.expect("có cục") + 119;
                assert_eq!(h["dai_han"]["status"] == "AFTER_LAST_DAI_HAN", het);
                assert_eq!(h["dai_han"]["palace"].is_string(), !het);
                n.nam_xem = Some(2026 - 12);
                let truoc = lap_la_so(&n).expect("lập được");
                assert_eq!(h["tieu_han"], truoc["horoscope"]["tieu_han"]);
                n.nam_xem = Some(2100);
                assert!(lap_la_so(&n).is_ok());
            }
        }
    }
}
