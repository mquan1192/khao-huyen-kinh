"""Xem ngày theo việc, dạng lịch tháng/năm: ghép Trạch Nhật (Hiệp Kỷ Biện Phương Thư) với tuổi người làm việc,
gắn thang điểm hiển thị và lớp "tục lệ Việt" (Kim Lâu, Hoang Ốc, Tam Tai) tách riêng.

Ranh giới:
- Chọn ngày, thần sát, giờ: hoàn toàn lấy từ CLI Trạch Nhật (engine KHK). Mô-đun này không thêm thần sát.
- Điểm 0–10 chỉ là cách HIỂN THỊ các mức mà engine đã quyết (đạt lọc chặt / cần xem lại / kỵ, nghi kỵ khớp,
  xung hợp tuổi), theo công thức cố định ở SCALE bên dưới. Không phải xác suất, không phải lời phán.
- Tục lệ Việt là tục dân gian, không có trong Hiệp Kỷ Biện Phương Thư: tính theo năm âm lịch, báo riêng,
  không cộng trừ vào điểm.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from datetime import date
from typing import Any, Callable

import han_viet as V
import khk_api as A

SCHEMA = "KHK_XEM_NGAY_V1"
CHI = "子丑寅卯辰巳午未申酉戌亥"
CHI_VI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]
MAX_PEOPLE = 4
MAX_DAYS = 400

# Thang hiển thị: mỗi mức là một khoảng điểm, kèm điều kiện lấy thẳng từ kết quả engine.
SCALE = [
    {"key": "rat-hop", "vi": "Rất hợp", "min": 9, "max": 10,
     "rule_vi": "Đạt lọc chặt và tuổi người làm việc được ngày trợ (tam hợp, lục hợp…). 10 điểm khi khớp từ 3 thần sát nghi trở lên."},
    {"key": "hop", "vi": "Hợp", "min": 7, "max": 8,
     "rule_vi": "Đạt lọc chặt theo sách (ngày, có giờ dùng được). 8 điểm khi khớp từ 3 thần sát nghi trở lên."},
    {"key": "kha", "vi": "Khá", "min": 5, "max": 6,
     "rule_vi": "Chỉ có thần sát nghi khớp, chưa đạt lọc chặt nên cần xem lại. 6 điểm khi tuổi được ngày trợ."},
    {"key": "can-nhac", "vi": "Cân nhắc", "min": 3, "max": 4,
     "rule_vi": "Vừa có nghi vừa có kỵ (4 điểm), hoặc không có thần sát nào cho việc này (3 điểm)."},
    {"key": "tranh", "vi": "Tránh", "min": 0, "max": 2,
     "rule_vi": "Ngày kỵ cho việc này (1 điểm), xung tuổi người làm việc (2 điểm), hoặc cả hai (0 điểm)."},
]

# Việc nào hay xét tục lệ nào (theo thói quen dân gian Việt).
HOUSE = {"興造動土", "修造動土"}
TUC_FOR_ACTION: dict[str, list[str]] = {
    "嫁娶": ["kim_lau", "tam_tai"], "納采問名": ["kim_lau", "tam_tai"],
    "興造動土": ["kim_lau", "hoang_oc", "tam_tai"], "修造動土": ["kim_lau", "hoang_oc", "tam_tai"],
    "移徙": ["tam_tai"], "開市": ["tam_tai"],
}
KIM_LAU = {1: "Kim Lâu Thân (hại bản thân)", 3: "Kim Lâu Thê (hại vợ)", 6: "Kim Lâu Tử (hại con)",
           8: "Kim Lâu Súc (hại vật nuôi, của cải)"}
HOANG_OC = ["Nhất Cát", "Nhì Nghi", "Tam Địa Sát", "Tứ Tấn Tài", "Ngũ Thọ Tử", "Lục Hoang Ốc"]
HOANG_OC_BAD = {3, 5, 6}
# Tam Tai: nhóm tam hợp của chi năm sinh → ba năm liên tiếp phạm.
TAM_TAI = {frozenset("申子辰"): "寅卯辰", frozenset("寅午戌"): "申酉戌",
           frozenset("亥卯未"): "巳午未", frozenset("巳酉丑"): "亥子丑"}


def year_branch(lunar_year: int) -> str:
    return CHI[(lunar_year - 4) % 12]


def kim_lau(age: int) -> dict[str, Any] | None:
    r = age % 9
    return {"remainder": r, "vi": KIM_LAU[r]} if r in KIM_LAU else None


def hoang_oc(age: int) -> dict[str, Any] | None:
    """Mốc 10 tuổi ở cung 1, 20 ở cung 2 … 60 ở cung 6, rồi đếm tiếp hàng đơn vị (dưới 10 tuổi không xét)."""
    if age < 10:
        return None
    cung = ((age // 10 - 1) + age % 10) % 6 + 1
    return {"cung": cung, "vi": HOANG_OC[cung - 1], "pham": cung in HOANG_OC_BAD}


def tam_tai(birth_branch: str, lunar_year: int) -> bool:
    yb = year_branch(lunar_year)
    return any(birth_branch in group and yb in years for group, years in TAM_TAI.items())


def score(row: dict[str, Any]) -> int:
    conflict = bool(row.get("person_conflicts"))
    support = bool(row.get("person_supports"))
    many_yi = len(row.get("yi_matched") or []) >= 3
    d = row.get("decision")
    if d == "REJECT":
        return 0 if conflict else 1
    if conflict:
        return 2
    if d in ("STRICT_DATE_HOUR", "STRICT_DATE"):
        return (9 if support else 7) + (1 if many_yi else 0)
    state = row.get("action_state")
    if state == "YI":
        return 6 if support else 5
    if state == "BOTH":
        return 4
    return 3


def level(points: int) -> dict[str, Any]:
    for s in SCALE:
        if s["min"] <= points <= s["max"]:
            return s
    return SCALE[-1]


def _day(row: dict[str, Any]) -> dict[str, Any]:
    pts = score(row)
    lv = level(pts)
    hours = [h for h in row.get("hours") or [] if h.get("relation") not in (None, "NEUTRAL") or h.get("shensha")]
    hours = [{**h, "branch_vi": CHI_VI[CHI.index(h["branch"])] if h.get("branch") in CHI else h.get("branch"),
              **({"relation_vi": V.read(h["relation"])} if h.get("relation") else {}),
              **({"shensha_vi": [V.read(x) for x in h["shensha"]]} if h.get("shensha") else {})}
             for h in (hours or row.get("hours") or [])]
    rel = lambda xs: [{**c, "relation_vi": V.read(c.get("relation", ""))} for c in xs]  # noqa: E731
    return {
        "date": row["date"], "weekday": row["weekday"], "lunar": row.get("lunar"), "day_ganzhi": row["day_ganzhi"],
        "day_ganzhi_vi": V.read(row["day_ganzhi"]),
        "score": pts, "level": lv["key"], "level_vi": lv["vi"], "decision": row["decision"],
        "decision_vi": row.get("decision_vi"),
        "yi": V.read_all(row.get("yi_matched") or []), "ji": V.read_all(row.get("ji_matched") or []),
        "hours": hours, "hour_source_vi": row.get("hour_source_vi"),
        "conflicts": rel(row.get("person_conflicts") or []), "supports": rel(row.get("person_supports") or []),
        "reasons_vi": row.get("review_reasons_vi") or [],
    }


def _ok(r: dict[str, Any], what: str) -> dict[str, Any]:
    if not r.get("ok"):
        err = r.get("error") or {}
        raise A.ApiError(422, err.get("code", "CLI_ERROR"), f"{what}: {err.get('message', 'không tính được')}")
    return r


def _person(p: Any, i: int, run: Callable[..., dict[str, Any]]) -> dict[str, Any]:
    if not isinstance(p, dict):
        raise A.ApiError(400, "PERSON_INVALID", "mỗi người là một object {name, birth_date}")
    name = str(p.get("name") or f"Người {i + 1}")[:40]
    try:
        bd = date.fromisoformat(str(p.get("birth_date")))
    except ValueError:
        raise A.ApiError(422, "BIRTH_DATE_REQUIRED", f"{name}: cần ngày sinh dương lịch dạng YYYY-MM-DD")
    stamp = f"{bd.isoformat()} 12:00"
    # Tuổi xung hợp theo Bát Tự (trụ năm tính từ Lập Xuân), như engine Trạch Nhật yêu cầu (from_bat_tu).
    pil = _ok(run("lich", {"action": "pillars", "birth_time": stamp, "utc_offset": 7}), f"{name}: tứ trụ")
    # Tục lệ Việt tính theo năm âm lịch (Tết), lấy từ lịch Việt của Tử Vi.
    tv = _ok(run("tu-vi", {"calendar_type": "solar", "birth_time": stamp, "gender": "nam", "utc_offset": 7}),
             f"{name}: âm lịch")
    ly = int(tv["calendar"]["lunar"]["year"])
    return {"name": name, "birth_date": bd.isoformat(), "year_ganzhi": pil["pillars"]["year"]["han"],
            "year_ganzhi_vi": pil["pillars"]["year"]["vi"], "lunar_birth_year": ly,
            "lunar_birth_year_vi": tv["calendar"]["lunar"]["year_can_chi_vi"], "birth_branch": year_branch(ly)}


def tuc_viet(action: str, people: list[dict[str, Any]], lunar_years: list[int]) -> list[dict[str, Any]]:
    kinds = TUC_FOR_ACTION.get(action, [])
    out = []
    if not kinds:
        return out
    for p in people:
        for y in lunar_years:
            age = y - p["lunar_birth_year"] + 1
            item: dict[str, Any] = {"person": p["name"], "lunar_year": y,
                                    "lunar_year_vi": f"{y} ({CHI_VI[CHI.index(year_branch(y))]})", "tuoi_mu": age,
                                    "flags": []}
            if "kim_lau" in kinds and (k := kim_lau(age)):
                item["flags"].append({"code": "KIM_LAU", "vi": k["vi"]})
            if "hoang_oc" in kinds and (h := hoang_oc(age)) and h["pham"]:
                item["flags"].append({"code": "HOANG_OC", "vi": f"Hoang Ốc: {h['vi']}"})
            if "tam_tai" in kinds and tam_tai(p["birth_branch"], y):
                item["flags"].append({"code": "TAM_TAI", "vi": "Tam Tai"})
            out.append(item)
    return out


def build(payload: Any, run: Callable[..., dict[str, Any]]) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise A.ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    try:
        s, e = date.fromisoformat(str(payload.get("start_date"))), date.fromisoformat(str(payload.get("end_date")))
    except ValueError:
        raise A.ApiError(422, "DATE_RANGE_REQUIRED", "start_date, end_date dạng YYYY-MM-DD")
    if e < s or (e - s).days >= MAX_DAYS:
        raise A.ApiError(422, "DATE_RANGE_INVALID", f"khoảng ngày tối đa {MAX_DAYS} ngày")
    raw_people = payload.get("people") or []
    if not isinstance(raw_people, list) or len(raw_people) > MAX_PEOPLE:
        raise A.ApiError(422, "PEOPLE_INVALID", f"tối đa {MAX_PEOPLE} người")
    people = [_person(p, i, run) for i, p in enumerate(raw_people)]
    tn_in: dict[str, Any] = {"action": payload.get("action"), "start_date": s.isoformat(), "end_date": e.isoformat(),
                             "people": [{"name": p["name"], "year_ganzhi": p["year_ganzhi"], "from_bat_tu": True}
                                        for p in people],
                             "top_n": MAX_DAYS, "include_rejected_rows": True}
    site = payload.get("site")
    if isinstance(site, dict) and site.get("sitting_branch") in CHI:
        sb = site["sitting_branch"]
        tn_in["site"] = {"sitting_branch": sb, "facing_branch": site.get("facing_branch") or CHI[(CHI.index(sb) + 6) % 12]}
    tn = _ok(run("trach-nhat", tn_in), "Trạch Nhật")
    rows = tn["strict_candidates"] + tn["review_required"] + tn.get("rejected_rows", [])
    days = sorted((_day(r) for r in rows), key=lambda d: d["date"])
    lunar_years = sorted({d["lunar"]["year"] for d in days if d.get("lunar")})
    counts = {lv["key"]: 0 for lv in SCALE}
    for d in days:
        counts[d["level"]] += 1
    warnings = list(tn.get("warnings") or [])
    tuc = tuc_viet(tn["action"], people, lunar_years)
    if tuc:
        warnings.append("TUC_VIET_SEPARATE: Kim Lâu, Hoang Ốc, Tam Tai là tục dân gian Việt, không có trong Hiệp Kỷ "
                        "Biện Phương Thư; tính theo tuổi mụ và năm âm lịch, báo riêng, không tính vào điểm")
    return {
        "ok": True, "schema": SCHEMA, "action": tn["action"], "action_vi": tn["action_vi"],
        "range": tn["range"], "people": people, "site": tn_in.get("site"),
        "needs_site": tn["action"] in HOUSE | {"安牀", "移徙"} and "site" not in tn_in,
        "scale": SCALE, "counts": counts, "days": days, "tuc_viet": tuc,
        "ruleset": {**tn["ruleset"], "score": "KHK_WEB_DISPLAY_SCALE_V1 (từ kết quả engine, không phải xác suất)",
                    "tuc_viet": "Kim Lâu chia 9 dư 1·3·6·8; Hoang Ốc mốc 10 tuổi cung 1; Tam Tai theo tam hợp chi năm sinh"},
        "boundaries": {**tn["boundaries"], "tuc_viet_rule_type": "FOLK_CUSTOM"},
        "warnings": warnings,
    }
