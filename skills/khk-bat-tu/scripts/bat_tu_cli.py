#!/usr/bin/env python3
"""KHK Bát Tự CLI: tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên,
nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát.

Model KHÔNG tự tính. Viết JSON đầu vào, chạy script, chỉ giải thích những gì output có.

    echo '{"birth_time":"1990-05-15 14:30","sex":"nam","query_year":2026}' \
      | python skills/khk-bat-tu/scripts/bat_tu_cli.py --input -

Nguyên tắc KHK:
- Lịch (tiết khí, tứ trụ, số ngày tới tiết) lấy từ skills/khk-lich (JPL DE440s).
- Thập thần, nguyệt lệnh, cường nhược, đại vận, hành vận gọi đúng operator Bát Tự của engine
  (Run22504-28104), kiểm sha256 theo CHECKSUMS_FULL_RUN42854 trước khi nạp.
- Không có "dụng thần phổ quát": cường nhược và hỷ kỵ chỉ có khi người dùng/thầy khai rõ.
- Nạp âm, trường sinh, tuần không, hợp xung hình hại, thần sát: bo_sung.py, chép theo Tam Mệnh Thông Hội
  quyển 1 đến 3; chỉ nêu an ở đâu, không phán cát hung.
- Output là TRADITIONAL_RULE; không predictive_claim. Không ghi bytecode vào artifact/.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True  # artifact/ niêm phong bằng checksum

import argparse
import hashlib
import importlib.util
import json
import os
import re
from datetime import datetime, timedelta
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(REPO / "skills" / "khk-lich" / "scripts"))
import khk_lich as L  # noqa: E402

sys.path.insert(0, str(HERE))
import bo_sung as BS  # noqa: E402

SCHEMA = "KHK_BAT_TU_CLI_V1"
ENGINE_RUN = 42854
DEFAULT_ENGINE = REPO / "artifact" / "ENGINE"
ENGINE_MODULES = {
    "ten_gods": "CURRENT_RUN22504/BAZI/ten_gods_e2.py",
    "month_command": "CURRENT_RUN22554/BAZI/month_command_e2.py",
    "strength": "CURRENT_RUN22604/BAZI/strength_profile_e2.py",
    "router": "CURRENT_RUN22704/BAZI/profile_router_e2.py",
    "envelope": "CURRENT_RUN22754/BAZI/personal_envelope_e2.py",
    "dayun_start": "CURRENT_RUN27954/BAZI/dayun_start_k2.py",
    "dayun_pillars": "CURRENT_RUN28004/BAZI/dayun_pillars_k2.py",
    "xingyun": "CURRENT_RUN28054/BAZI/xingyun_profile_k2.py",
    "overlay": "CURRENT_RUN28104/BAZI/dayun_liunian_overlay_k2.py",
}

# 淵海子平「又地支藏遁歌」: 子宫癸水在其中，丑癸辛金己土同；寅宫甲木兼丙戊，卯宫乙木独相逢。
# 辰藏乙戊三分癸，巳中庚金丙戊丛；午宫丁火并己土，未宫乙己丁共宗。
# 申位庚金壬水戊，酉宫辛金独丰隆；戌宫辛金及丁戊，亥藏壬甲是真踪。
# Thứ tự dưới đây: bản khí (cùng hành với địa chi) đứng đầu, rồi các khí còn lại theo thứ tự trong bài ca.
HIDDEN_STEMS = {
    "子": ("癸",), "丑": ("己", "癸", "辛"), "寅": ("甲", "丙", "戊"), "卯": ("乙",),
    "辰": ("戊", "乙", "癸"), "巳": ("丙", "庚", "戊"), "午": ("丁", "己"), "未": ("己", "乙", "丁"),
    "申": ("庚", "壬", "戊"), "酉": ("辛",), "戌": ("戊", "辛", "丁"), "亥": ("壬", "甲"),
}
HIDDEN_SOURCE = {"source_id": "yuanhai_ziping", "section": "又地支藏遁歌",
                 "main_qi_rule": "bản khí = tàng can cùng hành với địa chi (quy ước KHK, cần đối chiếu Tử Bình Chân Thuyên)"}
BRANCH_ELEMENT = dict(zip(L.BRANCHES, ["WATER", "EARTH", "WOOD", "WOOD", "EARTH", "FIRE",
                                        "FIRE", "EARTH", "METAL", "METAL", "EARTH", "WATER"]))
ELEMENT_VI = {"WOOD": "Mộc", "FIRE": "Hỏa", "EARTH": "Thổ", "METAL": "Kim", "WATER": "Thủy"}
TEN_GOD_VI = {"比肩": "Tỷ Kiên", "劫財": "Kiếp Tài", "食神": "Thực Thần", "傷官": "Thương Quan",
              "偏財": "Thiên Tài", "正財": "Chính Tài", "七殺": "Thất Sát", "正官": "Chính Quan",
              "偏印": "Thiên Ấn", "正印": "Chính Ấn"}
SEX_MAP = {"nam": "MALE", "male": "MALE", "m": "MALE", "nữ": "FEMALE", "nu": "FEMALE", "female": "FEMALE", "f": "FEMALE"}
STRENGTH_STATES = {"STRONG", "WEAK", "EXTREME_STRONG", "EXTREME_WEAK"}
TROPICAL_YEAR_DAYS = 365.2422
NEAR_JIE_SECONDS = 2 * 3600


class InputError(Exception):
    def __init__(self, code: str, message: str, ask_user: list[str] | None = None):
        super().__init__(message)
        self.code, self.message, self.ask_user = code, message, ask_user or []


# --------------------------------------------------------------------------- engine

def load_engine(engine_dir: Path) -> dict[str, Any]:
    sums = engine_dir / "META" / f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"
    if not sums.is_file():
        raise InputError("ENGINE_NOT_FOUND", f"thiếu {sums}; đặt KHK_ENGINE_DIR trỏ tới artifact/ENGINE")
    expected = {}
    for line in sums.read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?\./(.+)$", line.strip())
        if m:
            expected[m.group(2)] = m.group(1).lower()
    mods: dict[str, Any] = {}
    for key, rel in ENGINE_MODULES.items():
        p = engine_dir / rel
        if rel not in expected or not p.is_file() or hashlib.sha256(p.read_bytes()).hexdigest() != expected[rel]:
            raise InputError("BOOT_INTEGRITY_FAIL_ENGINE", f"checksum operator engine không khớp: {rel}")
        spec = importlib.util.spec_from_file_location(f"khk_bazi_{key}", p)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)  # type: ignore[union-attr]
        mods[key] = mod
    return mods


# --------------------------------------------------------------------------- input

def normalize(raw: dict[str, Any]) -> dict[str, Any]:
    ask: list[str] = []
    bt = raw.get("birth_time")
    try:
        birth = datetime.strptime(str(bt), "%Y-%m-%d %H:%M") if bt else None
    except ValueError:
        raise InputError("BIRTH_TIME_INVALID", "birth_time phải dạng YYYY-MM-DD HH:MM (giờ đồng hồ nơi sinh)",
                         ["Anh/chị sinh ngày giờ nào (dương lịch, giờ đồng hồ nơi sinh)?"])
    if birth is None:
        ask.append("Anh/chị sinh ngày giờ nào (dương lịch, giờ đồng hồ nơi sinh)?")
    if raw.get("calendar_type", "solar") != "solar":
        raise InputError("SOLAR_DATE_REQUIRED", "Bát Tự cần ngày dương lịch; đổi âm sang dương bằng skill khk-tu-vi trước",
                         ["Anh/chị có ngày dương lịch không? Nếu chỉ có ngày âm, em đổi trước rồi lập."])
    sex = SEX_MAP.get(str(raw.get("sex", raw.get("gender", ""))).strip().lower())
    if not sex:
        ask.append("Giới tính để tính chiều đại vận: nam hay nữ?")
    if ask:
        raise InputError("MISSING_REQUIRED_INPUT", "thiếu dữ kiện bắt buộc", ask)
    offset = raw.get("utc_offset")
    if offset is None and birth.year < L.DEFAULT_TZ_FROM_YEAR:
        raise InputError("UTC_OFFSET_REQUIRED", "sinh trước 1976 cần khai múi giờ",
                         ["Sinh ở đâu và khi đó dùng giờ nào? (miền Nam trước 6/1975 thường là UTC+8, miền Bắc UTC+7)"])
    if birth.hour == 23 and raw.get("late_zi_rule") not in ("next_day", "same_day"):
        raise InputError("LATE_ZI_RULE_REQUIRED", "sinh từ 23:00 tới 23:59 thì cần chọn cách tính ngày: sang hôm sau hay giữ ngày cũ",
                         ["Sinh từ 23:00 tới 23:59: tính trụ ngày sang hôm sau (next_day) hay giữ ngày dương lịch đó (same_day)?"])
    qy = raw.get("query_year")
    if qy is not None and not (L.MIN_YEAR <= int(qy) <= L.MAX_YEAR - 1):
        raise InputError("QUERY_YEAR_OUT_OF_RANGE", f"query_year trong {L.MIN_YEAR}-{L.MAX_YEAR - 1}")
    strength = raw.get("strength_state")
    if strength is not None and strength not in STRENGTH_STATES:
        raise InputError("STRENGTH_STATE_INVALID", f"strength_state là một trong {sorted(STRENGTH_STATES)}")
    xiji = raw.get("natal_xiji")
    if xiji is not None and not (isinstance(xiji, dict) and xiji.get("profile_id")):
        raise InputError("NATAL_XIJI_INVALID", "natal_xiji cần profile_id, favorable_tokens, unfavorable_tokens")
    return {"birth": birth, "sex": sex, "utc_offset": float(offset) if offset is not None else None,
            "late_zi_rule": raw.get("late_zi_rule") if birth.hour == 23 else None,
            "query_year": int(qy) if qy is not None else None, "strength_state": strength, "natal_xiji": xiji}


# --------------------------------------------------------------------------- build

def _tg(eng, day_stem: str, stem: str) -> dict:
    g = eng["ten_gods"].ten_god(day_stem, stem)
    return {"han": g, "vi": TEN_GOD_VI[g]}


def _tokens(ganzhi: str, day_stem: str, eng) -> list[str]:
    s, b = ganzhi[0], ganzhi[1]
    el = eng["ten_gods"].STEMS[s][0]
    return [s, b, ganzhi, el, BRANCH_ELEMENT[b], eng["ten_gods"].ten_god(day_stem, s)]


def build(raw: dict[str, Any], engine_dir: Path) -> dict[str, Any]:
    n = normalize(raw)
    eng = load_engine(engine_dir)
    try:
        chart = L.four_pillars(n["birth"], n["utc_offset"], n["late_zi_rule"])
        jie = L.days_to_relevant_jie(n["birth"], n["sex"], n["utc_offset"])
    except L.LichError as e:
        raise InputError(e.code, str(e))
    P = chart["pillars"]
    day_stem = P["day"]["stem"]
    warnings: list[str] = []

    pillars = {}
    visible_tg = []
    for key in ("year", "month", "day", "hour"):
        p = P[key]
        hidden = [{"stem": h, "element": ELEMENT_VI[eng["ten_gods"].STEMS[h][0]], "ten_god": _tg(eng, day_stem, h),
                   "main_qi": i == 0,
                   "revealed": h in {P[k]["stem"] for k in ("year", "month", "day", "hour")}}
                  for i, h in enumerate(HIDDEN_STEMS[p["branch"]])]
        entry = {"ganzhi": p["han"], "vi": p["vi"], "stem": p["stem"], "branch": p["branch"],
                 "stem_element": ELEMENT_VI[eng["ten_gods"].STEMS[p["stem"]][0]],
                 "branch_element": ELEMENT_VI[BRANCH_ELEMENT[p["branch"]]], "hidden_stems": hidden}
        if key == "day":
            entry["stem_ten_god"] = {"han": "日主", "vi": "Nhật chủ"}
        else:
            entry["stem_ten_god"] = _tg(eng, day_stem, p["stem"])
            visible_tg.append(entry["stem_ten_god"]["han"])
        pillars[key] = entry

    extra = BS.enrich(pillars)
    for key in ("year", "month", "day", "hour"):
        pillars[key].update(extra["pillars"][key])

    # Nguyệt lệnh: bản khí chi tháng.
    month_main = HIDDEN_STEMS[P["month"]["branch"]][0]
    month_tg = eng["ten_gods"].ten_god(day_stem, month_main)
    month_cmd = eng["month_command"].assess(month_tg, visible_tg)
    month_cmd["month_main_qi"] = month_main
    month_cmd["present_basis"] = "thập thần các can lộ (năm, tháng, giờ)"

    # Đếm hành thô: 4 can + bản khí 4 chi (dữ kiện, không phải phán cường nhược).
    tally = {v: 0 for v in ELEMENT_VI.values()}
    for key in ("year", "month", "day", "hour"):
        tally[pillars[key]["stem_element"]] += 1
        tally[ELEMENT_VI[eng["ten_gods"].STEMS[HIDDEN_STEMS[P[key]["branch"]][0]][0]]] += 1

    strength = eng["strength"].assess_strength(n["strength_state"] or "UNRESOLVED")
    strength["state_source"] = "USER_DECLARED" if n["strength_state"] else "NOT_DETERMINED_BY_KHK"

    # Đại vận.
    start = eng["dayun_start"].start_age(jie["days_to_relevant_jie"], jie["year_polarity"], n["sex"])
    seq = eng["dayun_pillars"].progress(P["month"]["han"], start["direction"], 8)
    age0 = start["start_age_years"]
    birth_utc = datetime.strptime(chart["utc"], "%Y-%m-%dT%H:%M:%SZ")
    offset = chart["input"]["utc_offset"]

    def at_age(age: float) -> datetime:
        return birth_utc + timedelta(hours=offset) + timedelta(days=age * TROPICAL_YEAR_DAYS)

    dayun = []
    for i, gz in enumerate(seq["pillars"]):
        a = age0 + 10 * i
        s, b = gz[0], gz[1]
        dayun.append({"index": i + 1, "ganzhi": gz,
                      "vi": f"{L.STEMS_VI[L.STEMS.index(s)]} {L.BRANCHES_VI[L.BRANCHES.index(b)]}",
                      "stem_ten_god": _tg(eng, day_stem, s), "nap_am": BS.nap_am(gz),
                      "truong_sinh": BS.truong_sinh(day_stem, b), "start_age_years": round(a, 4),
                      "approx_start_local": at_age(a).strftime("%Y-%m-%d")})
    yrs = int(age0)
    months = (age0 - yrs) * 12
    dayun_info = {"profile": start["profile"], "direction": start["direction"],
                  "relevant_jie": jie["relevant_jie"], "days_to_relevant_jie": round(jie["days_to_relevant_jie"], 6),
                  "start_age_years": round(age0, 6), "start_age_vi": f"{yrs} tuổi {months:.1f} tháng (tuổi thực)",
                  "rounding_policy": start["rounding_policy"], "rule": "三日折一年 (Uyên Hải); 1 ngày = 4 tháng",
                  "pillars": dayun}

    out: dict[str, Any] = {
        "ok": True, "schema": SCHEMA,
        "normalized_input": {"birth_time": chart["input"]["local"], "utc_offset": offset, "sex": n["sex"],
                             "late_zi_rule": n["late_zi_rule"], "query_year": n["query_year"]},
        "day_master": {"stem": day_stem, "element": pillars["day"]["stem_element"],
                       "polarity": "Dương" if L.STEMS.index(day_stem) % 2 == 0 else "Âm"},
        "pillars": pillars,
        "month_command": month_cmd,
        "element_tally_raw": {"basis": "4 can + bản khí 4 chi, mỗi chữ 1", "counts": tally,
                              "note": "đếm thô để tham khảo, KHÔNG phải kết luận vượng nhược"},
        "strength": strength,
        "tuan_khong": extra["tuan_khong"],
        "relations": extra["relations"],
        "than_sat": extra["than_sat"],
        "than_sat_tham_khao": extra["than_sat_tham_khao"],
        "dayun": dayun_info,
        "jie_context": chart["jie"],
    }

    # Lưu niên.
    if n["query_year"]:
        qy = n["query_year"]
        lichun = next(t for t in L.terms_in_year(qy) if t.longitude == 315)
        gz_idx = (qy - 4) % 60
        gz = L.STEMS[gz_idx % 10] + L.BRANCHES[gz_idx % 12]
        mid = datetime(qy, 7, 1)
        current = None
        for d in dayun:
            if datetime.strptime(d["approx_start_local"], "%Y-%m-%d") <= mid:
                current = d
        liunian = {"year": qy, "ganzhi": gz, "starts_at_lichun_local": lichun.to_dict(offset)["local"],
                   "stem_ten_god": _tg(eng, day_stem, gz[0]),
                   "nap_am": BS.nap_am(gz), "truong_sinh": BS.truong_sinh(day_stem, gz[1]),
                   "relations": BS.relations_with("liunian", gz, pillars),
                   "than_sat_hits": BS.than_sat_hits_for(gz, pillars),
                   "dayun_in_effect_mid_year": current["ganzhi"] if current else "BEFORE_FIRST_DAYUN"}
        if current:
            liunian["dayun_relations"] = BS.relations_with("dayun", current["ganzhi"], pillars)
            liunian["dayun_than_sat_hits"] = BS.than_sat_hits_for(current["ganzhi"], pillars)
        if n["natal_xiji"]:
            dy_eval = (eng["xingyun"].evaluate(_tokens(current["ganzhi"], day_stem, eng), n["natal_xiji"])
                       if current else {"state": "UNRESOLVED"})
            ln_eval = eng["xingyun"].evaluate(_tokens(gz, day_stem, eng), n["natal_xiji"])
            liunian["xingyun"] = {"dayun": dy_eval, "liunian": ln_eval,
                                  "overlay": eng["overlay"].overlay(dy_eval, ln_eval),
                                  "xiji_source": "USER_DECLARED"}
        else:
            liunian["xingyun"] = {"state": "UNRESOLVED_NATAL_XIJI",
                                  "note": "KHK không tự định hỷ kỵ, dụng thần; chỉ tính khi người xem hoặc thầy khai (natal_xiji)"}
        out["liunian"] = liunian

    profiles = [{"profile": "YUANHAI_TENGOD_V1", "state": "COMPUTED"}, month_cmd,
                strength, {"profile": start["profile"], "state": start["state"]}]
    out["reading_envelope"] = eng["envelope"].build(profiles)
    out["profile_composition"] = eng["router"].compose(profiles)

    prev_utc = datetime.strptime(chart["jie"]["previous"]["utc"], "%Y-%m-%dT%H:%M:%SZ")
    next_utc = datetime.strptime(chart["jie"]["next"]["utc"], "%Y-%m-%dT%H:%M:%SZ")
    if min((birth_utc - prev_utc).total_seconds(), (next_utc - birth_utc).total_seconds()) < NEAR_JIE_SECONDS:
        warnings.append("BORN_NEAR_JIE: sinh cách giờ giao tiết chưa tới 2 giờ; giờ sinh lệch một chút là trụ tháng có thể đổi "
                        "(cả trụ năm, nếu tiết đó là Lập Xuân)")
    if "PROFILE_REQUIRES_DETAILED_RULE_BODY" in month_cmd["signals"]:
        warnings.append("MONTH_COMMAND_RULE_BODY_PENDING: KHK chưa có quy tắc chi tiết cho nguyệt lệnh "
                        f"{month_tg}; chỉ nêu dữ kiện, không luận thành cách hay phá cách")
    elif not month_cmd["signals"]:
        warnings.append(f"MONTH_COMMAND_NO_SIGNAL: với nguyệt lệnh {month_tg}, các can hiện trên bốn trụ không khớp quy tắc "
                        "thành cách hay phá cách nào KHK đang có")
    warnings.append("TRUE_SOLAR_TIME_NOT_APPLIED: dùng giờ đồng hồ nơi sinh, chưa chỉnh theo giờ Mặt Trời thực")
    out["warnings"] = warnings
    out["ruleset"] = {"calendar_profile": L.PROFILE_ID, "hidden_stems": HIDDEN_SOURCE,
                      "year_boundary": "立春", "month_boundary": "節", "hour_boundary": "23:00 mở giờ Tý",
                      "dayun_start_profile": start["profile"],
                      "bo_sung": {"profile": extra["profile"], "source": extra["source"], "variants": extra["variants"],
                                  "not_placed": extra["not_placed"]}}
    out["boundaries"] = {"rule_type": "TRADITIONAL_RULE", "predictive_claim": False, "empirical_claim": False,
                         "universal_useful_god": False, "majority_vote": False}
    out["engine_integrity"] = {"checksum_file": f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256",
                               "verified_modules": list(ENGINE_MODULES.values())}
    return out


def run(raw: dict[str, Any], engine_dir: Path | None = None) -> dict[str, Any]:
    engine_dir = Path(engine_dir or os.environ.get("KHK_ENGINE_DIR") or DEFAULT_ENGINE)
    try:
        return build(raw, engine_dir)
    except InputError as exc:
        return {"ok": False, "schema": SCHEMA, "error": {"code": exc.code, "message": exc.message},
                "ask_user": exc.ask_user}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True, help="file JSON ('-' = stdin)")
    ap.add_argument("--output", help="file JSON đầu ra (mặc định stdout)")
    ap.add_argument("--engine-dir", help="đường dẫn artifact/ENGINE")
    a = ap.parse_args(argv)
    try:
        text = sys.stdin.read() if a.input == "-" else Path(a.input).read_text(encoding="utf-8")
        raw = json.loads(text)
        if not isinstance(raw, dict):
            raise ValueError("JSON đầu vào phải là object")
    except (OSError, ValueError) as exc:
        result = {"ok": False, "schema": SCHEMA, "error": {"code": "INVALID_INPUT", "message": str(exc)}, "ask_user": []}
    else:
        result = run(raw, Path(a.engine_dir) if a.engine_dir else None)
    out = json.dumps(result, ensure_ascii=False, indent=2)
    if a.output:
        Path(a.output).parent.mkdir(parents=True, exist_ok=True)
        Path(a.output).write_text(out + "\n", encoding="utf-8")
    else:
        print(out)
    return 0 if result.get("ok") else 2


if __name__ == "__main__":
    raise SystemExit(main())
