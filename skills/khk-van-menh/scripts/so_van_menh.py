#!/usr/bin/env python3
"""KHK Sổ vận mệnh cá nhân: gộp Tử Vi, Bát Tự, lời sách và nhật ký vào một sổ tiếng Việt.

Model KHÔNG tự tính. Viết hồ sơ JSON (giữ ở máy, không commit), chạy script, đọc sổ Markdown.

    python skills/khk-van-menh/scripts/so_van_menh.py --input profiles/quan.json --output profiles/quan.md
    python skills/khk-van-menh/scripts/so_van_menh.py --input profiles/quan.json --format json

Nguyên tắc KHK:
- Lá số chỉ lấy từ khk-tu-vi/tuvi_cli.py và khk-bat-tu/bat_tu_cli.py (engine kiểm checksum).
  Script này chỉ ghép, không an sao, không tính thêm quy tắc mới.
- Lời sách chỉ lấy từ knowledge/cards.yaml (nguyên văn Hán kèm bản dịch chưa hiệu đính).
- Nhật ký chỉ được ĐẶT CẠNH vận hạn đang chạy lúc đó: không chấm điểm, không gán nguyên nhân,
  không dự đoán. Output là TRADITIONAL_RULE, predictive_claim = false.
- Không ghi bytecode vào artifact/.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True  # artifact/ niêm phong bằng checksum

import argparse
import importlib.util
import json
from datetime import date, datetime
from pathlib import Path
from typing import Any

import yaml

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
SCHEMA = "KHK_SO_VAN_MENH_V1"
CARDS = REPO / "knowledge" / "cards.yaml"
TEN_GOD_HAN = {"比肩", "劫財", "食神", "傷官", "偏財", "正財", "七殺", "正官", "偏印", "正印"}
SIHUA_HAN = {"Hóa Lộc": "化祿", "Hóa Quyền": "化權", "Hóa Khoa": "化科", "Hóa Kỵ": "化忌"}
DISCLAIMER = ("Sổ này ghép các quy tắc truyền thống để tham khảo và tự quan sát. Nó cho thấy cấu trúc và khuynh "
              "hướng theo sách, không phải điều đã định sẵn, chưa được kiểm chứng thực nghiệm, và không dự đoán "
              "sự kiện. Quyết định quan trọng nên dựa trên điều kiện thực tế.")


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


TV = _load("khk_tuvi_cli", REPO / "skills" / "khk-tu-vi" / "scripts" / "tuvi_cli.py")
BT = _load("khk_bat_tu_cli", REPO / "skills" / "khk-bat-tu" / "scripts" / "bat_tu_cli.py")
VNL = sys.modules["vn_lunar"]  # nạp sẵn bởi tuvi_cli
L = sys.modules["khk_lich"]  # nạp sẵn bởi bat_tu_cli


class ProfileError(Exception):
    def __init__(self, code: str, message: str, ask_user: list[str] | None = None):
        super().__init__(message)
        self.code, self.message, self.ask_user = code, message, ask_user or []


# --------------------------------------------------------------------------- input

CHART_KEYS = ("calendar_type", "birth_time", "gender", "is_leap_month", "late_zi_rule", "utc_offset",
              "birth_time_uncertainty_minutes")


def _solar_birth(p: dict[str, Any]) -> str:
    """Giờ sinh dương lịch cho Bát Tự. Âm lịch đổi bằng vn_lunar (lịch Việt UTC+7), không tự cộng ngày giờ Tý."""
    bt = str(p["birth_time"])
    if p.get("calendar_type") != "lunar":
        return bt
    try:
        d, hm = bt.split(" ")
        y, mo, dd = (int(x) for x in d.split("-"))
        sd, sm, sy = VNL.lunar_to_solar(dd, mo, y, bool(p.get("is_leap_month", False)))
    except VNL.CalendarRangeError as exc:
        raise ProfileError("BAT_TU_SOLAR_UNAVAILABLE", f"không đổi được ngày âm sang dương: {exc}",
                           ["Anh/chị có ngày dương lịch của ngày sinh không?"])
    except ValueError as exc:
        raise ProfileError("INVALID_LUNAR_DATE", str(exc),
                           ["Ngày âm lịch này không tồn tại (hoặc năm đó không có tháng nhuận đó). Kiểm tra lại giúp em?"])
    return f"{sy:04d}-{sm:02d}-{sd:02d} {hm}"


def _journal(p: dict[str, Any]) -> list[dict[str, Any]]:
    raw = p.get("journal") or []
    if not isinstance(raw, list):
        raise ProfileError("JOURNAL_INVALID", "journal phải là danh sách {date, text, tags}")
    out = []
    for i, e in enumerate(raw):
        if not isinstance(e, dict) or not e.get("text"):
            raise ProfileError("JOURNAL_INVALID", f"journal[{i}] cần date (YYYY-MM-DD) và text")
        try:
            d = datetime.strptime(str(e.get("date")), "%Y-%m-%d").date()
        except ValueError:
            raise ProfileError("JOURNAL_DATE_INVALID", f"journal[{i}].date phải dạng YYYY-MM-DD (dương lịch)",
                               [f"Sự kiện \"{e.get('text')}\" xảy ra ngày nào (dương lịch)? Nếu chỉ nhớ tháng, ghi ngày 15."])
        tags = e.get("tags") or []
        out.append({"date": d, "text": str(e["text"]), "tags": [str(t) for t in tags]})
    return sorted(out, key=lambda x: x["date"])


# --------------------------------------------------------------------------- build

def _cards(tuvi: dict | None, bazi: dict | None) -> list[dict[str, Any]]:
    doc = yaml.safe_load(CARDS.read_text(encoding="utf-8"))
    want: list[tuple[str, str, str]] = []  # (mon, key, why)
    if tuvi:
        menh = next(pl for pl in tuvi["chart"]["palaces"] if pl["name_vi"] == "Mệnh")
        for s in menh["main_stars"]:
            want.append(("tu_vi", s["han"], f"chính tinh cung Mệnh ({s['vi']})"))
        for s in tuvi["chart"]["year_sihua"]:
            want.append(("tu_vi", SIHUA_HAN[s["type"]], f"{s['type']} năm sinh vào {s['star_vi']}"))
    if bazi:
        mtg = bazi["month_command"]["month_ten_god"]
        want.append(("bat_tu", "月令", "cách xem nguyệt lệnh"))
        if mtg in TEN_GOD_HAN:
            want.append(("bat_tu", mtg, "thập thần của nguyệt lệnh"))
        want.append(("bat_tu", "大運", "cách khởi đại vận"))
    seen, out = set(), []
    for mon, key, why in want:
        for c in doc["cards"]:
            if c["mon"] == mon and key in c["keys"] and c["id"] not in seen:
                seen.add(c["id"])
                out.append({"why": why, **{k: c[k] for k in ("id", "source_id", "page", "locator", "quote", "vi")}})
    return out


def _bazi_year(d: date, offset: float) -> int:
    lichun = next(t for t in L.terms_in_year(d.year) if t.longitude == 315).local(offset).date()
    return d.year if d >= lichun else d.year - 1


def _dayun_at(bazi: dict, d: date) -> dict | None:
    cur = None
    for p in bazi["dayun"]["pillars"]:
        if datetime.strptime(p["approx_start_local"][:10], "%Y-%m-%d").date() <= d:
            cur = p
    return cur


def _align(entry: dict, chart_in: dict, tuvi: dict | None, bazi: dict | None, bazi_in: dict | None,
           cache: dict) -> dict[str, Any]:
    d = entry["date"]
    row: dict[str, Any] = {"date": d.isoformat(), "text": entry["text"], "tags": entry["tags"]}
    if bazi:
        offset = bazi["normalized_input"]["utc_offset"]
        by = _bazi_year(d, offset)
        key = ("bt", by)
        if key not in cache:
            cache[key] = BT.run({**bazi_in, "query_year": by})
        r = cache[key]
        dy = _dayun_at(bazi, d)
        row["bat_tu"] = {
            "liunian": f"{r['liunian']['ganzhi']} ({r['liunian']['stem_ten_god']['vi']})" if r.get("ok") else None,
            "dayun": f"{dy['vi']} ({dy['stem_ten_god']['vi']})" if dy else "chưa vào đại vận đầu",
        }
    if tuvi:
        try:
            ly = VNL.solar_to_lunar(d.day, d.month, d.year).year
        except VNL.CalendarRangeError:
            ly = None
        if ly is not None:
            key = ("tv", ly)
            if key not in cache:
                cache[key] = TV.run({**chart_in, "query_year": ly})
            r = cache[key]
            if r.get("ok") and r.get("horoscope"):
                h = r["horoscope"]
                dh = h.get("dai_han") or {}
                row["tu_vi"] = {
                    "lunar_year": f"{ly} {h['year_can_chi_vi']}", "tuoi_mu": h["nominal_age_tuoi_mu"],
                    "dai_han": f"{dh.get('palace_vi')} ({dh.get('age_start')}–{dh.get('age_end')} tuổi)" if dh else None,
                    "tieu_han": h["tieu_han"]["palace_vi"],
                    "thai_tue": h["luu_nien"]["thai_tue_palace_vi"],
                }
    return row


def build(p: dict[str, Any]) -> dict[str, Any]:
    if not isinstance(p, dict):
        raise ProfileError("INVALID_INPUT", "hồ sơ phải là JSON object")
    chart_in = {k: p[k] for k in CHART_KEYS if k in p}
    qy = p.get("query_year")
    tuvi = TV.run({**chart_in, **({"query_year": qy} if qy is not None else {})})
    if not tuvi.get("ok"):
        raise ProfileError(tuvi["error"]["code"], "Tử Vi: " + tuvi["error"]["message"], tuvi.get("ask_user"))

    bazi_in = {"birth_time": _solar_birth(p), "gender": p.get("gender"),
               **{k: p[k] for k in ("utc_offset", "late_zi_rule", "strength_state", "natal_xiji") if k in p}}
    bazi_err = None
    bazi = BT.run({**bazi_in, **({"query_year": qy} if qy is not None else {})})
    if not bazi.get("ok"):
        if bazi["error"]["code"] in ("UTC_OFFSET_REQUIRED", "MISSING_REQUIRED_INPUT", "LATE_ZI_RULE_REQUIRED"):
            raise ProfileError(bazi["error"]["code"], "Bát Tự: " + bazi["error"]["message"], bazi.get("ask_user"))
        bazi_err, bazi = bazi["error"], None

    lunar_birth_year = tuvi["calendar"]["lunar"]["year"]
    tv_timeline = sorted(
        ({"palace_vi": pl["name_vi"], "can_chi_vi": pl["can_chi_vi"],
          "age_start": pl["dai_han"]["age_start"], "age_end": pl["dai_han"]["age_end"],
          "lunar_years": [lunar_birth_year + pl["dai_han"]["age_start"] - 1,
                          lunar_birth_year + pl["dai_han"]["age_end"] - 1],
          "main_stars_vi": [s["vi"] for s in pl["main_stars"]]}
         for pl in tuvi["chart"]["palaces"] if pl.get("dai_han")),
        key=lambda x: x["age_start"])

    cache: dict = {}
    journal = [_align(e, chart_in, tuvi, bazi, bazi_in, cache) for e in _journal(p)]

    warnings = [f"[Tử Vi] {w}" for w in tuvi.get("warnings", [])]
    if bazi:
        warnings += [f"[Bát Tự] {w}" for w in bazi.get("warnings", [])]
    if bazi_err:
        warnings.append(f"[Bát Tự] không lập được: {bazi_err['code']}: {bazi_err['message']}")
    if p.get("calendar_type") == "lunar":
        warnings.append("[Sổ] ngày sinh âm lịch được đổi sang dương lịch theo lịch Việt (UTC+7) để lập Bát Tự")

    return {
        "ok": True, "schema": SCHEMA,
        "label": str(p.get("label") or "").strip() or None,
        "input": {k: v for k, v in chart_in.items()} | ({"query_year": qy} if qy is not None else {}),
        "tu_vi": tuvi, "bat_tu": bazi,
        "timeline": {"tu_vi_dai_han": tv_timeline,
                     "bat_tu_dai_van": [{"vi": x["vi"], "han": x["ganzhi"], "ten_god_vi": x["stem_ten_god"]["vi"],
                                         "start_age_years": x["start_age_years"], "approx_start_local": x["approx_start_local"]}
                                        for x in (bazi["dayun"]["pillars"] if bazi else [])]},
        "cards": _cards(tuvi, bazi),
        "journal": journal,
        "warnings": warnings,
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": False, "empirical_claim": False,
                       "journal_alignment": "CO_OCCURRENCE_ONLY_NO_SCORING_NO_CAUSATION",
                       "translation_reviewed": False},
        "disclaimer": DISCLAIMER,
    }


def run(p: dict[str, Any]) -> dict[str, Any]:
    try:
        return build(p)
    except ProfileError as exc:
        return {"ok": False, "schema": SCHEMA, "error": {"code": exc.code, "message": exc.message},
                "ask_user": exc.ask_user}


# --------------------------------------------------------------------------- markdown

def _md_table(head: list[str], rows: list[list[Any]]) -> list[str]:
    cell = lambda v: str(v if v is not None else "").replace("|", "/")  # noqa: E731
    return ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)] + ["| " + " | ".join(cell(c) for c in r) + " |" for r in rows]


def render_md(r: dict[str, Any]) -> str:
    if not r.get("ok"):
        lines = [f"# Chưa lập được sổ", "", f"Lỗi `{r['error']['code']}`: {r['error']['message']}", ""]
        lines += [f"- {q}" for q in r.get("ask_user", [])]
        return "\n".join(lines) + "\n"
    tv, bz = r["tu_vi"], r["bat_tu"]
    ch, cal = tv["chart"], tv["calendar"]
    title = f"Sổ vận mệnh: {r['label']}" if r["label"] else "Sổ vận mệnh"
    out = [f"# {title}", "", f"> {r['disclaimer']}", ""]

    out += ["## 1. Thông tin và quy ước", ""]
    inp = r["input"]
    lu = cal["lunar"]
    out += [f"- Ngày giờ sinh khai: {inp['birth_time']} ({'âm lịch' if inp.get('calendar_type') == 'lunar' else 'dương lịch'}), "
            f"giới tính {inp.get('gender')}, múi giờ UTC{float(inp.get('utc_offset', 7)):+g}",
            f"- Dương lịch dùng cho Tử Vi: {cal['solar_date_used']}; âm lịch: ngày {lu['day']} tháng {lu['month']}"
            f"{' nhuận' if lu['is_leap_month'] else ''} năm {lu['year_can_chi_vi']} ({lu['year']}); giờ {cal['hour_branch_vi']}",
            f"- Tử Vi: lịch `{tv['ruleset']['calendar']}`, ranh giới giờ `{tv['ruleset']['hour_boundary']}`, ngày `{tv['ruleset']['day_boundary']}`"]
    if bz:
        out.append(f"- Bát Tự: lịch `{bz['ruleset']['calendar_profile']}`, năm đổi tại {bz['ruleset']['year_boundary']}, "
                   f"tháng đổi tại {bz['ruleset']['month_boundary']}, giờ dương lịch dùng: {bz['normalized_input']['birth_time']}")
    out.append("")

    out += ["## 2. Tử Vi", ""]
    out += [f"- Mệnh tại {ch['menh']['branch_vi']}, Thân cư {ch['than']['palace_vi']} ({ch['than']['branch_vi']}), "
            f"{ch['cuc']['name_vi']} ({ch['cuc']['nayin_vi']})",
            "- Tứ hóa năm sinh: " + ", ".join(f"{s['star_vi']} {s['type']}" for s in ch["year_sihua"]), ""]
    rows = []
    for pl in ch["palaces"]:
        ms = ", ".join(f"{s['vi']}" + (f" ({s['brightness']['vi']})" if s.get("brightness") else "") +
                       (f" {s['sihua']}" if s.get("sihua") else "") for s in pl["main_stars"]) or "(vô chính diệu)"
        aux = ", ".join(s["vi"] + (f" {s['sihua']}" if s.get("sihua") else "") for s in pl["aux_stars"])
        dh = pl.get("dai_han") or {}
        rows.append([pl["name_vi"] + (" (Thân)" if pl["is_than"] else ""), pl["can_chi_vi"], ms, aux,
                     f"{dh.get('age_start')}–{dh.get('age_end')}" if dh else ""])
    out += _md_table(["Cung", "Can chi", "Chính tinh (độ sáng)", "Phụ tinh", "Đại hạn"], rows) + [""]
    if tv.get("horoscope"):
        h = tv["horoscope"]
        out += [f"Năm xem {h['query_lunar_year']} {h['year_can_chi_vi']} (tuổi mụ {h['nominal_age_tuoi_mu']}): "
                f"đại hạn cung {h['dai_han']['palace_vi']}, tiểu hạn cung {h['tieu_han']['palace_vi']}, "
                f"Thái Tuế ở cung {h['luu_nien']['thai_tue_palace_vi']}, Đẩu Quân ở cung {h['dau_quan']['palace_vi']}.", ""]

    out += ["## 3. Bát Tự", ""]
    if bz:
        ps = bz["pillars"]
        order = [("year", "Năm"), ("month", "Tháng"), ("day", "Ngày"), ("hour", "Giờ")]
        rows = [[lab, ps[k]["vi"], ps[k]["ganzhi"],
                 "Nhật chủ" if k == "day" else ps[k]["stem_ten_god"]["vi"],
                 ", ".join(f"{x['stem']} {x['ten_god']['vi']}" for x in ps[k]["hidden_stems"])] for k, lab in order]
        out += _md_table(["Trụ", "Can chi", "Hán", "Thập thần can", "Tàng can"], rows) + [""]
        dm, mc = bz["day_master"], bz["month_command"]
        out += [f"- Nhật chủ {dm['stem']} ({dm['polarity']} {dm['element']}); nguyệt lệnh {mc['month_ten_god']}, trạng thái `{mc['state']}`",
                f"- Vượng nhược: `{bz['strength']['traditional_tendency']}` (KHK không tự định; chỉ có khi anh/chị hoặc thầy khai rõ)"]
        if bz.get("liunian"):
            ln = bz["liunian"]
            out.append(f"- Lưu niên {ln['year']} {ln['ganzhi']} ({ln['stem_ten_god']['vi']}), bắt đầu Lập Xuân {ln['starts_at_lichun_local']}; "
                       f"đại vận giữa năm: {ln['dayun_in_effect_mid_year']}")
        out.append("")
    else:
        out += ["Chưa lập được Bát Tự (xem mục Lưu ý).", ""]

    out += ["## 4. Dòng thời gian", "", "### Đại hạn Tử Vi (tuổi mụ, năm âm lịch)", ""]
    out += _md_table(["Tuổi", "Năm", "Cung", "Chính tinh"],
                     [[f"{x['age_start']}–{x['age_end']}", f"{x['lunar_years'][0]}–{x['lunar_years'][1]}",
                       f"{x['palace_vi']} ({x['can_chi_vi']})", ", ".join(x["main_stars_vi"]) or "vô chính diệu"]
                      for x in r["timeline"]["tu_vi_dai_han"]]) + [""]
    if r["timeline"]["bat_tu_dai_van"]:
        out += ["### Đại vận Bát Tự (tuổi thực, ngày bắt đầu ước tính)", ""]
        out += _md_table(["Bắt đầu", "Tuổi", "Đại vận", "Thập thần can"],
                         [[x["approx_start_local"], f"{x['start_age_years']:.1f}", f"{x['vi']} ({x['han']})", x["ten_god_vi"]]
                          for x in r["timeline"]["bat_tu_dai_van"]]) + [""]

    out += ["## 5. Lời sách", "", "Nguyên văn Hán giữ nguyên; bản dịch Việt chưa được người hiệu đính.", ""]
    for c in r["cards"]:
        out += [f"**{c['why']}** · {c['page']} › {c['locator']}", "", f"> {c['quote']}", ">", f"> {c['vi']}", ""]

    if r["journal"]:
        out += ["## 6. Nhật ký đặt cạnh vận hạn", "",
                "Chỉ đặt cạnh nhau để tự quan sát; không chấm điểm, không suy ra nguyên nhân, không dùng để đoán.", ""]
        rows = []
        for j in r["journal"]:
            t, b = j.get("tu_vi") or {}, j.get("bat_tu") or {}
            rows.append([j["date"], j["text"] + (f" [{', '.join(j['tags'])}]" if j["tags"] else ""),
                         b.get("dayun", ""), b.get("liunian", ""),
                         f"{t.get('dai_han', '')}; tiểu hạn {t.get('tieu_han', '')}" if t else ""])
        out += _md_table(["Ngày", "Sự kiện", "Đại vận", "Lưu niên", "Tử Vi (đại hạn; tiểu hạn)"], rows) + [""]

    out += ["## 7. Lưu ý và ranh giới", ""] + [f"- {w}" for w in r["warnings"]]
    out += ["- Tất cả là quy tắc truyền thống (TRADITIONAL_RULE): không có khẳng định thực nghiệm hay dự đoán.", ""]
    return "\n".join(out)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True, help="hồ sơ JSON ('-' = stdin)")
    ap.add_argument("--output", help="file đầu ra (mặc định stdout)")
    ap.add_argument("--format", choices=("md", "json"), default="md")
    a = ap.parse_args(argv)
    try:
        text = sys.stdin.read() if a.input == "-" else Path(a.input).read_text(encoding="utf-8")
        result = run(json.loads(text))
    except (OSError, ValueError) as exc:
        result = {"ok": False, "schema": SCHEMA, "error": {"code": "INVALID_INPUT", "message": str(exc)}, "ask_user": []}
    out = json.dumps(result, ensure_ascii=False, indent=2, default=str) if a.format == "json" else render_md(result)
    if a.output:
        Path(a.output).parent.mkdir(parents=True, exist_ok=True)
        Path(a.output).write_text(out if out.endswith("\n") else out + "\n", encoding="utf-8")
    else:
        print(out)
    return 0 if result.get("ok") else 2


if __name__ == "__main__":
    sys.exit(main())
