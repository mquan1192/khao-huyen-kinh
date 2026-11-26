"""Xem ngày theo việc, dạng lịch tháng/năm: ghép Trạch Nhật (Hiệp Kỷ Biện Phương Thư) với tuổi người làm việc,
gắn thang điểm hiển thị và lớp "tục lệ Việt" (Kim Lâu, Hoang Ốc, Tam Tai, Tam Nương, Nguyệt Kỵ) tách riêng.

Người làm việc nhập theo VAI của từng việc (ROLES): cưới có cô dâu, chú rể; làm nhà có chủ nhà, người mượn tuổi…
- Vai chính: ngày xung tuổi họ thì ngày xuống mức Tránh; ngày hợp tuổi họ thì được cộng mức.
- Vai phụ (bố mẹ, người thân): chỉ báo "nên tránh mặt", không đổi điểm.
- Tục lệ Việt chỉ xét cho đúng vai (Kim Lâu cưới: cô dâu; làm nhà: chủ nhà hoặc người mượn tuổi).

Ranh giới:
- Chọn ngày, thần sát, giờ: hoàn toàn lấy từ CLI Trạch Nhật (engine KHK). Mô-đun này không thêm thần sát.
- Điểm 0–10 chỉ là cách HIỂN THỊ các mức mà engine đã quyết (đạt lọc chặt / cần xem lại / kỵ, nghi kỵ khớp,
  xung hợp tuổi), theo công thức cố định ở SCALE bên dưới. Không phải xác suất, không phải lời phán.
- Tục lệ Việt là tục dân gian, không có trong Hiệp Kỷ Biện Phương Thư: tính theo năm âm lịch, báo riêng,
  không cộng trừ vào điểm.
- Giờ hoàng đạo: 12 thần (青龍 … 勾陳) an theo chi ngày, đúng thứ tự trong 六十日時辰定局 của Hiệp Kỷ quyển 32;
  chỉ để tham khảo chọn giờ, không đổi điểm của ngày.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from datetime import date
from typing import Any, Callable

import han_viet as V
import khk_api as A

sys.path.insert(0, str(A.SKILLS / "khk-tu-vi" / "scripts"))
import vn_lunar  # noqa: E402  (âm lịch Việt của KHK, dùng chung với Tử Vi và Trạch Nhật)

SCHEMA = "KHK_XEM_NGAY_V1"
CHI = "子丑寅卯辰巳午未申酉戌亥"
CHI_VI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]
MAX_PEOPLE = 6
MAX_DAYS = 400

# Thang hiển thị: mỗi mức là một khoảng điểm, kèm điều kiện lấy thẳng từ kết quả engine.
SCALE = [
    {"key": "rat-hop", "vi": "Rất hợp", "min": 9, "max": 10,
     "rule_vi": "Ngày đủ điều kiện theo sách và hợp tuổi người chính (tam hợp, lục hợp…). 10 điểm khi có từ 3 thần tốt cho việc này."},
    {"key": "hop", "vi": "Hợp", "min": 7, "max": 8,
     "rule_vi": "Ngày đủ điều kiện theo sách và có giờ dùng được. 8 điểm khi có từ 3 thần tốt cho việc này."},
    {"key": "kha", "vi": "Khá", "min": 5, "max": 6,
     "rule_vi": "Ngày có thần tốt cho việc này nhưng chưa đủ điều kiện, nên cần xem lại. 6 điểm khi ngày hợp tuổi người chính."},
    {"key": "can-nhac", "vi": "Cân nhắc", "min": 3, "max": 4,
     "rule_vi": "Ngày vừa có thần tốt vừa có thần xấu cho việc này (4 điểm), hoặc không có thần nào nói về việc này (3 điểm)."},
    {"key": "tranh", "vi": "Tránh", "min": 0, "max": 2,
     "rule_vi": "Ngày kỵ việc này (1 điểm), ngày xung tuổi người chính (2 điểm), hoặc cả hai (0 điểm)."},
]

# Việc nào hay xét tục lệ nào (theo thói quen dân gian Việt). Dùng khi người nhập không khai vai (API cũ).
HOUSE = {"興造動土", "修造動土"}
TUC_FOR_ACTION: dict[str, list[str]] = {
    "嫁娶": ["kim_lau", "tam_tai"], "納采問名": ["kim_lau", "tam_tai"],
    "興造動土": ["kim_lau", "hoang_oc", "tam_tai"], "修造動土": ["kim_lau", "hoang_oc", "tam_tai"],
    "移徙": ["tam_tai"], "開市": ["tam_tai"],
}


def _role(key: str, vi: str, main: bool, tuc: tuple[str, ...] = (), hint: str = "", first: bool = False) -> dict[str, Any]:
    """first = vai hiện sẵn trên form khi chọn việc này."""
    return {"key": key, "vi": vi, "main": main, "tuc": list(tuc), "hint_vi": hint, "first": first}


# Vai của từng việc. Vai đầu danh sách là vai mặc định. "main" = tuổi người này tính vào điểm của ngày.
# Tục dân gian: "lấy vợ xem tuổi đàn bà, làm nhà xem tuổi đàn ông" → Kim Lâu cưới xét cô dâu, làm nhà xét chủ nhà.
_KHAC = _role("khac", "Người thân", False, hint="Chỉ báo ngày xung tuổi để tránh mặt.")
_WEDDING = [
    _role("co_dau", "Cô dâu", True, ("kim_lau", "tam_tai", "dai_loi"),
          "Kim Lâu và tháng đại lợi khi cưới tính theo tuổi cô dâu.", first=True),
    _role("chu_re", "Chú rể", True, ("tam_tai",), first=True),
    _role("cha_me", "Bố mẹ hai bên", False, hint="Chỉ báo ngày xung tuổi để tránh mặt."), _KHAC]
_BUILD = [
    _role("chu_nha", "Chủ nhà", True, ("kim_lau", "hoang_oc", "tam_tai"), "Người đứng ra làm nhà.", first=True),
    _role("muon_tuoi", "Người mượn tuổi", True, ("kim_lau", "hoang_oc", "tam_tai"),
          "Người đứng lễ thay khi chủ nhà phạm tuổi; khi có người này, ngày chọn theo tuổi họ."),
    _role("vo_chong", "Vợ hoặc chồng", False, hint="Chỉ báo ngày xung tuổi để tránh mặt."), _KHAC]
ROLES_DEFAULT = [_role("chinh", "Người làm việc", True, first=True), _role("khac", "Người đi cùng", False,
                                                                 hint="Chỉ báo ngày xung tuổi.")]
ROLES: dict[str, list[dict[str, Any]]] = {
    "嫁娶": _WEDDING, "納采問名": _WEDDING, "興造動土": _BUILD, "修造動土": _BUILD,
    "移徙": [_role("chu_nha", "Chủ nhà", True, ("tam_tai",), first=True),
             _role("vo_chong", "Vợ hoặc chồng", False, hint="Chỉ báo ngày xung tuổi."),
             _role("khac", "Người ở cùng", False, hint="Chỉ báo ngày xung tuổi.")],
    "開市": [_role("chu", "Chủ cửa hàng", True, ("tam_tai",), first=True),
             _role("gop_von", "Người góp vốn", False, hint="Chỉ báo ngày xung tuổi."), _KHAC],
    "安葬": [_role("nguoi_mat", "Người mất", True, hint="Ngày không xung tuổi người mất.", first=True),
             _role("chu_tang", "Chủ tang", True, hint="Con trưởng hoặc người đứng lễ.", first=True),
             _role("khac", "Con cháu", False, hint="Chỉ báo ngày xung tuổi để tránh mặt.")],
}
# Tám tuổi dân gian cho là không kỵ Kim Lâu (chỉ ghi chú, không tự bỏ cảnh báo).
KIM_LAU_EXEMPT = {"辛丑", "辛未", "己丑", "己未", "庚寅", "壬寅", "庚申", "壬申"}
# Ngày kỵ dân gian theo ngày âm lịch. Tam Nương: tục lệ, chưa có nguồn cổ thư trong kho sách đã đọc (tìm ngày 2026-11-26, cả lớp chuyên môn lẫn lớp kinh sử).
# Nguyệt Kỵ (初五十四二十三) có trong 玉匣記 và 協紀辨方書.
TAM_NUONG = {3, 7, 13, 18, 22, 27}
NGUYET_KY = {5, 14, 23}
# 12 thần hoàng đạo, hắc đạo của giờ: 青龍 khởi theo chi ngày (子午 ở 申, 丑未 ở 戌, 寅申 ở 子, 卯酉 ở 寅, 辰戌 ở 辰,
# 巳亥 ở 午), rồi thuận 12 chi. Tên như 六十日時辰定局, Hiệp Kỷ quyển 32 (元武 là 玄武).
# 寶光 là dị danh của 天德: 欽定協紀辨方書 卷7, 御定星厯考原 卷3, 玉匣記 đều chép vị thứ sáu là 天德 (doi_chieu/hoang_dao_hac_dao.md);
# không sách nào trong kho chép 寶光. Giữ nguyên 寶光 vì là tên hiển thị và có test ghim; không đổi giá trị nào.
HOANG_DAO_SEQ = ["青龍", "明堂", "天刑", "朱雀", "金匱", "寶光", "白虎", "玉堂", "天牢", "元武", "司命", "勾陳"]
HOANG_DAO_GOOD = {"青龍", "明堂", "金匱", "寶光", "玉堂", "司命"}
HOANG_DAO_START = {0: 8, 1: 10, 2: 0, 3: 2, 4: 4, 5: 6}  # chi ngày mod 6 → chi giờ có 青龍
WINDOWS = ["23:00-00:59", "01:00-02:59", "03:00-04:59", "05:00-06:59", "07:00-08:59", "09:00-10:59",
           "11:00-12:59", "13:00-14:59", "15:00-16:59", "17:00-18:59", "19:00-20:59", "21:00-22:59"]
# Kim Lâu, Hoang Ốc: tục lệ, chưa có nguồn cổ thư trong kho sách đã đọc (tìm ngày 2026-11-26, cả lớp chuyên môn lẫn lớp kinh sử).
KIM_LAU = {1: "Kim Lâu Thân (hại bản thân)", 3: "Kim Lâu Thê (hại vợ)", 6: "Kim Lâu Tử (hại con)",
           8: "Kim Lâu Súc (hại vật nuôi, của cải)"}
HOANG_OC = ["Nhất Cát", "Nhì Nghi", "Tam Địa Sát", "Tứ Tấn Tài", "Ngũ Thọ Tử", "Lục Hoang Ốc"]
HOANG_OC_BAD = {3, 5, 6}
# Tam Tai: nhóm tam hợp của chi năm sinh → ba năm liên tiếp phạm. Phép này là tục lệ, chưa có nguồn cổ thư trong kho sách đã đọc (tìm ngày 2026-11-26, cả lớp chuyên môn lẫn lớp kinh sử).
TAM_TAI = {frozenset("申子辰"): "寅卯辰", frozenset("寅午戌"): "申酉戌",
           frozenset("亥卯未"): "巳午未", frozenset("巳酉丑"): "亥子丑"}


# Tháng đại lợi cưới (行嫁大利月): Hiệp Kỷ quyển 36 chép phép này để bác ("惑世誣民之尤甚者"), nên KHK chỉ đưa vào lớp
# tục lệ, không tính điểm. Nguyên văn phép: "其法以女命為主子寅辰午申戌六陽年自本命前一月向前順數丑夘己未酉亥六隂年
# 自本命後一月向後逆數第一月為大利第二月妨媒氏首子第三月妨翁姑第四月妨女父母第五月妨夫第六月妨本身至第七月又復一轉".
DAI_LOI = [("大利", "Đại lợi"), ("妨媒氏首子", "Kỵ người mai mối, con đầu"), ("妨翁姑", "Kỵ cha mẹ chồng"),
           ("妨女父母", "Kỵ cha mẹ cô dâu"), ("妨夫", "Kỵ chồng"), ("妨本身", "Kỵ cô dâu")]
DAI_LOI_SOURCE = {
    "work": "欽定協紀辨方書", "section": "卷三十六 辨譌 · 男女合婚大利月",
    "rule": "其法以女命為主子寅辰午申戌六陽年自本命前一月向前順數丑夘己未酉亥六隂年自本命後一月向後逆數"
            "第一月為大利第二月妨媒氏首子第三月妨翁姑第四月妨女父母第五月妨夫第六月妨本身至第七月又復一轉",
    "note": "右女命已上親屬若得行嫁大利月是遇吉期無諸禁忌 … 餘月各有所忌如無所忌之人則吉",
    "critique": "惑世誣民則未有如合婚大利月之尤甚者 … 今已奏准刪除",
}


def dai_loi(birth_branch: str) -> dict[str, Any]:
    """12 tháng âm lịch (tháng Giêng là Dần) với nhãn của phép đại lợi theo chi năm sinh cô dâu."""
    i = CHI.index(birth_branch)
    step = 1 if i % 2 == 0 else -1
    label = {CHI[(i + step * (k + 1)) % 12]: k % 6 for k in range(12)}
    months = [{"month": m, "branch": CHI[(m + 1) % 12], "code": DAI_LOI[label[CHI[(m + 1) % 12]]][0],
               "vi": DAI_LOI[label[CHI[(m + 1) % 12]]][1]} for m in range(1, 13)]
    return {"birth_branch": birth_branch, "months": months,
            "dai_loi_months": [x["month"] for x in months if x["code"] == "大利"]}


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


def hour_gods(day_branch: str) -> dict[str, str]:
    """Chi giờ → tên thần (12 thần hoàng đạo, hắc đạo) của một ngày theo chi ngày."""
    start = HOANG_DAO_START[CHI.index(day_branch) % 6]
    return {CHI[(start + i) % 12]: g for i, g in enumerate(HOANG_DAO_SEQ)}


def hoang_dao_hours(day_branch: str) -> list[dict[str, Any]]:
    """Sáu giờ hoàng đạo của một ngày theo chi ngày."""
    gods = hour_gods(day_branch)
    return [{"branch": b, "branch_vi": CHI_VI[i], "window": WINDOWS[i], "than": gods[b], "than_vi": V.read(gods[b])}
            for i, b in enumerate(CHI) if gods[b] in HOANG_DAO_GOOD]


def folk_day(lunar: dict[str, Any] | None) -> list[dict[str, str]]:
    if not lunar:
        return []
    d = lunar.get("day")
    out = []
    if d in TAM_NUONG:
        out.append({"code": "TAM_NUONG", "vi": "Tam Nương"})
    if d in NGUYET_KY:
        out.append({"code": "NGUYET_KY", "vi": "Nguyệt Kỵ"})
    return out


def roles_for(action: str) -> list[dict[str, Any]]:
    return ROLES.get(action, ROLES_DEFAULT)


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


def _day(row: dict[str, Any], main: set[str] | None = None) -> dict[str, Any]:
    conf, sup = row.get("person_conflicts") or [], row.get("person_supports") or []
    if main is not None:  # chỉ người chính mới tính vào điểm; người phụ báo riêng
        row = {**row, "person_conflicts": [c for c in conf if c["person"] in main],
               "person_supports": [c for c in sup if c["person"] in main]}
    conf_other = [c for c in conf if main is not None and c["person"] not in main]
    pts = score(row)
    lv = level(pts)
    kept = {h["branch"] for h in row.get("hours") or []}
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
        "conflicts_other": rel(conf_other),
        # giờ hoàng đạo mà engine đã loại vì phá hoặc hình với ngày (bảng giờ đầy đủ ở "hoang_dao" của kết quả)
        "hd_off": [b for b in CHI if kept and b not in kept and hour_gods(row["day_ganzhi"][1])[b] in HOANG_DAO_GOOD],
        "tuc_ngay": folk_day(row.get("lunar")),
        "reasons_vi": row.get("review_reasons_vi") or [],
    }


def _ok(r: dict[str, Any], what: str) -> dict[str, Any]:
    if not r.get("ok"):
        err = r.get("error") or {}
        raise A.ApiError(422, err.get("code", "CLI_ERROR"), f"{what}: {err.get('message', 'không tính được')}")
    return r


def _person(p: Any, i: int, run: Callable[..., dict[str, Any]], action: str) -> dict[str, Any]:
    if not isinstance(p, dict):
        raise A.ApiError(400, "PERSON_INVALID", "mỗi người là một object {name, birth_date, role}")
    roles = {r["key"]: r for r in roles_for(action)}
    rk = p.get("role")
    if rk in (None, ""):
        # Không khai vai (API cũ): coi là người chính, xét mọi tục của việc như trước.
        role = _role("", "Người làm việc", True, tuple(TUC_FOR_ACTION.get(action, [])))
    elif rk in roles:
        role = roles[rk]
    else:
        raise A.ApiError(422, "ROLE_INVALID", f"vai '{str(rk)[:20]}' không có cho việc này; các vai: {', '.join(roles)}")
    name = str(p.get("name") or role["vi"] or f"Người {i + 1}").strip()[:40] or f"Người {i + 1}"
    try:
        bd = date.fromisoformat(str(p.get("birth_date")))
    except ValueError:
        raise A.ApiError(422, "BIRTH_DATE_REQUIRED", f"{name}: cần ngày sinh dương lịch dạng YYYY-MM-DD")
    # Tục lệ Việt tính theo năm âm lịch (Tết), theo lịch Việt của KHK; sinh trước 1968 dùng lịch tính ở UTC+8.
    try:
        if bd.year < vn_lunar.MIN_YEAR:
            ly, basis = vn_lunar.solar_to_lunar_pre1968(bd.day, bd.month, bd.year).year, vn_lunar.PRE1968_PROFILE_ID
        else:
            ly, basis = vn_lunar.solar_to_lunar(bd.day, bd.month, bd.year).year, vn_lunar.PROFILE_ID
    except vn_lunar.CalendarRangeError:
        raise A.ApiError(422, "BIRTH_YEAR_RANGE", f"{name}: năm sinh phải trong khoảng "
                                                  f"{vn_lunar.PRE1968_MIN_YEAR}–{vn_lunar.MAX_YEAR}")
    stamp = f"{bd.isoformat()} 12:00"
    # Tuổi xung hợp theo Bát Tự (trụ năm tính từ Lập Xuân), như engine Trạch Nhật yêu cầu (from_bat_tu).
    pil = _ok(run("lich", {"action": "pillars", "birth_time": stamp, "utc_offset": 7}), f"{name}: tứ trụ")
    lgz = "甲乙丙丁戊己庚辛壬癸"[(ly - 4) % 10] + year_branch(ly)
    return {"name": name, "role": role["key"], "role_vi": role["vi"], "main": bool(role["main"]),
            "tuc": list(role["tuc"]), "birth_date": bd.isoformat(), "year_ganzhi": pil["pillars"]["year"]["han"],
            "year_ganzhi_vi": pil["pillars"]["year"]["vi"], "lunar_birth_year": ly,
            "lunar_birth_year_vi": V.read(lgz), "birth_branch": year_branch(ly),
            "lunar_birth_ganzhi": lgz, "lunar_calendar": basis}


def _settle_roles(people: list[dict[str, Any]]) -> None:
    """Tên không trùng (engine nhận người theo tên); có người mượn tuổi thì chủ nhà thôi là người chính."""
    seen: dict[str, int] = {}
    for p in people:
        n = seen.get(p["name"], 0) + 1
        seen[p["name"]] = n
        if n > 1:
            p["name"] = f"{p['name']} {n}"[:44]
    if any(p["role"] == "muon_tuoi" for p in people):
        for p in people:
            if p["role"] == "chu_nha":
                p["main"] = False
                p["note_vi"] = "Đã có người mượn tuổi đứng lễ: chủ nhà chỉ báo xung tuổi để tránh mặt."


def tuc_viet(action: str, people: list[dict[str, Any]], lunar_years: list[int]) -> list[dict[str, Any]]:
    out = []
    for p in people:
        kinds = p.get("tuc", TUC_FOR_ACTION.get(action, []))
        if not kinds:
            continue
        for y in lunar_years:
            age = y - p["lunar_birth_year"] + 1
            item: dict[str, Any] = {"person": p["name"], "role_vi": p.get("role_vi", ""), "lunar_year": y,
                                    "lunar_year_vi": f"{y} ({CHI_VI[CHI.index(year_branch(y))]})", "tuoi_mu": age,
                                    "flags": []}
            if "kim_lau" in kinds and (k := kim_lau(age)):
                flag = {"code": "KIM_LAU", "vi": k["vi"]}
                if p.get("lunar_birth_ganzhi") in KIM_LAU_EXEMPT:
                    flag["note_vi"] = "Tuổi này thuộc 8 tuổi dân gian cho là không kỵ Kim Lâu."
                item["flags"].append(flag)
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
    action = str(payload.get("action") or "")
    people = [_person(p, i, run, action) for i, p in enumerate(raw_people)]
    _settle_roles(people)
    main = {p["name"] for p in people if p["main"]}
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
    days = sorted((_day(r, main) for r in rows), key=lambda d: d["date"])
    lunar_years = sorted({d["lunar"]["year"] for d in days if d.get("lunar")})
    counts = {lv["key"]: 0 for lv in SCALE}
    for d in days:
        counts[d["level"]] += 1
    warnings = list(tn.get("warnings") or [])
    tuc = tuc_viet(tn["action"], people, lunar_years)
    thang_cuoi = ([{"person": p["name"], "role_vi": p.get("role_vi", ""), **dai_loi(p["birth_branch"])}
                   for p in people if "dai_loi" in p.get("tuc", [])] if tn["action"] == "嫁娶" else [])
    if tuc:
        warnings.append("TUC_VIET_SEPARATE: Kim Lâu, Hoang Ốc, Tam Tai là tục dân gian Việt, sách Hiệp Kỷ Biện Phương Thư không có. "
                        "KHK tính theo tuổi mụ và năm âm lịch, báo riêng, không cộng vào điểm")
    if thang_cuoi:
        warnings.append("THANG_CUOI_TUC: tháng đại lợi cưới tính theo tuổi cô dâu. Hiệp Kỷ quyển 36 chép phép này để bác bỏ "
                        "(\"惑世誣民之尤甚者\", lừa đời dối dân hơn cả), nên KHK chỉ báo như một tục lệ, không cộng vào điểm")
    if any(p["lunar_calendar"] == vn_lunar.PRE1968_PROFILE_ID for p in people):
        warnings.append("LUNAR_PRE1968_UTC8: người sinh trước năm 1968: năm âm lịch tính theo múi giờ UTC+8, "
                        "như lịch in ở Việt Nam thời đó; chưa so từng ngày với lịch in")
    if any(not p["main"] for p in people):
        warnings.append("ROLE_SECONDARY: với người ở vai phụ, KHK chỉ báo ngày xung tuổi (nên tránh mặt); "
                        "điểm của ngày không đổi")
    return {
        "ok": True, "schema": SCHEMA, "action": tn["action"], "action_vi": tn["action_vi"],
        "range": tn["range"], "people": people, "roles": roles_for(tn["action"]), "site": tn_in.get("site"),
        "needs_site": tn["action"] in HOUSE | {"安牀", "移徙"} and "site" not in tn_in,
        "scale": SCALE, "counts": counts, "days": days, "tuc_viet": tuc, "thang_cuoi": thang_cuoi,
        "hoang_dao": {b: hoang_dao_hours(b) for b in CHI},
        "ruleset": {**tn["ruleset"], "score": "KHK_WEB_DISPLAY_SCALE_V1 (đổi từ các mức của sách, không phải xác suất)",
                    "tuc_viet": "Kim Lâu chia 9 dư 1·3·6·8; Hoang Ốc mốc 10 tuổi cung 1; Tam Tai theo tam hợp chi năm sinh; "
                                "Tam Nương ngày âm 3·7·13·18·22·27; Nguyệt Kỵ ngày âm 5·14·23",
                    "thang_cuoi": {**DAI_LOI_SOURCE, "use": "chỉ báo theo tuổi cô dâu, không tính điểm; tháng tính theo "
                                   "tháng âm lịch (tháng Giêng là Dần), tháng nhuận theo số tháng"},
                    "hoang_dao": "12 thần theo chi ngày, thứ tự như 六十日時辰定局 (Hiệp Kỷ quyển 32); chỉ tham khảo",
                    "roles": "KHK_WEB_ROLES_V1 (vai chính tính vào điểm, vai phụ chỉ báo xung)"},
        "boundaries": {**tn["boundaries"], "tuc_viet_rule_type": "FOLK_CUSTOM"},
        "warnings": warnings,
    }
