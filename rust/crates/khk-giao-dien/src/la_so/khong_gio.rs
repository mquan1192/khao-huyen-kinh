//! Kết quả khi không rõ giờ sinh: Bát Tự với ba trụ năm, tháng, ngày. Tử Vi và Sổ vận mệnh phải có giờ
//! nên chỉ có lời giải thích và nút nhập giờ.
//!
//! Không đoán giờ: máy chủ tính Bát Tự ở đủ 12 canh trong ngày sinh, [`gop`] chỉ giữ điều đúng với mọi
//! canh. Ngày giao tiết thì trụ tháng (có khi cả trụ năm) cũng tùy giờ; trụ đó để trống và ghi hai khả
//! năng.

use serde_json::{Value, json};

use super::{LuuSo, NhapNgay, bat_tu, co, dau_kq, ds, loi_tinh, luu, pane, s};
use crate::html::Html;
use crate::khung::BoiCanh;

/// Vị trí `k` có trong danh sách khóa trụ `k0` của một mục.
fn cham(x: &Value, k0: &str, tru: &[&str]) -> bool {
    ds(x, k0)
        .iter()
        .filter_map(Value::as_str)
        .any(|k| tru.contains(&k))
}

/// Mục có ở ít nhất một canh mà không dính trụ nào trong `bo` (quan hệ giữa các trụ đã biết không đổi theo
/// giờ; ở canh trùng chi, máy tính gộp thêm trụ giờ vào cùng mục nên phải xem đủ các canh).
fn quan_he(mau: &[Value], lay: impl Fn(&Value) -> &[Value], bo: &[&str]) -> Vec<Value> {
    let mut ra: Vec<Value> = Vec::new();
    for x in mau.iter().flat_map(lay) {
        if !cham(x, "between", bo) && !ra.contains(x) {
            ra.push(x.clone());
        }
    }
    ra
}

/// Mục giống nhau ở mọi canh.
fn chung(mau: &[Value], lay: impl Fn(&Value) -> &[Value]) -> Vec<Value> {
    let Some((dau, con)) = mau.split_first() else {
        return Vec::new();
    };
    lay(dau)
        .iter()
        .filter(|x| con.iter().all(|m| lay(m).contains(x)))
        .cloned()
        .collect()
}

/// Bỏ các trụ `bo` khỏi `at` và bỏ sao tính từ trụ không chắc.
fn than_sat(goc: &Value, khoa: &str, bo: &[&str]) -> Vec<Value> {
    ds(goc, khoa)
        .iter()
        .filter(|x| {
            let tu = s(x, "basis");
            s(x, "on") != "hour_branch" && !bo.iter().any(|k| tu.starts_with(k))
        })
        .map(|x| {
            let mut x = x.clone();
            if let Some(at) = x.get_mut("at").and_then(Value::as_array_mut) {
                at.retain(|k| k.as_str().is_none_or(|k| !bo.contains(&k)));
            }
            x
        })
        .collect()
}

/// `4,45` năm → `"4 tuổi 5 tháng"`.
fn tuoi(nam: f64) -> String {
    let thang = (nam * 12.0).round();
    let (n, t) = ((thang / 12.0).floor(), thang % 12.0);
    if t == 0.0 {
        format!("{n} tuổi")
    } else {
        format!("{n} tuổi {t} tháng")
    }
}

