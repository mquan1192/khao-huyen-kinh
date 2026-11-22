"""KHK Thái Ất 歲計 theo 太乙金鏡式經 (王希明, bản 四庫全書 trên Wikisource).

Mọi quy tắc ở đây lấy từ chữ trong sách, có ghi quyển:
- 卷一 推上元積年: 自上元混沌甲子之嵗至今大唐甲子嵗(開元十二年, 724) 積得 1,937,281 筭;
  上考往古每年减一筭, 下檢將来每年加一筭.
- 卷一: 積年 去 360 去 72 → 入元局; 去 24 約 3 → 太乙宮 (命起一宮順行八宮不遊中五).
- 卷一: 天目 去 18, 命起武徳順行十六神, 遇隂徳大武重留.
- 卷一: 計神 去 60, 命起寅 (bảng 陽局立成 卷三 cho thấy đi nghịch 寅丑子亥…).
- 卷二: 十六神 tên và vị trí; 九宮 太乙 (一乾 二離 三艮 四震 六兌 七坤 八坎 九巽).
- 卷二 運式之儀 第五: 以計神加和徳宫求文昌所臨宫 → 始擊 (客目).
- 卷二 第八: 置筭 — 天目在正宫則按本數, 間神則加一數, 行筭至太乙宫止;
  若得十置一, 若得二十四棄二十置四.
- 卷一/卷四: 嵗計直門 — 積年 去 240 約 30, 命起開門, 次休生左行八門.
- 卷三: 陽局/隂局立成 (72 局 × 2) dùng để kiểm toàn bộ quy tắc trên.

Ngoài sách (đánh dấu rõ trong output): 參將 = 大將 × 3 lấy hàng đơn vị (sách không nêu
công thức, nhưng mọi ví dụ 卷五 và hàng đầu bảng 卷三 đều khớp); 算 20/30/40 → 2/3/4 suy theo
"餘皆以例而推之".
"""
from __future__ import annotations

import re
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "data"
SOURCE_FILES = {
    "juan01": ("taiyi_jinjing_juan01.wikisource.txt", "5a80bec02baf508fffbb33667ff30cf5ae8f3dd77903a51f5f1b312c88588d30"),
    "juan02": ("taiyi_jinjing_juan02.wikisource.txt", "3c55547ebce9b8463bbb1e22665a78a2d03bef11c8955578a7a632cd65c88f24"),
    "juan03": ("taiyi_jinjing_juan03.wikisource.txt", "3d5747eebfb7d102c64475310ff11badc7ebffc325a67e8a25d4c396c1227378"),
}

EPOCH_YEAR = 724  # 唐開元十二年 甲子
EPOCH_ACCUMULATED = 1_937_281
PROFILE = "TAIYI_JINJING_SIKU_SUIJI_V1"

# 十六神 theo 卷二, vòng thuận 子→丑→艮→寅…→亥.
RING16 = [("子", "地主"), ("丑", "陽德"), ("艮", "和德"), ("寅", "呂申"), ("卯", "高叢"), ("辰", "太陽"),
          ("巽", "大炅"), ("巳", "大神"), ("午", "大威"), ("未", "天道"), ("坤", "大武"), ("申", "武德"),
          ("酉", "太蔟"), ("戌", "陰主"), ("乾", "陰德"), ("亥", "大義")]
GOD_VI = {"地主": "Địa Chủ", "陽德": "Dương Đức", "和德": "Hòa Đức", "呂申": "Lã Thân", "高叢": "Cao Tùng",
          "太陽": "Thái Dương", "大炅": "Đại Quýnh", "大神": "Đại Thần", "大威": "Đại Uy", "天道": "Thiên Đạo",
          "大武": "Đại Vũ", "武德": "Vũ Đức", "太蔟": "Thái Thốc", "陰主": "Âm Chủ", "陰德": "Âm Đức", "大義": "Đại Nghĩa"}
