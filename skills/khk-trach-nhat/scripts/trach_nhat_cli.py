#!/usr/bin/env python3
"""KHK Trạch Nhật CLI: tìm ngày giờ cho một việc theo 欽定協紀辨方書, chạy trên chuỗi operator Trạch Nhật của engine.

    echo '{"action":"嫁娶","start_date":"2026-12-01","end_date":"2026-12-31"}' \
      | python skills/khk-trach-nhat/scripts/trach_nhat_cli.py --input - --format text
    python skills/khk-trach-nhat/scripts/trach_nhat_cli.py --list-actions

Nguyên tắc KHK:
- Thần sát, nghi kỵ theo việc, cân bằng, thứ tự xếp, giờ, xung hợp với tuổi người: đều do operator engine
  (Run4204, Run21354–27454, gate Run32354). Script chỉ gom và dịch sang tiếng Việt.
- Lịch: engine cần `swisseph`; KHK thay bằng shim đọc bảng tiết khí JPL của skills/khk-lich để cả bộ dùng
  một lịch. Có test đối chiếu với swisseph thật khi máy có cài.
- Kiểm sha256 mọi file engine được nạp trước khi chạy. Không ghi bytecode vào artifact/.
- Thứ tự xếp hạng là FORMAL_MODEL, không phải xác suất; không dự đoán kết quả của việc.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import argparse
import hashlib
import importlib.util
import json
import os
import re
from datetime import date
from functools import lru_cache
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(REPO / "skills" / "khk-tu-vi" / "scripts"))
import vn_lunar  # noqa: E402

SCHEMA = "KHK_TRACH_NHAT_CLI_V1"
ENGINE_RUN = 42854
DEFAULT_ENGINE = REPO / "artifact" / "ENGINE"
GATE = "CURRENT_RUN32354/ORCHESTRATION/practical_source_operator_gate_p1.py"
# Mọi file engine mà gate nạp (dò bằng audit hook); đều phải khớp CHECKSUMS_FULL_RUN42854.
ENGINE_FILES = (
    GATE,
    "CURRENT_RUN11754/XJBF/FACTOR_FORMULAS_XJBF_V4_C17.yaml",
    "CURRENT_RUN21354/XJBF/unified_factor_engine_d1.py",
    "CURRENT_RUN21454/XJBF/special_context_engine_d1.py",
    "CURRENT_RUN21604/REGISTRIES/D2_ADJUDICATION_MATRIX.yaml",
    "CURRENT_RUN21654/REGISTRIES/D2_SOURCE_BALANCE_CASES.yaml",
    "CURRENT_RUN21654/TRACH_NHAT/balance_resolver_d2.py",
    "CURRENT_RUN21704/TRACH_NHAT/adjudicator_d2.py",
    "CURRENT_RUN21754/TRACH_NHAT/formal_ranker_d2.py",
    "CURRENT_RUN21804/TRACH_NHAT/date_decision_d2.py",
    "CURRENT_RUN21954/CALENDAR/future_term_context_d3.py",
    "CURRENT_RUN22004/TRACH_NHAT/action_evaluator_d3.py",
    "CURRENT_RUN22054/TRACH_NHAT/hour_selector_d3.py",
    "CURRENT_RUN22104/TRACH_NHAT/future_date_api_d3.py",
    "CURRENT_RUN26854/REGISTRIES/J1_VERIFIED_HOUR_TABLE_SUBSET.yaml",
    "CURRENT_RUN26904/TRACH_NHAT/hour_table_j1.py",
    "CURRENT_RUN26954/REGISTRIES/J1_CLOSURE_RUN26954.yaml",
    "CURRENT_RUN27004/REGISTRIES/J2_PERSON_SITE_SOURCE_PROFILE.yaml",
    "CURRENT_RUN27054/ORCHESTRATION/context_validator_j2.py",
    "CURRENT_RUN27104/TRACH_NHAT/personal_time_compat_j2.py",
    "CURRENT_RUN27154/TRACH_NHAT/site_action_compat_j2.py",
    "CURRENT_RUN27204/TRACH_NHAT/compatibility_envelope_j2.py",
    "CURRENT_RUN27354/TRACH_NHAT/user_constraints_j3.py",
    "CURRENT_RUN27404/TRACH_NHAT/planner_core_j3.py",
    "CURRENT_RUN27454/TRACH_NHAT/planner_search_j3.py",
    "CURRENT_RUN32054/REGISTRIES/CAPABILITY_MATRIX_V6_RUN32054.yaml",
    "CURRENT_RUN4204/CALENDAR/modern_calendar_state.py",
    "CURRENT_RUN4204/CALENDAR/modern_solar_terms.py",
    "CURRENT_RUN4204/TRACH_NHAT/ACTION_RULES_V11_FULL_CANDIDATE.yaml",
    "CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml",
    "CURRENT_RUN4204/TRACH_NHAT/MONTH_FACTOR_PROFILE_XJBF_V20_31.yaml",
)
ACTION_VI = {
    "祭祀": "Cúng tế", "祈福": "Cầu phúc", "求嗣": "Cầu con", "上冊進表章": "Dâng sách, tấu biểu", "上冊受封": "Nhận sắc phong",
    "上表章": "Dâng biểu", "頒詔": "Ban chiếu", "覃恩": "Ban ân", "肆赦": "Đại xá", "施恩封拜": "Ban ân phong chức",
    "襲爵受封": "Tập tước, nhận phong", "詔命公卿": "Hạ chiếu cho công khanh", "招賢": "Chiêu hiền", "舉正直": "Cử người chính trực",
    "施恩惠": "Ban ơn huệ", "恤孤惸": "Cứu giúp cô quả", "宣政事": "Tuyên chính sự", "布政事": "Ban bố chính sự",
    "行惠愛": "Làm việc thiện", "雪寃枉": "Giải oan", "緩刑獄": "Hoãn hình ngục", "慶賜": "Ban thưởng mừng", "賞賀": "Thưởng, chúc mừng",
    "宴會": "Yến tiệc", "會親友": "Gặp họ hàng bạn bè", "入學": "Nhập học", "冠帶": "Lễ đội mũ (trưởng thành)", "行幸": "Vua đi tuần",
    "遣使": "Sai sứ", "出行": "Xuất hành", "安撫邊境": "Vỗ yên biên giới", "選將訓兵": "Chọn tướng luyện binh", "出師": "Xuất quân",
    "上官赴任": "Nhậm chức, đi nhận việc", "上官": "Nhậm chức", "臨政親民": "Lâm chính, gần dân", "結婚姻": "Kết hôn nhân (định ước)",
    "納采問名": "Nạp thái, vấn danh (dạm hỏi)", "嫁娶": "Cưới gả", "進人口": "Nhận người vào nhà", "般移": "Dọn chuyển", "移徙": "Chuyển nhà",
    "遠迴": "Đi xa trở về", "安牀": "Kê giường", "解除": "Giải trừ, tẩy uế", "沐浴": "Tắm gội", "整容剃頭": "Sửa dung nhan, cạo đầu",
    "剃頭": "Cạo đầu, cắt tóc", "整手足甲": "Cắt móng tay chân", "求醫療病": "Tìm thầy chữa bệnh", "療病": "Chữa bệnh", "療目": "Chữa mắt",
    "針刺": "Châm cứu", "裁製": "Cắt may", "裁衣": "Cắt áo", "營建宮室": "Xây cung thất", "修宮室": "Sửa cung thất",
    "繕城郭": "Sửa thành quách", "築隄防": "Đắp đê", "興造動土": "Khởi công, động thổ", "修造動土": "Sửa chữa, động thổ",
    "豎柱上梁": "Dựng cột, gác đòn dông", "修倉庫": "Sửa kho", "鼓鑄": "Đúc kim loại", "苫蓋": "Lợp mái", "經絡": "Dệt, se tơ",
    "醞釀": "Ủ rượu, lên men", "開市": "Khai trương", "立券": "Lập khế ước", "交易": "Giao dịch, mua bán", "納財": "Thu tiền, nhập của",
    "開倉庫": "Mở kho", "出貨財": "Xuất hàng, xuất của", "修置産室": "Sửa phòng sinh", "開渠穿井": "Đào mương, đào giếng",
    "安碓磑": "Đặt cối giã, cối xay", "補垣": "Vá tường", "補垣塞穴": "Vá tường, lấp hang", "掃舍宇": "Quét dọn nhà cửa",
    "修飾垣墻": "Sửa sang tường rào", "平治道塗": "Sửa đường", "破屋壊垣": "Phá nhà, dỡ tường", "伐木": "Chặt cây", "捕捉": "Bắt bớ",
    "畋獵": "Săn bắn", "取魚": "Đánh cá", "乘船渡水": "Đi thuyền qua sông", "栽種": "Trồng trọt", "牧養": "Chăn nuôi",
    "納畜": "Mua gia súc", "破土": "Phá thổ (đào huyệt)", "安葬": "An táng", "啓攢": "Cải táng, bốc mộ",
}
WINDOWS = {"子": "23:00-00:59", "丑": "01:00-02:59", "寅": "03:00-04:59", "卯": "05:00-06:59", "辰": "07:00-08:59",
           "巳": "09:00-10:59", "午": "11:00-12:59", "未": "13:00-14:59", "申": "15:00-16:59", "酉": "17:00-18:59",
           "戌": "19:00-20:59", "亥": "21:00-22:59"}
_NOTE_CODE = re.compile(r"^[A-Z][A-Z0-9_]{2,}: ")  # bản chữ bỏ mã ở đầu ghi chú; JSON vẫn giữ
DECISION_VI = {"STRICT_DATE_HOUR": "đủ điều kiện (cả ngày lẫn giờ)", "STRICT_DATE": "ngày đủ điều kiện, giờ cần xem lại",
               "REVIEW": "cần xem lại", "REJECT": "kỵ"}
REASON_VI = {"GENERIC_DATE_NOT_STRICT": "ngày chưa đủ điều kiện theo sách",
             "PERSON_SITE_REVIEW_OR_CONFLICT": "ngày xung với tuổi người làm việc, hoặc chưa khai hướng lưng nhà",
             "USER_FORBIDDEN_DATE": "anh/chị đã loại ngày này", "WEEKDAY_NOT_ALLOWED": "không phải thứ trong tuần anh/chị chọn",
             "VERIFIED_HOUR_TABLE_REQUIRED": "ngày này chưa có bảng giờ (quyển 32) đã kiểm"}


class TrachNhatError(Exception):
    def __init__(self, code: str, message: str, ask_user: list[str] | None = None):
        super().__init__(message)
        self.code, self.message, self.ask_user = code, message, ask_user or []


@lru_cache(maxsize=2)
def load_gate(engine_dir: str | None = None, use_real_swisseph: bool = False):
    ed = Path(engine_dir or os.environ.get("KHK_ENGINE_DIR") or DEFAULT_ENGINE)
    sums = ed / "META" / f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"
    if not sums.is_file():
        raise TrachNhatError("ENGINE_NOT_FOUND", f"thiếu {sums}")
    expected = {}
    for line in sums.read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?\./(.+)$", line.strip())
        if m:
            expected[m.group(2)] = m.group(1).lower()
    for rel in ENGINE_FILES:
        p = ed / rel
        if rel not in expected or not p.is_file() or hashlib.sha256(p.read_bytes()).hexdigest() != expected[rel]:
            raise TrachNhatError("BOOT_INTEGRITY_FAIL_ENGINE", f"checksum file engine không khớp: {rel}")
    if use_real_swisseph:
        import swisseph  # noqa: F401  (chỉ dùng khi đối chiếu)
    else:
        import swisseph_kh_shim
        sys.modules["swisseph"] = swisseph_kh_shim
    spec = importlib.util.spec_from_file_location("khk_trach_nhat_gate", ed / GATE)
    gate = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gate)  # type: ignore[union-attr]
    return gate


def _resolve_action(raw: Any) -> str:
    a = str(raw or "").strip()
    if a in ACTION_VI:
        return a
    hits = [k for k, v in ACTION_VI.items() if a and a.lower() == v.lower()]
    if len(hits) == 1:
        return hits[0]
    raise TrachNhatError("ACTION_REQUIRED" if not a else "ACTION_UNKNOWN",
                         "action phải là một mục trong 協紀辨方書 卷11 用事 (xem --list-actions)",
                         ["Anh/chị cần chọn ngày cho việc gì? (vd cưới gả, chuyển nhà, khai trương, động thổ, an táng, xuất hành)"])


def _person(p: dict[str, Any], i: int) -> dict[str, Any]:
    gz = str(p.get("year_ganzhi", p.get("benming_ganzhi", ""))).strip()
    if len(gz) != 2:
        raise TrachNhatError("PERSON_INVALID", f"people[{i}] cần year_ganzhi (can chi năm sinh, vd 庚午)",
                             ["Người này sinh năm can chi nào (vd Canh Ngọ 庚午)? Nếu chỉ biết ngày sinh, em lập Bát Tự để lấy."])
    return {"person_id": p.get("name") or f"person_{i + 1}", "benming_ganzhi": gz,
            "benming_provenance": "VERIFIED_UPSTREAM_CALENDAR" if p.get("from_bat_tu") else "USER_SUPPLIED_EXPLICIT"}


def _row(x: dict[str, Any]) -> dict[str, Any]:
    g = x["generic"]
    d = date.fromisoformat(x["date"])
    try:
        lu = vn_lunar.solar_to_lunar(d.day, d.month, d.year)
        lunar = {"day": lu.day, "month": lu.month, "is_leap": lu.is_leap, "year": lu.year}
    except vn_lunar.CalendarRangeError:
        lunar = None
    hr = x["hour_resolution"]
    if hr["selection_state"] == "SOURCE_TABLE_READY":  # 卷32: mỗi giờ là danh sách thần sát, engine không xếp hạng
        hours = [{"branch": b, "window": WINDOWS[b], "shensha": hr["table"]["cells"].get(b, [])} for b in WINDOWS]
    else:  # 卷34: quan hệ chi ngày – chi giờ, đã loại 時破/時刑
        hours = [{"branch": h["hour_branch"], "window": h["local_window"], "relation": h["relation"]}
                 for h in (hr.get("fallback") or {}).get("suggestions", [])]
    if x["strict_date_hour"]:
        decision = "STRICT_DATE_HOUR"
    elif x["strict_date"]:
        decision = "STRICT_DATE"
    elif g["action_state"]["raw_state"] == "JI":
        decision = "REJECT"
    else:
        decision = "REVIEW"
    conflicts = [{"person": pr["person_id"], **{k: c[k] for k in ("level", "pillar_ganzhi", "relation")}}
                 for pr in x["compatibility"]["person_time"] for c in pr["evaluation"]["hard_conflicts"]]
    supports = [{"person": pr["person_id"], **{k: c[k] for k in ("level", "pillar_ganzhi", "relation")}}
                for pr in x["compatibility"]["person_time"] for c in pr["evaluation"]["supportive_relations"]]
    return {
        "date": x["date"], "weekday": d.isoweekday(), "day_ganzhi": x["day_ganzhi"], "lunar": lunar,
        "solar_month": {"index": g["calendar_state"]["month_index"], "jie": g["calendar_state"]["jie"],
                        "branch": g["factor_state"]["month_branch"]},
        "decision": decision, "decision_vi": DECISION_VI[decision],
        "action_state": g["action_state"]["raw_state"],
        "yi_matched": g["action_state"]["matched_yi"], "ji_matched": g["action_state"]["matched_ji"],
        "active_factors": g["factor_state"]["factors"],
        "publication": g["decision"]["ranking"]["publication"],
        "unresolved_conditions": [c.get("type") for c in g["action_state"]["unresolved_conditions"]],
        "review_reasons": x["review_reasons"], "review_reasons_vi": [REASON_VI.get(r, r) for r in x["review_reasons"]],
        "person_conflicts": conflicts, "person_supports": supports,
        "hours": hours,
        "hour_source": hr["selection_state"],
        "hour_source_vi": "theo bảng giờ quyển 32 (đã kiểm)" if hr["selection_state"] == "SOURCE_TABLE_READY"
                          else "theo quan hệ giữa chi ngày và chi giờ (quyển 34), đã bỏ giờ phá, giờ hình",
    }


def build(raw: dict[str, Any], engine_dir: str | None = None, use_real_swisseph: bool = False) -> dict[str, Any]:
    if not isinstance(raw, dict):
        raise TrachNhatError("INVALID_INPUT", "input phải là JSON object")
    action = _resolve_action(raw.get("action"))
    try:
        s, e = date.fromisoformat(str(raw.get("start_date"))), date.fromisoformat(str(raw.get("end_date")))
    except ValueError:
        raise TrachNhatError("DATE_RANGE_REQUIRED", "start_date, end_date dạng YYYY-MM-DD",
                             ["Anh/chị muốn chọn ngày trong khoảng nào (từ ngày … đến ngày …)?"])
    if e < s or (e - s).days > 400:
        raise TrachNhatError("DATE_RANGE_INVALID", "end_date phải sau start_date và khoảng tối đa 400 ngày")
    if s.year < 1901 or e.year > 2100:
        raise TrachNhatError("DATE_RANGE_INVALID", "chỉ hỗ trợ 1901–2100 (bảng tiết khí JPL)")
    people = [_person(p, i) for i, p in enumerate(raw.get("people") or [])]
    site = raw.get("site")
    if site:
        site = {**site, "orientation_provenance": site.get("orientation_provenance", "USER_SUPPLIED_EXPLICIT")}
    uc = {k: raw[k] for k in ("forbidden_dates", "allowed_weekdays", "require_verified_hour_table") if k in raw}
    if "allowed_weekdays" in uc:  # người dùng nhập 1=Thứ Hai … 7=Chủ nhật; engine dùng weekday() 0..6
        uc["allowed_weekdays"] = [int(w) - 1 for w in uc["allowed_weekdays"]]
    gate = load_gate(engine_dir, use_real_swisseph)
    res = gate.search_dates_safe(start_date=s.isoformat(), end_date=e.isoformat(), action=action,
                                 timezone_name=raw.get("timezone", "Asia/Ho_Chi_Minh"), people=people, site=site,
                                 user_constraints=uc, top_n=int(raw.get("top_n", 5)))
    strict = [_row(x) for x in res["strict_candidates"]]
    review = [_row(x) for x in res["review_required"]]
    rejected_dates = sorted({x["date"] for x in res["rejected"]})
    # Lịch theo tháng/năm cần chi tiết cả ngày kỵ (âm lịch, kỵ khớp): chỉ trả khi xin, để đầu ra cũ không đổi.
    rejected_rows = None
    if raw.get("include_rejected_rows"):
        seen: dict[str, dict[str, Any]] = {}
        for x in res["rejected"]:
            seen.setdefault(x["date"], _row(x))
        rejected_rows = [seen[k] for k in sorted(seen)]
    warnings = ["CALENDAR_SHIM: lịch dùng để chọn ngày tính theo bảng tiết khí của KHK (số liệu thiên văn JPL)",
                "HOUR_TABLE_PARTIAL: bảng giờ ở quyển 32 mới kiểm được một phần; với ngày chưa kiểm, giờ xét theo quan hệ giữa chi ngày và chi giờ (quyển 34)",
                "RANKING_FORMAL: thứ tự xếp hạng chỉ là cách sắp theo quy tắc của sách, không phải xác suất"]
    if action in {"嫁娶", "結婚姻", "納采問名"}:
        warnings.append("NO_PARTNER_AGE_MATCHING: KHK không xem hợp tuổi vợ chồng; chỉ xét từng người xung hay hợp với ngày")
    if site is None and action in {"修造動土", "興造動土", "安牀", "移徙"}:
        warnings.append("SITE_CONTEXT_MISSING: việc này cần biết hướng lưng nhà (tọa) để xét ngày có xung với hướng ấy không; chưa khai nên các ngày mới ở mức cần xem lại")
    return {
        "ok": True, "schema": SCHEMA, "action": action, "action_vi": ACTION_VI[action],
        "range": [s.isoformat(), e.isoformat()], "evaluated": res["evaluated_count"], "status": res["status"],
        "strict_candidates": strict, "review_required": review, "rejected_dates": rejected_dates,
        "people": [{"name": p["person_id"], "year_ganzhi": p["benming_ganzhi"]} for p in people],
        "ruleset": {"source_id": "xieji_bianfang", "actions": "卷11 用事", "engine_profile": res["profile"],
                    "calendar": "KHK_LICH_JPL_DE440S_SHIM_V1" if not use_real_swisseph else "SWISSEPH"},
        "boundaries": {"rule_type": "TRADITIONAL_RULE + FORMAL_RANKING", "predictive_claim": False,
                       "empirical_claim": False, "ranking_claim": res["ranking_claim"],
                       "historical_calendar_used": res["historical_calendar_used"]},
        "warnings": warnings,
        **({"rejected_rows": rejected_rows} if rejected_rows is not None else {}),
    }


def run(raw: dict[str, Any], engine_dir: str | None = None, use_real_swisseph: bool = False) -> dict[str, Any]:
    try:
        return build(raw, engine_dir, use_real_swisseph)
    except TrachNhatError as exc:
        return {"ok": False, "schema": SCHEMA, "error": {"code": exc.code, "message": exc.message}, "ask_user": exc.ask_user}


def render_text(r: dict[str, Any]) -> str:
    if not r.get("ok"):
        return f"Lỗi {r['error']['code']}: {r['error']['message']}\n" + "".join(f"- {q}\n" for q in r.get("ask_user", []))
    wd = {1: "T2", 2: "T3", 3: "T4", 4: "T5", 5: "T6", 6: "T7", 7: "CN"}
    out = [f"Việc: {r['action']} ({r['action_vi']}), {r['range'][0]} → {r['range'][1]}, xét {r['evaluated']} ngày"]
    for title, rows in (("Đủ điều kiện", r["strict_candidates"]), ("Cần xem lại", r["review_required"][:10])):
        out.append(f"{title}: {len(rows)}")
        for x in rows:
            lu = f"{x['lunar']['day']}/{x['lunar']['month']}{'n' if x['lunar']['is_leap'] else ''} âm" if x["lunar"] else ""
            hrs = ("bảng Q32: " + " ".join(f"{h['branch']}[{','.join(h['shensha'])}]" for h in x["hours"])
                   if x["hour_source"] == "SOURCE_TABLE_READY" else " ".join(h["branch"] for h in x["hours"]))
            out.append(f"  {x['date']} {wd[x['weekday']]} {x['day_ganzhi']} ({lu}) nghi: {','.join(x['yi_matched']) or '-'}"
                       f" kỵ: {','.join(x['ji_matched']) or '-'} | giờ: {hrs}"
                       + (f" | {'; '.join(x['review_reasons_vi'])}" if x["review_reasons_vi"] else ""))
    out.append(f"Ngày kỵ: {len(r['rejected_dates'])}")
    return "\n".join(out + [f"Ghi chú: {_NOTE_CODE.sub('', w)}" for w in r["warnings"]]) + "\n"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", help="file JSON ('-' = stdin)")
    ap.add_argument("--output")
    ap.add_argument("--format", choices=("json", "text"), default="json")
    ap.add_argument("--list-actions", action="store_true")
    ap.add_argument("--engine-dir")
    a = ap.parse_args(argv)
    if a.list_actions:
        print(json.dumps(ACTION_VI, ensure_ascii=False, indent=1))
        return 0
    if not a.input:
        ap.error("--input là bắt buộc")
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