/// Gộp các kết quả `/api/bat-tu` (xếp theo giờ tăng dần, cùng ngày sinh) thành một kết quả ba trụ cho
/// [`bat_tu::pane`].
fn gop(mau: &[Value]) -> Value {
    let (Some(dau), Some(cuoi)) = (mau.first(), mau.last()) else {
        return Value::Null;
    };
    let mut kq = dau.clone();
    let mut bo = vec!["hour"];
    for k in ["year", "month"] {
        let (a, b) = (&dau["pillars"][k], &cuoi["pillars"][k]);
        if s(a, "ganzhi") != s(b, "ganzhi") {
            bo.push(k);
            kq["pillars"][k] = json!({"hai": [s(a, "vi"), s(b, "vi")]});
        }
    }
    kq["pillars"]["hour"] = json!({"hai": []});
    kq["ba_tru"] = json!(true);
    kq["relations"] = quan_he(mau, |m| ds(m, "relations"), &bo).into();
    for k in ["than_sat", "than_sat_tham_khao"] {
        kq[k] = than_sat(dau, k, &bo).into();
    }
    let (som, muon) = (&dau["dayun"], &cuoi["dayun"]);
    let so = |v: &Value| v["start_age_years"].as_f64().unwrap_or_default();
    if bo.len() > 1 {
        // Trụ tháng chưa chắc thì cả dãy đại vận chưa chắc.
        kq["dayun"] = Value::Null;
    } else {
        let (it, nhieu) = (so(som).min(so(muon)), so(som).max(so(muon)));
        kq["dayun"]["start_age_vi"] =
            json!(format!("trong khoảng {} đến {}", tuoi(it), tuoi(nhieu)));
        // Vận thêm cho người trên 80 tuổi có thể chỉ có ở một đầu ngày: giữ phần cả hai đều có.
        let chung = ds(som, "pillars").len().min(ds(muon, "pillars").len());
        if let Some(v) = kq["dayun"]["pillars"].as_array_mut() {
            v.truncate(chung);
        }
        for (i, v) in ds(muon, "pillars").iter().take(chung).enumerate() {
            let (dau_ky, cuoi_ky) = (so(&som["pillars"][i]).floor(), so(v).floor());
            if dau_ky < cuoi_ky || cuoi_ky < dau_ky {
                kq["dayun"]["pillars"][i]["tuoi_vi"] =
                    json!(format!("{}–{}", dau_ky.min(cuoi_ky), dau_ky.max(cuoi_ky)));
            }
        }
    }
    if kq["liunian"].is_object() {
        kq["liunian"]["relations"] = quan_he(mau, |m| ds(&m["liunian"], "relations"), &bo).into();
        kq["liunian"]["than_sat_hits"] = chung(mau, |m| ds(&m["liunian"], "than_sat_hits")).into();
        let van = |m: &Value| s(&m["liunian"], "dayun_in_effect_mid_year").to_owned();
        if bo.len() > 1 || van(dau) != van(cuoi) {
            kq["liunian"]["dayun_in_effect_mid_year"] = Value::Null;
        }
    }
    kq["warnings"] = chung(mau, |m| ds(m, "warnings")).into();
    kq
}

/// Lời của thẻ một môn phải có giờ sinh.
fn can_gio(h: &mut Html, tieu_de: &str, vi_sao: &str) {
    h.the("div", &[("class", "wg ls-can-gio")], |h| {
        h.the_chu("h2", &[], tieu_de);
        h.the_chu("p", &[], vi_sao);
        h.the_chu(
            "p",
            &[("class", "mu")],
            "Chỉ nhớ khoảng giờ cũng được: bấm biểu tượng đồng hồ ở ô giờ rồi chọn canh giờ.",
        );
        h.the_chu(
            "button",
            &[
                ("type", "button"),
                ("class", "nut-chinh"),
                ("data-sua", "gio"),
            ],
            "Nhập giờ sinh",
        );
    });
}