POS = {p: i for i, (p, _) in enumerate(RING16)}
GOD_INDEX = {g: i for i, (_, g) in enumerate(RING16)}
# 正宮 ở vòng 16 và số cung 太乙 (卷二).
PALACE_AT = {"乾": 1, "午": 2, "艮": 3, "卯": 4, "酉": 6, "坤": 7, "子": 8, "巽": 9}
PALACE_POS = {n: POS[p] for p, n in PALACE_AT.items()}
PALACE_HAN = {1: "乾", 2: "離", 3: "艮", 4: "震", 5: "中", 6: "兌", 7: "坤", 8: "坎", 9: "巽"}
PALACE_VI = {1: "Càn 1", 2: "Ly 2", 3: "Cấn 3", 4: "Chấn 4", 5: "Trung 5", 6: "Đoài 6", 7: "Khôn 7", 8: "Khảm 8", 9: "Tốn 9"}
ROLES = ("治天", "治地", "治人")
ROLES_VI = {"治天": "trị thiên", "治地": "trị địa", "治人": "trị nhân"}
DOORS = ("開", "休", "生", "傷", "杜", "景", "死", "驚")
DOOR_VI = {"開": "Khai", "休": "Hưu", "生": "Sinh", "傷": "Thương", "杜": "Đỗ", "景": "Cảnh", "死": "Tử", "驚": "Kinh"}
STEMS = "甲乙丙丁戊己庚辛壬癸"
# 合神 = lục hợp của Thái Tuế (卷一: 假令太嵗在子合神在丑).
HE = {"子": "丑", "丑": "子", "寅": "亥", "亥": "寅", "卯": "戌", "戌": "卯", "辰": "酉", "酉": "辰",
      "巳": "申", "申": "巳", "午": "未", "未": "午"}
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"

# 天目 18 bước (卷一: 命起武徳順行十六神遇隂徳大武重留). Âm cục lấy từ bảng 隂局 卷三.
def _cycle(start: str, doubled: tuple[str, str]) -> list[str]:
    out, i = [], GOD_INDEX[start]
    while len(out) < 18:
        g = RING16[i % 16][1]
        out.append(g)
        if g in doubled:
            out.append(g)
        i += 1
    return out[:18]


TIANMU_YANG = _cycle("武德", ("陰德", "大武"))
TIANMU_YIN = _cycle("呂申", ("大炅", "和德"))
YANG_PALACES = (1, 2, 3, 4, 6, 7, 8, 9)
YIN_PALACES = (9, 8, 7, 6, 4, 3, 2, 1)


class TaiyiError(Exception):
    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code, self.message = code, message


def accumulated_years(year: int) -> int:
    if not isinstance(year, int) or isinstance(year, bool):
        raise TaiyiError("YEAR_INVALID", "year phải là số nguyên (năm dương lịch của năm can chi cần xem)")
    acc = EPOCH_ACCUMULATED + (year - EPOCH_YEAR)
    if acc <= 0:
        raise TaiyiError("YEAR_OUT_OF_RANGE", "trước thượng nguyên")
    return acc


def _one_based(v: int, m: int) -> int:
    r = v % m
    return m if r == 0 else r


def ju_of(acc: int) -> int:
    """入元局 1..72: 去 360 rồi 去 72 (một-cơ-sở, 筭外)."""
    return _one_based(_one_based(acc, 360), 72)


def count_suan(start_pos: int, taiyi_palace: int) -> int:
    """卷二 第八: 正宮按本數, 間神加一, 行筭(順) 至太乙宮止."""
    target = PALACE_POS[taiyi_palace]
    first = RING16[start_pos][0]
    total = PALACE_AT.get(first, 1)
    if first in PALACE_AT and start_pos == target:
        return total
    i = (start_pos + 1) % 16
    while i != target:
        total += PALACE_AT.get(RING16[i][0], 0)
        i = (i + 1) % 16
    return total


