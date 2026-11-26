#!/usr/bin/env python3
"""KHK Mai Hoa Dịch Số CLI: khởi quẻ theo 梅花易數 (năm tháng ngày giờ, hoặc theo số), thể dụng, hỗ, biến.

    echo '{"question":"…","method":"time","cast_time":"2026-11-22 09:30"}' \
      | python skills/khk-mai-hoa/scripts/mai_hoa_cli.py --input -

Nguyên tắc KHK:
- Phép khởi quẻ theo nguyên văn 梅花易數 (Wikisource); số quẻ năm tháng ngày giờ gọi operator engine
  MEIHUA_TIME_NUMBER_DIGITAL_WITNESS_V1, quan hệ thể dụng gọi MEIHUA_BODY_USE_WUXING_V1 (kiểm checksum).
- Ngày âm lịch theo lịch Việt Nam (UTC+7) của skills/khk-tu-vi; tháng nhuận chưa có quy ước nguồn → hỏi lại.
- Không phán cát hung; không ghi bytecode vào artifact/.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import argparse
import json
from datetime import datetime, timedelta
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
for p in (REPO / "skills" / "khk-luc-hao" / "scripts", REPO / "skills" / "khk-lich" / "scripts",
          REPO / "skills" / "khk-tu-vi" / "scripts"):
    sys.path.insert(0, str(p))
import khk_dich as D  # noqa: E402
import khk_lich as L  # noqa: E402
import vn_lunar  # noqa: E402

SCHEMA = "KHK_MAI_HOA_CLI_V1"
TIME_PROFILE = "MEIHUA_TIME_NUMBER_DIGITAL_WITNESS_V1"
# Quan hệ của một quái (dụng, hỗ, biến) đối với Thể; nhãn Hán theo operator engine.
RELATION_VI = {"比和": "cùng hành với Thể (tỷ hòa)", "用生體": "sinh cho Thể", "體生用": "được Thể sinh (Thể bị hao)",
               "體克用": "bị Thể khắc", "用克體": "khắc Thể"}
# 梅花易數 (trang chính): 體之氣宜盛不宜衰，盛者如春震巽木，秋乾兌金，夏離火，冬坎水，四季之月坤艮土是也。
# 衰者如春坤艮土，秋震巽木，夏乾兌金，冬離火，四季月坎水也。
SEASON_BY_MONTH_BRANCH = {"寅": "春", "卯": "春", "巳": "夏", "午": "夏", "申": "秋", "酉": "秋",
                          "亥": "冬", "子": "冬", "辰": "四季", "未": "四季", "戌": "四季", "丑": "四季"}
SEASON_VI = {"春": "mùa xuân", "夏": "mùa hạ", "秋": "mùa thu", "冬": "mùa đông", "四季": "tháng tứ quý"}
QI_VI = {"盛": "thịnh (盛)", "衰": "suy (衰)", "NOT_LISTED": "sách không xếp vào thịnh hay suy"}
QI_STRONG = {"春": "WOOD", "夏": "FIRE", "秋": "METAL", "冬": "WATER", "四季": "EARTH"}
QI_WEAK = {"春": "EARTH", "夏": "METAL", "秋": "WOOD", "冬": "FIRE", "四季": "WATER"}


def _mod1(n: int, m: int) -> int:
    return (int(n) - 1) % m + 1


def _trigram_info(name: str) -> dict[str, Any]:
    t = D.TRIGRAMS[name]
    return {"han": name, "vi": t["vi"], "number": t["xiantian"], "element": t["element"],
            "element_vi": D.ELEMENT_VI[t["element"]], "image": t["image"]}


def _parse_time(raw: dict[str, Any]) -> tuple[datetime, dict[str, Any]]:
    ct = raw.get("cast_time")
    if not ct:
        raise D.DichError("CAST_TIME_REQUIRED", "cần thời điểm khởi quẻ",
                          ["Anh/chị khởi quẻ (hoặc gặp sự việc) lúc nào: ngày giờ dương lịch, giờ đồng hồ nơi đó?"])
    try:
        local = datetime.strptime(str(ct), "%Y-%m-%d %H:%M")
    except ValueError:
        raise D.DichError("CAST_TIME_INVALID", "cast_time phải dạng YYYY-MM-DD HH:MM")
    try:
        fp = L.four_pillars(local, raw.get("utc_offset"), raw.get("late_zi_rule"))
    except L.LichError as exc:
        ask = {"LATE_ZI_RULE_REQUIRED": ["Giờ từ 23:00 tới 23:59: tính sang ngày hôm sau (next_day) hay giữ ngày cũ (same_day)?"],
               "UTC_OFFSET_REQUIRED": ["Ở múi giờ nào (UTC+7, UTC+8…)?"]}.get(exc.code, [])
        raise D.DichError(exc.code, str(exc), ask)
    return local, fp


def _time_numbers(raw: dict[str, Any], local: datetime, eng: dict) -> dict[str, Any]:
    """年以子年起一數…月以正月起一數…日以初一起一數…時以子時起一數 (梅花易數)."""
    civil = local.date() + timedelta(days=1) if (local.hour == 23 and raw.get("late_zi_rule") == "next_day") else local.date()
    try:
        lu = vn_lunar.solar_to_lunar(civil.day, civil.month, civil.year)
    except vn_lunar.CalendarRangeError as exc:
        raise D.DichError("CALENDAR_OUT_OF_RANGE", str(exc))
    if lu.is_leap and not raw.get("leap_month_number"):
        raise D.DichError("LEAP_MONTH_RULE_REQUIRED",
                          "ngày rơi vào tháng nhuận; 梅花易數 không nói số tháng nhuận tính thế nào",
                          ["Ngày này thuộc tháng nhuận. Anh/chị muốn tính số tháng theo tháng chính trước nó (vd nhuận 4 → 4) "
                           "hay theo tháng sau (5)? Nếu theo thầy hay phần mềm nào thì theo cách đó."])
    year_num = D.BRANCHES.index(lu.year_branch) + 1
    hour_branch = D.BRANCHES[((local.hour + 1) // 2) % 12]
    hour_num = D.BRANCHES.index(hour_branch) + 1
    month = int(raw["leap_month_number"]) if raw.get("leap_month_number") else lu.month
    r = eng["meihua_number"].compute(year_num, month, lu.day, hour_num, TIME_PROFILE)
    if r.get("status") != "RESOLVED_PROFILE_SPECIFIC":
        raise D.DichError("ENGINE_PROFILE_BLOCKED", str(r))
    return {
        "lunar": {"year": lu.year, "year_branch": lu.year_branch, "month": lu.month, "day": lu.day, "is_leap": lu.is_leap},
        "numbers": {"year": year_num, "month": month, "day": lu.day, "hour": hour_num, "hour_branch": hour_branch,
                    "upper_sum": year_num + month + lu.day, "total": year_num + month + lu.day + hour_num},
        "upper": r["upper"], "lower": r["lower"], "moving_line": r["moving_line"], "profile": r["profile"],
    }


def _declared_numbers(raw: dict[str, Any], eng: dict) -> dict[str, Any]:
    """Người dùng khai sẵn năm (chi), tháng, ngày âm lịch và giờ (chi), như các ví dụ trong sách."""
    d = raw.get("lunar_declared") or {}
    yb, hb = str(d.get("year_branch", "")), str(d.get("hour_branch", ""))
    try:
        month, day = int(d.get("month")), int(d.get("day"))
    except (TypeError, ValueError):
        month = day = 0
    if yb not in D.BRANCHES or hb not in D.BRANCHES or not 1 <= month <= 12 or not 1 <= day <= 30:
        raise D.DichError("LUNAR_DECLARED_INVALID", "lunar_declared cần year_branch, month (1-12), day (1-30), hour_branch")
    y, h = D.BRANCHES.index(yb) + 1, D.BRANCHES.index(hb) + 1
    r = eng["meihua_number"].compute(y, month, day, h, TIME_PROFILE)
    return {"lunar": {"year_branch": yb, "month": month, "day": day, "source": "USER_DECLARED"},
            "numbers": {"year": y, "month": month, "day": day, "hour": h, "hour_branch": hb,
                        "upper_sum": y + month + day, "total": y + month + day + h},
            "upper": r["upper"], "lower": r["lower"], "moving_line": r["moving_line"], "profile": r["profile"]}


def _count_numbers(raw: dict[str, Any], local: datetime | None) -> dict[str, Any]:
    """物數/聲音: số thứ nhất làm quẻ trên; số thứ hai (hoặc số giờ) làm quẻ dưới; tổng chia 6 lấy hào động."""
    nums = raw.get("numbers")
    if not isinstance(nums, list) or not 1 <= len(nums) <= 2 or not all(isinstance(n, int) and n > 0 for n in nums):
        raise D.DichError("NUMBERS_INVALID", "numbers là [a] (ghép số giờ) hoặc [a, b], số nguyên dương",
                          ["Anh/chị lấy số nào để khởi quẻ (đếm vật, số tiếng, số nét…)? Một số thì em ghép với giờ."])
    a = nums[0]
    if len(nums) == 2:
        b, basis = nums[1], "NUMBER_PAIR"
    else:
        if local is None:
            raise D.DichError("CAST_TIME_REQUIRED", "một số thì cần giờ khởi quẻ để làm quẻ dưới",
                              ["Anh/chị khởi quẻ lúc mấy giờ?"])
        b, basis = D.BRANCHES.index(D.BRANCHES[((local.hour + 1) // 2) % 12]) + 1, "NUMBER_PLUS_HOUR"
    return {"numbers": {"a": a, "b": b, "total": a + b, "basis": basis},
            "upper": _mod1(a, 8), "lower": _mod1(b, 8), "moving_line": _mod1(a + b, 6),
            "profile": "MEIHUA_COUNT_NUMBER_V1 (梅花易數: 以所值之時數作下卦，併卦數時數總除取爻)"}


def build(raw: dict[str, Any], engine_dir: str | None = None) -> dict[str, Any]:
    if not isinstance(raw, dict):
        raise D.DichError("INVALID_INPUT", "input phải là JSON object")
    if not str(raw.get("question", "")).strip():
        raise D.DichError("QUESTION_REQUIRED", "cần việc muốn xem",
                          ["Anh/chị muốn xem việc gì? Sách dạy: 不動不占，不因事不占 — có việc, có động mới xem."])
    method = raw.get("method")
    if method not in ("time", "numbers"):
        raise D.DichError("METHOD_REQUIRED", "method là 'time' (năm tháng ngày giờ) hoặc 'numbers' (theo số đếm)",
                          ["Anh/chị muốn khởi quẻ theo thời điểm (năm tháng ngày giờ) hay theo một con số đếm được?"])
    eng = D.load_engine(engine_dir)
    local, fp = (None, None)
    declared = method == "time" and raw.get("lunar_declared")
    if (method == "time" and not declared) or raw.get("cast_time"):
        local, fp = _parse_time(raw)
    if declared:
        cast = _declared_numbers(raw, eng)
    else:
        cast = _time_numbers(raw, local, eng) if method == "time" else _count_numbers(raw, local)

    upper, lower = D.TRIGRAM_BY_NUMBER[cast["upper"]], D.TRIGRAM_BY_NUMBER[cast["lower"]]
    bits = list(D.TRIGRAMS[lower]["bits"] + D.TRIGRAMS[upper]["bits"])
    mv = cast["moving_line"]
    changed_bits = list(bits)
    changed_bits[mv - 1] = 1 - changed_bits[mv - 1]
    main, changed = D.hexagram(bits, eng), D.hexagram(changed_bits, eng)

    # 凡上下二卦無動爻者為體，有動爻者為用
    body, use = (upper, lower) if mv <= 3 else (lower, upper)
    changed_use = D.TRIGRAM_BY_BITS[tuple(changed_bits[:3])] if mv <= 3 else D.TRIGRAM_BY_BITS[tuple(changed_bits[3:])]
    # 互卦以重卦去了初爻及第六爻…又云：乾坤無互，互其變卦。
    mutual_src = changed_bits if main["name"] in ("乾爲天", "坤爲地") else bits
    mb = D.mutual(mutual_src)
    mutual_lower, mutual_upper = D.TRIGRAM_BY_BITS[mb[:3]], D.TRIGRAM_BY_BITS[mb[3:]]

    def rel(other: str) -> dict[str, Any]:
        r = eng["meihua_body_use"].relation(D.TRIGRAMS[body]["xiantian"], D.TRIGRAMS[other]["xiantian"])
        return {"trigram": _trigram_info(other), "relation": r["relation"], "relation_vi": RELATION_VI[r["relation"]],
                "engine_tendency": r["traditional_tendency"]}

    relations = {"use": rel(use), "mutual_upper": rel(mutual_upper), "mutual_lower": rel(mutual_lower),
                 "changed": rel(changed_use)}
    body_el = D.TRIGRAMS[body]["element"]
    party = {"body_party": sum(D.TRIGRAMS[t]["element"] == body_el for t in (mutual_upper, mutual_lower, changed_use)),
             "use_party": sum(D.TRIGRAMS[t]["element"] == D.TRIGRAMS[use]["element"] for t in (mutual_upper, mutual_lower, changed_use))}

    season = None
    if fp:
        s = SEASON_BY_MONTH_BRANCH[fp["pillars"]["month"]["branch"]]
        qi = "盛" if QI_STRONG[s] == body_el else ("衰" if QI_WEAK[s] == body_el else "NOT_LISTED")
        season = {"month_branch": fp["pillars"]["month"]["branch"], "season": s, "season_vi": SEASON_VI[s],
                  "body_qi": qi, "basis": "nguyệt kiến theo tiết (khk-lich); sách chỉ nói xuân/hạ/thu/đông/tứ quý"}

    warnings = []
    if method == "time" and not declared:
        warnings.append("LUNAR_CALENDAR_VN: ngày âm lịch tính theo lịch Việt Nam (UTC+7); ở vài năm, lịch Trung Quốc có thể lệch 1 ngày hoặc 1 tháng")
    if main["name"] in ("乾爲天", "坤爲地"):
        warnings.append("QIAN_KUN_NO_MUTUAL: sách nói quẻ Càn, quẻ Khôn không có quẻ hỗ (乾坤無互，互其變卦), nên quẻ hỗ lấy từ quẻ biến")
    if season and season["body_qi"] == "NOT_LISTED":
        warnings.append("BODY_QI_NOT_LISTED: sách chỉ kể những trường hợp khí của Thể thịnh hoặc suy; hành của quẻ Thể trong mùa này không thuộc hai nhóm đó")

    return {
        "ok": True, "schema": SCHEMA, "question": str(raw["question"]).strip(), "method": method,
        "cast": cast, "time": ({"cast_time": fp["input"]["local"], "day_ganzhi": fp["pillars"]["day"]["han"],
                                "month_ganzhi": fp["pillars"]["month"]["han"]} if fp else None),
        "main": {"name": main["name"], "name_vi": main["name_vi"], "bits": bits,
                 "upper": _trigram_info(upper), "lower": _trigram_info(lower)},
        "moving_line": mv,
        "mutual": {"upper": _trigram_info(mutual_upper), "lower": _trigram_info(mutual_lower),
                   "from": "changed" if mutual_src is changed_bits else "main",
                   "name": D.hexagram(list(mb), eng)["name"]},
        "changed": {"name": changed["name"], "name_vi": changed["name_vi"], "bits": changed_bits},
        "body": _trigram_info(body), "use": _trigram_info(use), "relations": relations, "party": party,
        "season": season,
        "ruleset": {"source_id": "meihua_yishu", "cast": cast["profile"], "body_use": "MEIHUA_BODY_USE_WUXING_V1",
                    "body_rule": "凡上下二卦無動爻者為體，有動爻者為用", "mutual_rule": "互卦以重卦去了初爻及第六爻；乾坤無互，互其變卦"},
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "auto_verdict": False, "predictive_claim": False,
                       "empirical_claim": False, "authorship_claim": False},
        "warnings": warnings,
    }


def run(raw: dict[str, Any], engine_dir: str | None = None) -> dict[str, Any]:
    try:
        return build(raw, engine_dir)
    except D.DichError as exc:
        return {"ok": False, "schema": SCHEMA, "error": {"code": exc.code, "message": exc.message}, "ask_user": exc.ask_user}


def render_text(r: dict[str, Any]) -> str:
    if not r.get("ok"):
        return f"Lỗi {r['error']['code']}: {r['error']['message']}\n" + "".join(f"- {q}\n" for q in r.get("ask_user", []))
    m, c, mu = r["main"], r["changed"], r["mutual"]
    out = [f"Hỏi: {r['question']}",
           f"Quẻ chủ {m['name']} ({m['name_vi']}), động hào {r['moving_line']} → quẻ biến {c['name']} ({c['name_vi']}); "
           f"hỗ {mu['upper']['han']}{mu['lower']['han']} ({mu['name']})",
           f"Thể: {r['body']['han']} {r['body']['vi']} ({r['body']['element_vi']}); Dụng: {r['use']['han']} {r['use']['vi']} ({r['use']['element_vi']})"]
    for k, lab in (("use", "Dụng"), ("mutual_upper", "Hỗ trên"), ("mutual_lower", "Hỗ dưới"), ("changed", "Biến")):
        x = r["relations"][k]
        out.append(f"  {lab}: {x['trigram']['han']} → {x['relation']}: {x['relation_vi']}")
    if r["season"]:
        out.append(f"Mùa: {r['season']['season_vi']}. Khí của quẻ Thể: {QI_VI.get(r['season']['body_qi'], r['season']['body_qi'])}")
    return "\n".join(out + [f"Ghi chú: {D.note_text(w)}" for w in r["warnings"]]) + "\n"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True, help="file JSON ('-' = stdin)")
    ap.add_argument("--output")
    ap.add_argument("--format", choices=("json", "text"), default="json")
    ap.add_argument("--engine-dir")
    a = ap.parse_args(argv)
    try:
        text = sys.stdin.read() if a.input == "-" else Path(a.input).read_text(encoding="utf-8")
        result = run(json.loads(text), a.engine_dir)
    except (OSError, ValueError) as exc:
        result = {"ok": False, "schema": SCHEMA, "error": {"code": "INVALID_INPUT", "message": str(exc)}, "ask_user": []}
    out = json.dumps(result, ensure_ascii=False, indent=2) if a.format == "json" else render_text(result)
    if a.output:
        Path(a.output).parent.mkdir(parents=True, exist_ok=True)
        Path(a.output).write_text(out + "\n", encoding="utf-8")
    else:
        print(out)
    return 0 if result.get("ok") else 2


if __name__ == "__main__":
    sys.exit(main())