/// Đoạn kết quả của `POST /phan/la-so` khi không rõ giờ sinh. `dong_am` là ngày âm lịch; `mau` là kết quả
/// `/api/bat-tu` ở từng canh trong ngày, giờ tăng dần, hoặc một kết quả `ok: false`; `luu_so`
/// như ở [`super::ket_qua`].
pub fn ket_qua(
    bc: &BoiCanh<'_>,
    nhap: &NhapNgay,
    dong_am: &str,
    mau: &[Value],
    luu_so: LuuSo,
) -> String {
    let mut h = Html::new();
    let [ngay, gioi] = nhap.tom_tat();
    h.the("div", &[("class", "ls-kq")], |h| {
        dau_kq(h, &format!("{gioi} · {ngay} · không rõ giờ"), dong_am, "bt", |h| {
            luu::phan(h, bc, luu_so, nhap.luu());
        });
        pane(h, "tv", |h| {
            can_gio(
                h,
                "Tử Vi cần giờ sinh",
                "Giờ sinh quyết định cung Mệnh nằm ở ô nào và phần lớn các sao, nên thiếu giờ thì không lập được lá số.",
            );
        });
        pane(h, "bt", |h| {
            if let Some(x) = mau.iter().find(|m| !co(m, "ok")) {
                loi_tinh(h, x);
            } else {
                bat_tu::pane(h, &gop(mau));
            }
        });
        pane(h, "so", |h| {
            can_gio(
                h,
                "Sổ vận mệnh cần giờ sinh",
                "Sổ soạn từ lá số Tử Vi, mà Tử Vi thì phải có giờ sinh.",
            );
        });
    });
    h.xong()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{gop, tuoi};

    fn mau(gio: &str, thang: &str, tuoi: f64) -> Value {
        json!({"ok": true,
            "pillars": {"year": {"ganzhi": "庚午", "vi": "Canh Ngọ"}, "month": {"ganzhi": thang, "vi": thang},
                "day": {"ganzhi": "丙辰"}, "hour": {"ganzhi": gio}},
            "relations": [{"type": "luc_hop", "between": ["year", "hour"]}, {"type": "tu_hinh", "between": ["month", "day"]}],
            "than_sat": [{"id": "loc", "basis": "day_stem", "on": "branch", "at": ["year", "hour"]},
                {"id": "x", "basis": "month_branch", "on": "branch", "at": ["day"]},
                {"id": "y", "basis": "day_stem", "on": "hour_branch", "at": ["hour"]}],
            "dayun": {"start_age_years": tuoi, "pillars": [{"start_age_years": tuoi}]},
            "liunian": {"relations": [], "than_sat_hits": [], "dayun_in_effect_mid_year": "甲申"},
            "warnings": [gio, "chung"]})
    }

    #[test]
    fn chi_giu_dieu_khong_doi() {
        let r = gop(&[mau("戊子", "庚辰", 4.9), mau("己亥", "庚辰", 5.25)]);
        assert_eq!(r["relations"].as_array().map(Vec::len), Some(1));
        assert_eq!(r["than_sat"][0]["at"], json!(["year"]));
        assert_eq!(r["than_sat"].as_array().map(Vec::len), Some(2));
        assert_eq!(r["warnings"], json!(["chung"]));
        assert_eq!(
            r["dayun"]["start_age_vi"],
            "trong khoảng 4 tuổi 11 tháng đến 5 tuổi 3 tháng"
        );
        assert_eq!(r["dayun"]["pillars"][0]["tuoi_vi"], "4–5");
        assert_eq!(r["liunian"]["dayun_in_effect_mid_year"], "甲申");
    }

    #[test]
    fn ngay_giao_tiet() {
        let r = gop(&[mau("戊子", "庚辰", 0.1), mau("己亥", "辛巳", 9.9)]);
        assert_eq!(r["pillars"]["month"], json!({"hai": ["庚辰", "辛巳"]}));
        assert!(r["dayun"].is_null() && r["liunian"]["dayun_in_effect_mid_year"].is_null());
        assert_eq!(r["relations"], json!([]));
        // Sao tính từ chi tháng bị bỏ.
        assert_eq!(r["than_sat"].as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn tuoi_tron_thang() {
        assert_eq!(tuoi(4.999), "5 tuổi");
        assert_eq!(tuoi(0.25), "0 tuổi 3 tháng");
    }
}
