#!/usr/bin/env python3
"""KHK Lục Hào CLI: an quẻ theo 增刪卜易 (nạp giáp, thế ứng, lục thân, lục thần, nguyệt kiến, nhật thần,
tuần không, hào động và quẻ biến, phục thần). Model KHÔNG tự an quẻ.

    echo '{"question":"…","cast_time":"2026-11-22 09:30","lines":[7,8,9,7,6,8],"useful":"妻財"}' \
      | python skills/khk-luc-hao/scripts/luc_hao_cli.py --input -

Nguyên tắc KHK:
- Script chỉ an quẻ và rút tín hiệu theo quy tắc có nguồn; KHÔNG phán cát hung (auto_verdict = false).
- Dụng thần do người hỏi chọn (hoặc theo bảng 用神章 của engine khi khai question_category); không tự đoán.
- Lịch (nguyệt kiến theo tiết, can chi ngày) lấy từ skills/khk-lich. Không ghi bytecode vào artifact/.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import argparse
import json
from datetime import datetime
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(REPO / "skills" / "khk-lich" / "scripts"))
import khk_dich as D  # noqa: E402
import khk_lich as L  # noqa: E402

SCHEMA = "KHK_LUC_HAO_CLI_V1"
# Ghi chú nguồn (không phải cảnh báo lỗi): bảng nạp giáp do người chép Wikisource thêm vào đầu sách, nhưng được 10 sách cổ xác nhận
# (doi_chieu/nap_giap.md; nạp can đủ 8 quẻ và nạp chi hào sơ nhiều sách, nạp chi đủ 6 hào chỉ 增刪卜易).
NAJIA_EDITORIAL_LAYER_NOTE = (
    "NAJIA_EDITORIAL_LAYER: ghi chú nguồn, không phải lỗi. Bảng nạp giáp trong engine do người chép Wikisource thêm vào đầu sách, "
    "đã so với 八卦各宮全圖 và khớp cả 64 quẻ (trừ 5 chỗ chép lỗi), và được 10 sách cổ xác nhận: 御定星厯考原, 欽定協紀辨方書, "
    "易學啟蒙通釋, 易通變, 增刪卜易, 遁甲演義, 靈城精義, 天原發微, 催官篇, 三命通會. "
    "Riêng địa chi của hào hai, hào ba chỉ 增刪卜易 nêu trực tiếp")
# 動變章第七: 「○」爲陽動則變「⚋」，「ㄨ」爲陰動則變「⚊」.
LINE_VALUES = {
    "6": (0, True), "7": (1, False), "8": (0, False), "9": (1, True),
    "老陰": (0, True), "少陽": (1, False), "少陰": (0, False), "老陽": (1, True),
    "ㄨ": (0, True), "x": (0, True), "⚊": (1, False), "⚋": (0, False), "○": (1, True), "o": (1, True),
}
USEFUL_ALIASES = {
    "父母": "父母", "phụ mẫu": "父母", "兄弟": "兄弟", "huynh đệ": "兄弟", "官鬼": "官鬼", "quan quỷ": "官鬼",
    "妻財": "妻財", "thê tài": "妻財", "子孫": "子孫", "tử tôn": "子孫", "世": "世", "thế": "世",
}
REL_VI = {
    "SAME": "cùng hành với hào", "B_GENERATES_A": "sinh cho hào", "A_GENERATES_B": "được hào sinh (hào bị hao)",
    "B_CONTROLS_A": "khắc hào", "A_CONTROLS_B": "bị hào khắc",
}
# Nhãn hào biến của sách, kèm lời Việt cho bản chữ.
TAG_VI = {"回頭生": "回頭生, quay lại sinh hào", "回頭克": "回頭克, quay lại khắc hào", "回頭沖": "回頭沖, quay lại xung hào",
          "化合": "化合, hóa ra hợp với hào"}
SIGNAL_VI = {"臨月建": "lâm nguyệt kiến", "月破": "nguyệt phá", "臨日辰": "lâm nhật thần", "日沖": "nhật xung"}


def _parse_lines(raw: Any) -> tuple[list[int], list[int]]:
    if not isinstance(raw, list) or len(raw) != 6:
        raise D.DichError("LINES_REQUIRED", "lines cần đúng 6 hào, từ hào sơ (dưới) lên hào thượng",
                          ["Anh/chị gieo được 6 hào nào, kể từ hào dưới cùng lên? Mỗi hào là lão dương, thiếu dương, "
                           "thiếu âm hay lão âm (hoặc 9/7/8/6)?"])
    bits, moving = [], []
    for i, v in enumerate(raw, 1):
        key = str(v).strip().lower() if str(v).strip().lower() in LINE_VALUES else str(v).strip()
        if key not in LINE_VALUES:
            raise D.DichError("LINE_VALUE_INVALID", f"hào {i}: '{v}' không hợp lệ (6/7/8/9, 老陽/少陽/少陰/老陰, ○/⚊/⚋/ㄨ)",
                              [f"Hào {i} là lão dương, thiếu dương, thiếu âm hay lão âm?"])
        b, mv = LINE_VALUES[key]
        bits.append(b)
        if mv:
            moving.append(i)
    return bits, moving


def _time_context(raw: dict[str, Any]) -> dict[str, Any]:
    if raw.get("month_branch") or raw.get("day_ganzhi"):
        mb, dg = str(raw.get("month_branch", "")), str(raw.get("day_ganzhi", ""))
        idx = next((i for i in range(60) if D.STEMS[i % 10] + D.BRANCHES[i % 12] == dg), None)
        if mb not in D.BRANCHES or idx is None:
            raise D.DichError("TIME_CONTEXT_INVALID", "month_branch là 1 địa chi, day_ganzhi là can chi ngày hợp lệ (vd 乙卯)")
        return {"source": "USER_DECLARED", "month_branch": mb, "day_ganzhi": dg, "day_index60": idx}
    ct = raw.get("cast_time")
    if not ct:
        raise D.DichError("CAST_TIME_REQUIRED", "cần thời điểm gieo quẻ để lấy nguyệt kiến và nhật thần",
                          ["Anh/chị gieo quẻ lúc nào (ngày giờ dương lịch, giờ đồng hồ nơi gieo)?"])
    try:
        local = datetime.strptime(str(ct), "%Y-%m-%d %H:%M")
        fp = L.four_pillars(local, raw.get("utc_offset"), raw.get("late_zi_rule"))
    except ValueError as exc:
        if isinstance(exc, L.LichError):
            ask = {"LATE_ZI_RULE_REQUIRED": ["Gieo từ 23:00 tới 23:59: tính sang ngày hôm sau (next_day) hay giữ ngày cũ (same_day)?"],
                   "UTC_OFFSET_REQUIRED": ["Gieo ở múi giờ nào (UTC+7, UTC+8…)?"]}.get(exc.code, [])
            raise D.DichError(exc.code, str(exc), ask)
        raise D.DichError("CAST_TIME_INVALID", "cast_time phải dạng YYYY-MM-DD HH:MM")
    p = fp["pillars"]
    return {"source": "KHK_LICH", "cast_time": fp["input"]["local"], "utc_offset": fp["input"]["utc_offset"],
            "year_ganzhi": p["year"]["han"], "month_ganzhi": p["month"]["han"], "month_branch": p["month"]["branch"],
            "day_ganzhi": p["day"]["han"], "day_index60": p["day"]["index60"], "hour_ganzhi": p["hour"]["han"],
            "jie_previous": fp["jie"]["previous"]["han"]}


def xunkong(day_index60: int) -> list[str]:
    """旬空章第二十六: 甲子旬中戌亥空, 甲戌旬中申酉空… (2 chi không có trong tuần của ngày)."""
    head = day_index60 - day_index60 % 10
    return [D.BRANCHES[(head + 10) % 12], D.BRANCHES[(head + 11) % 12]]


def quai_than(main: dict) -> dict:
    """卦身 (quái thân) theo 火珠林 六亲根源: 「阳世则从子月起，阴世还当午月生，此即卦身也」.

    Đếm từ hào sơ tới hào Thế: hào Thế dương thì khởi Tý, âm thì khởi Ngọ. 增刪卜易 cho là không nghiệm
    (「野鶴曰卦身亦不驗﹐亦用世爻」); 易林補遺 và 黄金策 thì dùng. KHK in kèm làm dữ kiện, không tự luận.
    """
    w = main["world_line"]
    yang = main["lines"][w - 1]["yang"]
    branch = D.BRANCHES[((0 if yang else 6) + w - 1) % 12]
    at = [l["line"] for l in main["lines"] if l["branch"] == branch]
    return {"branch": branch, "branch_vi": D.BRANCH_VI[branch], "world_line_yang": yang, "lines": at,
            "source": {"source_id": "huozhulin", "section": "六亲根源", "text": "阳世则从子月起，阴世还当午月生，此即卦身也"},
            "variant": {"source_id": "zengshan_buyi", "text": "野鶴曰卦身亦不驗﹐亦用世爻",
                        "vi": "Tăng San Bốc Dịch nói quái thân không nghiệm, chỉ dùng hào Thế"},
            "also_used_by": ["易林補遺 (gọi là 月卦, 「凡卦身之身，用之爲重」)", "黄金策 (「世與卦身，以和為貴」)"],
            "doi_chieu": "lh_quai_than"}


def _line_context(line: dict, month_branch: str, day_branch: str, void: list[str], eng: dict) -> dict:
    t = eng["temporal"].evaluate(line["branch"], month_branch, day_branch)
    el = line["element"]
    return {
        "signals": t["signals"], "signals_vi": [SIGNAL_VI[s] for s in t["signals"]],
        "month_relation": D.element_relation(el, D.BRANCH_ELEMENT[month_branch]),
        "day_relation": D.element_relation(el, D.BRANCH_ELEMENT[day_branch]),
        "month_combine": D.COMBINE[line["branch"]] == month_branch,
        "day_combine": D.COMBINE[line["branch"]] == day_branch,
        "xunkong": line["branch"] in void,
    }


def _change_relation(orig: dict, changed: dict) -> dict:
    """動變生克沖合: quan hệ của hào biến đối với chính hào động ở cùng vị trí (không xét hào khác)."""
    r = D.element_relation(orig["element"], changed["element"])
    tags = []
    if r == "B_GENERATES_A":
        tags.append("回頭生")
    if r == "B_CONTROLS_A":
        tags.append("回頭克")
    if D.CLASH[orig["branch"]] == changed["branch"]:
        tags.append("回頭沖")
    if D.COMBINE[orig["branch"]] == changed["branch"]:
        tags.append("化合")
    return {"relation": r, "relation_vi": REL_VI[r], "tags": tags, "scope": "SAME_POSITION_ONLY"}


def build(raw: dict[str, Any], engine_dir: str | None = None) -> dict[str, Any]:
    if not isinstance(raw, dict):
        raise D.DichError("INVALID_INPUT", "input phải là JSON object")
    if not str(raw.get("question", "")).strip():
        raise D.DichError("QUESTION_REQUIRED", "cần câu hỏi cụ thể; một quẻ chỉ cho một việc",
                          ["Anh/chị muốn hỏi việc gì? Mỗi quẻ chỉ hỏi một việc, nói càng cụ thể càng tốt."])
    eng = D.load_engine(engine_dir)
    bits, moving = _parse_lines(raw.get("lines"))
    tc = _time_context(raw)
    mb, db = tc["month_branch"], tc["day_ganzhi"][1]
    void = xunkong(tc["day_index60"])
    spirits = eng["najia"].six_spirits(tc["day_ganzhi"][0])["spirits"]

    main = D.hexagram(bits, eng)
    for ln, sp in zip(main["lines"], spirits):
        ln["moving"] = ln["line"] in moving
        ln["spirit"], ln["spirit_vi"] = sp, D.SPIRIT_VI[sp]
        ln["time"] = _line_context(ln, mb, db, void, eng)

    changed = None
    if moving:
        ch = eng["shi_ying"].change_lines(bits, moving)
        changed = D.hexagram(ch["changed"], eng)
        pal_el = main["palace_element"]
        for ln in changed["lines"]:  # lục thân của quẻ biến tính theo hành cung quẻ chủ
            ln["kin"] = eng["kin"].kin(pal_el, ln["element"])
            ln["kin_vi"] = D.KIN_VI[ln["kin"]]
            ln["label_vi"] = f"{D.KIN_VI[ln['kin']]} {D.BRANCH_VI[ln['branch']]} {D.ELEMENT_VI[ln['element']]}"
        for i in moving:
            o, c = main["lines"][i - 1], changed["lines"][i - 1]
            o["changes_to"] = {"branch": c["branch"], "element": c["element"], "kin": c["kin"],
                               "label_vi": c["label_vi"], **_change_relation(o, c),
                               "time": _line_context(c, mb, db, void, eng)}

    # Dụng thần
    useful, useful_source = None, None
    u = str(raw.get("useful", "")).strip().lower()
    if u:
        useful = USEFUL_ALIASES.get(u) or USEFUL_ALIASES.get(str(raw.get("useful")).strip())
        if not useful:
            raise D.DichError("USEFUL_INVALID", "useful là 父母/兄弟/官鬼/妻財/子孫 hoặc 世")
        useful_source = "USER_DECLARED"
    elif raw.get("question_category"):
        r = eng["useful_god"].route(raw["question_category"])
        if r["state"] != "ROUTED":
            raise D.DichError("USEFUL_CATEGORY_UNKNOWN", "question_category không có trong bảng 用神章 của engine",
                              ["Việc anh/chị hỏi thuộc loại nào: cha mẹ/giấy tờ/nhà, công danh/chồng, anh em/bạn, "
                               "tiền bạc/vợ, con cái/thuốc? Hay hỏi cho chính mình (lấy hào Thế)?"])
        useful, useful_source = r["useful_god"], "ENGINE_ZENSHAN_BUYI_USEFUL_GOD_V1"

    useful_block: dict[str, Any] = {"kin": useful, "source": useful_source}
    warnings = []
    if useful == "世":
        useful_block["lines"] = [main["world_line"]]
    elif useful:
        present = [l["line"] for l in main["lines"] if l["kin"] == useful]
        useful_block["lines"] = present
        if len(present) > 1:
            warnings.append("USEFUL_MULTIPLE: dụng thần có ở nhiều hào; 增刪卜易 có phép chọn (hào động, hào trì Thế, "
                            "hào không vong…) nhưng KHK không tự chọn")
        if not present:
            pure = D.hexagram(D.palace_sequence(main["palace"])[0], eng)
            fs = eng["fushen"].locate(useful, [{"line": l["line"], "kin": l["kin"], "branch": l["branch"]} for l in main["lines"]],
                                      [{"line": l["line"], "kin": l["kin"], "branch": l["branch"], "element": l["element"]}
                                       for l in pure["lines"]])
            useful_block["fushen"] = fs
            if fs["state"] == "HIDDEN_SPIRIT_LOCATED":
                h, f = fs["hidden"], fs["flying"]
                h_el, f_el = D.BRANCH_ELEMENT[h["branch"]], D.BRANCH_ELEMENT[f["branch"]]
                useful_block["fushen"]["hidden_label_vi"] = f"{D.KIN_VI[useful]} {D.BRANCH_VI[h['branch']]} {D.ELEMENT_VI[h_el]}"
                useful_block["fushen"]["flying_to_hidden"] = REL_VI[D.element_relation(h_el, f_el)]
                useful_block["fushen"]["hidden_time"] = _line_context(
                    {"branch": h["branch"], "element": h_el}, mb, db, void, eng)
    else:
        warnings.append("USEFUL_NOT_CHOSEN: chưa chọn dụng thần; muốn luận quẻ thì cần hỏi lại người gieo")

    if main["profiles"]["najia_witness"] == "LATER_EDITORIAL_ADDITION":
        warnings.append(NAJIA_EDITORIAL_LAYER_NOTE)
    if tc["source"] == "USER_DECLARED":
        warnings.append("TIME_CONTEXT_USER_DECLARED: nguyệt kiến và nhật thần do người gieo tự khai, KHK không tính từ lịch")

    return {
        "ok": True, "schema": SCHEMA, "question": str(raw["question"]).strip(),
        "time": {**tc, "xunkong": void, "xunkong_vi": [D.BRANCH_VI[b] for b in void],
                 "six_spirits_bottom_to_top": spirits},
        "main": main, "changed": changed, "moving_lines": moving, "useful": useful_block, "quai_than": quai_than(main),
        "ruleset": {"source_id": "zengshan_buyi", "palace_rule": "安世應要領 (増刪卜易, Wikisource)",
                    "names": "増刪卜易/3/八卦各宮全圖", "month": "nguyệt kiến theo tiết (節)",
                    "changed_kin": "lục thân quẻ biến theo hành cung quẻ chủ",
                    "change_scope": "變爻生克沖合本位動爻，不及他爻"},
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "auto_verdict": False, "predictive_claim": False,
                       "empirical_claim": False, "auto_useful_god": useful_source == "ENGINE_ZENSHAN_BUYI_USEFUL_GOD_V1"},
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
    m, c, t = r["main"], r["changed"], r["time"]
    head = (f"Hỏi: {r['question']}\nNgày {t['day_ganzhi']}, tháng {t['month_branch']} (nguyệt kiến); "
            f"tuần không {''.join(t['xunkong'])}\n"
            f"Quẻ chủ: {m['name']} ({m['name_vi']}), cung {m['palace']} {m['stage_han']}"
            + (f" → quẻ biến: {c['name']} ({c['name_vi']}), cung {c['palace']} {c['stage_han']}" if c else " (tĩnh)") + "\n")
    rows = []
    for l in reversed(m["lines"]):
        mark = ("○" if l["yang"] else "ㄨ") if l["moving"] else ("⚊" if l["yang"] else "⚋")
        tag = "Thế" if l["shi"] else ("Ứng" if l["ying"] else "")
        extra = ", ".join(l["time"]["signals_vi"] + (["tuần không"] if l["time"]["xunkong"] else []))
        ch = f" → {l['changes_to']['label_vi']} ({', '.join(TAG_VI.get(x, x) for x in l['changes_to']['tags']) or l['changes_to']['relation_vi']})" if l.get("changes_to") else ""
        rows.append(f"{l['line']} {l['spirit_vi']:<10} {l['kin']}{l['branch']}{D.ELEMENT_VI[l['element']]} {mark} {tag:<3}{ch}"
                    + (f"  [{extra}]" if extra else ""))
    q = r["quai_than"]
    qt = (f"Quái thân (theo Hỏa Châu Lâm): {q['branch']} {q['branch_vi']}, "
          + (f"ở hào {', '.join(map(str, q['lines']))}" if q["lines"] else "không hiện trên quẻ")
          + ". Dịch Lâm Bổ Di và Hoàng Kim Sách cũng dùng; Tăng San Bốc Dịch cho là không nghiệm, chỉ dùng hào Thế.\n")
    return head + "\n".join(rows) + "\n" + qt + "".join(f"Ghi chú: {D.note_text(w)}\n" for w in r["warnings"])


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True, help="file JSON ('-' = stdin)")
    ap.add_argument("--output", help="file đầu ra (mặc định stdout)")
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
