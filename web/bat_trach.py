"""Bát Trạch (hướng nhà) theo 陽宅十書 (Dương Trạch Thập Thư, đời Minh), bản chép trong 欽定古今圖書集成 博物彙編
藝術典 卷675–676 (堪輿部彙考) trên Wikisource.

Sách lấy năm sinh định "phúc nguyên" (福元, tức cung phúc đức, cung mệnh của người), rồi từ cung đó "khởi du niên"
(大遊年) ra tám phương: ba sao tốt, bốn sao xấu, và cung bản mệnh (伏位). Sách nói rõ chỉ người mới có bát quái,
nhà chỉ có tám phương: "九宮是八卦之名實在人生年福德不在居宅 蓋宅但可謂八方不可謂八卦".

Mô-đun chỉ an theo sách: cung mệnh, nhóm Đông tứ hay Tây tứ, sao của từng phương. Không chấm nhà, không khuyên sửa.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from typing import Any

import han_viet as V
import khk_api as A

SCHEMA = "KHK_BAT_TRACH_V1"
MIN_YEAR, MAX_YEAR = 1864, 2100
STEMS, BRANCHES = "甲乙丙丁戊己庚辛壬癸", "子丑寅卯辰巳午未申酉戌亥"

# Bát quái theo hậu thiên, thứ tự vòng (乾坎艮震巽離坤兌) mà bài "大遊年" đếm; số Lạc thư; phương; nhóm.
GUA = "乾坎艮震巽離坤兌"
GUA_VI = {"乾": "Càn", "坎": "Khảm", "艮": "Cấn", "震": "Chấn", "巽": "Tốn", "離": "Ly", "坤": "Khôn", "兌": "Đoài"}
LUOSHU = {1: "坎", 2: "坤", 3: "震", 4: "巽", 6: "乾", 7: "兌", 8: "艮", 9: "離"}
NUMBER = {g: n for n, g in LUOSHU.items()}
DIRECTION_VI = {"坎": "Bắc", "艮": "Đông Bắc", "震": "Đông", "巽": "Đông Nam", "離": "Nam", "坤": "Tây Nam",
                "兌": "Tây", "乾": "Tây Bắc"}
EAST = set("震巽坎離")  # "震巽坎離福德為東四位生人，乾坤艮兌福德為西四位生人"

# Bài 大遊年, nguyên văn từng câu: mỗi câu là sao của bảy cung còn lại, đếm theo vòng GUA từ cung kế tiếp.
YOU_NIAN = {"乾": "六天五禍絕延生", "坎": "五天生延絕禍六", "艮": "六絕禍生延天五", "震": "延生禍絕五天六",
            "巽": "天五六禍生絕延", "離": "六五絕延禍生天", "坤": "天延絕生禍五六", "兌": "生禍延絕六五天"}
# 吉星三 / 凶星 và 輔弼 (伏位) theo mục "吉星三 凶星五" của sách: tên sao, tên cửu tinh, hành.
STAR = {
    "生": {"han": "生氣", "vi": "Sinh Khí", "nine": "貪狼", "nine_vi": "Tham Lang", "element": "木", "group": "cat"},
    "天": {"han": "天乙", "vi": "Thiên Ất", "alias_vi": "Thiên Y", "nine": "巨門", "nine_vi": "Cự Môn", "element": "土",
           "group": "cat"},
    "延": {"han": "延年", "vi": "Diên Niên", "nine": "武曲", "nine_vi": "Vũ Khúc", "element": "金", "group": "cat"},
    "禍": {"han": "禍害", "vi": "Họa Hại", "nine": "祿存", "nine_vi": "Lộc Tồn", "element": "土", "group": "hung"},
    "六": {"han": "六煞", "vi": "Lục Sát", "nine": "文曲", "nine_vi": "Văn Khúc", "element": "水", "group": "hung"},
    "五": {"han": "五鬼", "vi": "Ngũ Quỷ", "nine": "廉貞", "nine_vi": "Liêm Trinh", "element": "火", "group": "hung"},
    "絕": {"han": "絕命", "vi": "Tuyệt Mệnh", "nine": "破軍", "nine_vi": "Phá Quân", "element": "金", "group": "hung"},
    "伏": {"han": "伏位", "vi": "Phục Vị", "nine": "輔弼", "nine_vi": "Phụ Bật", "element": "木", "group": "ban_cung"},
}
ELEMENT_VI = {"木": "Mộc", "火": "Hỏa", "土": "Thổ", "金": "Kim", "水": "Thủy"}

# Tam nguyên: "弘治十七年甲子以後上元 … 嘉靖四十三年以後中元 … 萬曆五十二年以後為下元", 180 năm một vòng.
YUAN_EPOCH = 1504
YUAN = [("上元", "Thượng nguyên"), ("中元", "Trung nguyên"), ("下元", "Hạ nguyên")]
# "男：上元甲子起一位 … 中元甲子起巳位即巽 … 下元甲子起兌位 … 以上逆數男五寄坤宮
#  女：上元甲子起五位 … 中元甲子起二位即坤 … 下元甲子起八位即艮 … 以上順數女五寄艮宮"
START = {"nam": (1, 4, 7), "nu": (5, 2, 8)}

SOURCE = {
    "work": "陽宅十書 (欽定古今圖書集成 博物彙編 藝術典 卷675–676 堪輿部彙考)",
    "fu_yuan": "生人之年值何卦此卦即為福德宮而男中五則寄坤宮女中五則寄艮宮",
    "yuan": "上元甲子一宮連中元起巽下兌間上五中二下八女男逆女順起根源",
    "you_nian": "乾六天五禍絕延生 坎五天生延絕禍六 艮六絕禍生延天五 震延生禍絕五天六 "
                "巽天五六禍生絕延 離六五絕延禍生天 坤天延絕生禍五六 兌生禍延絕六五天",
    "use": "數至吉星得地處宜居住開門凶星宜碾磨豬圈之類",
    "house": "九宮是八卦之名實在人生年福德不在居宅 蓋宅但可謂八方不可謂八卦",
    "couple": "大抵夫婦福德不同則當以夫為主耳",
}


def ganzhi(year: int) -> str:
    return STEMS[(year - 4) % 10] + BRANCHES[(year - 4) % 12]


def yuan_of(year: int) -> tuple[int, int, int]:
    """(nguyên 0..2, năm Giáp Tý mở nguyên, số năm từ Giáp Tý đó)."""
    k = (year - YUAN_EPOCH) % 180
    return k // 60, year - k % 60, k % 60


def fu_yuan(year: int, gender: str) -> dict[str, Any]:
    """Cung phúc nguyên (mệnh quái) của người sinh năm âm lịch `year`."""
    y, start_year, n = yuan_of(year)
    s = START[gender][y]
    num = (s - 1 - n) % 9 + 1 if gender == "nam" else (s - 1 + n) % 9 + 1
    gua = LUOSHU.get(num) or ("坤" if gender == "nam" else "艮")
    return {"year": year, "ganzhi": ganzhi(year), "ganzhi_vi": V.read(ganzhi(year)), "number": num, "gua": gua, "vi": GUA_VI[gua],
            "via_center": num == 5, "yuan": {"han": YUAN[y][0], "vi": YUAN[y][1], "from": start_year},
            "group": "dong" if gua in EAST else "tay",
            "group_vi": "Đông tứ mệnh" if gua in EAST else "Tây tứ mệnh"}


def directions(gua: str) -> list[dict[str, Any]]:
    """Tám phương với sao du niên khởi từ cung `gua` (cung bản mệnh là Phục Vị)."""
    i = GUA.index(gua)
    out = [{"gua": gua, "key": "伏"}]
    out += [{"gua": GUA[(i + k + 1) % 8], "key": YOU_NIAN[gua][k]} for k in range(7)]
    rows = []
    for x in out:
        st = STAR[x["key"]]
        rows.append({"gua": x["gua"], "gua_vi": GUA_VI[x["gua"]], "direction_vi": DIRECTION_VI[x["gua"]],
                     "star": {k: v for k, v in st.items()} | {"element_vi": ELEMENT_VI[st["element"]]}})
    return sorted(rows, key=lambda r: "坎艮震巽離坤兌乾".index(r["gua"]))


def _gender(v: Any) -> str:
    g = str(v or "").strip().lower()
    if g in ("nam", "male", "m"):
        return "nam"
    if g in ("nữ", "nu", "female", "f"):
        return "nu"
    raise A.ApiError(422, "GENDER_REQUIRED", "gender là 'nam' hoặc 'nữ' (nam nữ khởi cung khác nhau)")


def build(payload: Any, run: Any = None) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise A.ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    year = payload.get("year")
    if isinstance(year, bool) or not isinstance(year, int) or not MIN_YEAR <= year <= MAX_YEAR:
        raise A.ApiError(422, "YEAR_INVALID", f"year là năm sinh âm lịch, số nguyên {MIN_YEAR}–{MAX_YEAR}")
    gender = _gender(payload.get("gender"))
    me = fu_yuan(year, gender)
    out: dict[str, Any] = {
        "ok": True, "schema": SCHEMA, "gender": gender, "menh": me, "directions": directions(me["gua"]),
        "alt": None, "source": SOURCE,
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": False,
                       "note": "Chỉ an cung mệnh và sao tám phương theo sách, không chấm điểm nhà."},
        "warnings": [],
    }
    lichun = payload.get("year_ganzhi_lichun")
    if isinstance(lichun, str) and lichun != me["ganzhi"]:
        for y in (year - 1, year + 1):
            if ganzhi(y) == lichun and MIN_YEAR <= y <= MAX_YEAR:
                alt = fu_yuan(y, gender)
                out["alt"] = {"menh": alt, "directions": directions(alt["gua"])}
                out["warnings"].append(
                    f"YEAR_BOUNDARY: sinh giữa Tết và Lập Xuân. Theo năm âm lịch ({me['ganzhi']}) là cung {me['vi']}; "
                    f"theo Lập Xuân ({alt['ganzhi']}) là cung {alt['vi']}. Sách chỉ nói \"生人之年\" (năm sinh), không nói lấy mốc nào")
    return out