def general_palace(suan: int) -> dict:
    """大將: hàng đơn vị; 十→一, 二十/三十/四十→二/三/四 (卷二 若得十置一; 餘皆以例而推之)."""
    big = suan % 10 or suan // 10
    deputy = (big * 3) % 10
    return {"big": big, "deputy": deputy}


def ju_chart(ju: int, dun: str = "YANG") -> dict:
    if not (1 <= ju <= 72):
        raise TaiyiError("JU_INVALID", "cục từ 1 đến 72")
    yang = dun == "YANG"
    palace = (YANG_PALACES if yang else YIN_PALACES)[(ju - 1) // 3 % 8]
    tianmu = (TIANMU_YANG if yang else TIANMU_YIN)[(ju - 1) % 18]
    jishen_start = BRANCHES.index("寅" if yang else "申")
    jishen = BRANCHES[(jishen_start - (ju - 1)) % 12]
    tm_pos = GOD_INDEX[tianmu]
    shiji_pos = (tm_pos + POS["艮"] - POS[jishen]) % 16
    host = count_suan(tm_pos, palace)
    guest = count_suan(shiji_pos, palace)
    return {"ju": ju, "dun": dun, "taiyi_palace": palace, "tianmu": tianmu, "jishen": jishen,
            "shiji": RING16[shiji_pos][1], "host_suan": host, "guest_suan": guest,
            "host_generals": general_palace(host), "guest_generals": general_palace(guest)}


def relations(c: dict) -> list[dict]:
    """Chỉ các quan hệ định nghĩa được bằng cung (卷三). 迫/擊 theo 'tiền/hậu nhất thần' chưa tính vì sách
    không nói rõ chiều 'tiền' trên vòng 16 thần."""
    tp = c["taiyi_palace"]
    pos_palace = lambda god: PALACE_AT.get(RING16[GOD_INDEX[god]][0])  # None nếu ở 間神
    out = []
    wenchang_p = pos_palace(c["tianmu"])
    shiji_p = pos_palace(c["shiji"])
    opposite = {1: 9, 9: 1, 2: 8, 8: 2, 3: 7, 7: 3, 4: 6, 6: 4}
    if shiji_p == tp:
        out.append({"key": "掩", "vi": "Yểm: Thủy Kích lâm cung Thái Ất", "source": "卷三 推掩法"})
    gens = {"主大將": c["host_generals"]["big"], "主參將": c["host_generals"]["deputy"],
            "客大將": c["guest_generals"]["big"], "客參將": c["guest_generals"]["deputy"]}
    inmates = [k for k, v in gens.items() if v == tp]
    if wenchang_p == tp:
        inmates.insert(0, "文昌")
    if inmates:
        out.append({"key": "囚", "vi": "Tù: " + ", ".join(inmates) + " cùng cung Thái Ất", "source": "卷三 推囚法"})
    if c["host_generals"]["big"] == c["guest_generals"]["big"] or c["host_generals"]["deputy"] == c["guest_generals"]["deputy"]:
        out.append({"key": "關", "vi": "Quan: tướng chủ và tướng khách cùng cung", "source": "卷三 推闗法"})
    if shiji_p and opposite.get(tp) == shiji_p or opposite.get(tp) in (c["guest_generals"]["big"], c["guest_generals"]["deputy"]):
        out.append({"key": "格", "vi": "Cách: Thủy Kích hoặc tướng khách ở cung đối Thái Ất", "source": "卷三 推格法"})
    if wenchang_p and opposite.get(tp) == wenchang_p:
        out.append({"key": "對", "vi": "Đối: Văn Xương ở cung đối Thái Ất", "source": "卷三 推對法"})
    return out


def year_chart(year: int) -> dict:
    acc = accumulated_years(year)
    ju = ju_of(acc)
    c = ju_chart(ju, "YANG")
    r24 = _one_based(acc, 24)
    gz = _one_based(acc, 60) - 1
    yb = BRANCHES[gz % 12]
    hexin = HE[yb]
    door = DOORS[(_one_based(acc, 240) - 1) // 30]
    year_in_door = (_one_based(acc, 240) - 1) % 30 + 1
    return {"year": year, "accumulated_years": acc, "profile": PROFILE, "year_ganzhi": STEMS[gz % 10] + BRANCHES[gz % 12],
            "hexin": hexin, "ji": (_one_based(acc, 360) - 1) // 60 + 1, "year_in_palace": (r24 - 1) % 3 + 1, "role": ROLES[(r24 - 1) % 3],
            "door": door, "year_in_door": year_in_door, **c, "relations": relations(c)}


# ---------------------------------------------------------------- đối chiếu với bảng 卷三

_NORM = str.maketrans({"徳": "德", "隂": "陰", "髙": "高", "吕": "呂", "夘": "卯", "戊": "戌", "昻": "昂"})
_ALIAS = {"太炅": "大炅", "太神": "大神", "大蔟": "太蔟"}
_NUM = "一二三四五六七八九十"


def _cn(s: str) -> int:
    if s == "十":
        return 10
    if "十" in s:
        a, b = s.split("十")
        return (_NUM.index(a) + 1 if a else 1) * 10 + (_NUM.index(b) + 1 if b else 0)
    return _NUM.index(s) + 1


def source_text(key: str) -> str:
    import hashlib
    name, sha = SOURCE_FILES[key]
    raw = (DATA / name).read_bytes()
    if hashlib.sha256(raw).hexdigest() != sha:
        raise TaiyiError("SOURCE_CHECKSUM_FAIL", name)
    return raw.decode("utf-8")


def parse_lizheng_tables() -> dict[str, list[dict]]:
    """Tách 陽局/隂局立成 卷三 thành 72 + 72 hàng (局, 太乙, 天目, 主筭, 客目, 客筭, 計神)."""
    t = source_text("juan03").translate(_NORM)
    for a, b in _ALIAS.items():
        t = t.replace(a, b)
    a = t.index("陽局天目地目計神")
    b = t.index("陰局天目地目計神")
    c = t.index("五子元積年立成法", b)
    gods = "|".join(sorted(GOD_INDEX, key=len, reverse=True))
    num = f"[{_NUM}]+"
    out = {}
    for key, seg in (("YANG", t[a:b]), ("YIN", t[b:c])):
        body = seg[seg.index("計神", seg.index("客目")) + 2:]
        toks = re.findall(rf"({gods})|({num})|([{BRANCHES}乾坤艮巽])", body)
        flat = [x for tok in toks for x in tok if x]
        rows, i = [], 0
        while i < len(flat):
            # tìm số cục kế tiếp
            if flat[i] in GOD_INDEX or not re.fullmatch(num, flat[i]) or _cn(flat[i]) != len(rows) + 1:
                i += 1
                continue
            j = i + 1
            nums, names, branch = [], [], None
            while j < len(flat) and branch is None:
                x = flat[j]
                if x in GOD_INDEX:
                    names.append(x)
                elif re.fullmatch(num, x):
                    nums.append(_cn(x))
                elif len(names) == 2 and x in BRANCHES:
                    branch = x
                j += 1
            # nums: [太乙, 主筭, 客筭]; riêng hàng 1 ghi cả tướng: [太乙, 主筭, 大, 參, 客筭, 大, 參]
            guest = nums[4] if len(nums) >= 7 else nums[2]
            rows.append({"ju": len(rows) + 1, "taiyi_palace": nums[0], "tianmu": names[0], "host_suan": nums[1],
                         "shiji": names[1], "guest_suan": guest, "jishen": branch,
                         "generals_listed": nums[2:4] + nums[5:7] if len(nums) >= 7 else None})
            i = j
            if len(rows) == 72:
                break
        out[key] = rows
    return out
