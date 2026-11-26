"""KHK Kỳ Môn: thiên bàn, cửu tinh, bát môn, bát thần (phép 轉盤) dựng trên địa bàn của engine.

Quy tắc lấy từ 煙波釣叟歌 (Wikisource) và 遁甲演義 (程道生, bản 四庫, Wikisource):
- 歌: 九宮逢甲為直符 / 符上之門為直使 / 十時一易 / 值符常遣加時干 / 值使順逆遁宮去.
- 歌: 值符前三六合位, 太陰之神在前二, 後一宮中為九天, 後二之神為九地.
- 演義 卷一: 甲辰在五 天禽為直符 死門為直使 (cung 5 gửi Khôn 2).
- 演義 卷二: các ví dụ 假如… (dùng làm test) cho thấy:
  * tinh và thiên can xoay theo vòng 8 cung 1→8→3→4→9→2→7→6 (天禽 và can cung 5 đi cùng cung 2);
  * trực sử đếm từ cung tuần thủ theo số giờ trong tuần, dương thuận âm nghịch qua 1..9, gặp 5 gửi 2;
  * dương độn bát thần đi thuận vòng, âm độn đi nghịch (陰遁 直符臨二 → 前一九天臨七).
Ba thần 前一, 前四, 前五 (dương) sách đã nạp không ghi tên; KHK để tên thông dụng 螣蛇 白虎 玄武 và đánh dấu.
"""
from __future__ import annotations

STEMS = "甲乙丙丁戊己庚辛壬癸"
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
RING = (1, 8, 3, 4, 9, 2, 7, 6)  # 坎 艮 震 巽 離 坤 兌 乾 — thuận chiều kim đồng hồ
XUN_YI = {0: "戊", 10: "己", 20: "庚", 30: "辛", 40: "壬", 50: "癸"}  # 甲子戊 甲戌己 甲申庚 甲午辛 甲辰壬 甲寅癸
XUN_NAME = {0: "甲子", 10: "甲戌", 20: "甲申", 30: "甲午", 40: "甲辰", 50: "甲寅"}
STAR_VI = {"天蓬": "Thiên Bồng", "天芮": "Thiên Nhuế", "天沖": "Thiên Xung", "天輔": "Thiên Phụ", "天禽": "Thiên Cầm",
           "天心": "Thiên Tâm", "天柱": "Thiên Trụ", "天任": "Thiên Nhậm", "天英": "Thiên Anh"}
DOOR_VI = {"休": "Hưu", "生": "Sinh", "傷": "Thương", "杜": "Đỗ", "景": "Cảnh", "死": "Tử", "驚": "Kinh", "開": "Khai"}
SPIRITS = [  # (offset theo chiều độn, tên, nguồn)
    (0, "直符", "歌"), (1, "螣蛇", "協紀辨方書 卷35, 遁甲演義 卷3"), (2, "太陰", "歌"), (3, "六合", "歌"),
    (4, "白虎", "協紀辨方書 卷35, 遁甲演義 卷3"), (5, "玄武", "協紀辨方書 卷35, 遁甲演義 卷3"), (6, "九地", "歌"), (7, "九天", "歌"),
    # Dị danh của vị 4, 5: 勾陳, 朱雀 (奇門遁甲統宗 phần định nghĩa 八神; 協紀辨方書 卷35 ghi 「一説白虎作勾陳元武作朱雀」).
]
SPIRIT_VI = {"直符": "Trực Phù", "螣蛇": "Đằng Xà", "太陰": "Thái Âm", "六合": "Lục Hợp", "白虎": "Bạch Hổ",
             "玄武": "Huyền Vũ", "九地": "Cửu Địa", "九天": "Cửu Thiên"}
# Cách tên trong 煙波釣叟歌: thiên bàn can X trên địa bàn can Y.
SONG_PATTERNS = {
    ("戊", "丙"): ("龍返首", "Thanh Long phản thủ (甲加丙)"), ("丙", "戊"): ("鳥跌穴", "Phi điểu điệt huyệt (丙加甲)"),
    ("乙", "辛"): ("龍逃走", "Thanh Long đào tẩu (乙加辛)"), ("辛", "乙"): ("虎猖狂", "Bạch Hổ xương cuồng (辛加乙)"),
    ("癸", "丁"): ("蛇夭矯", "Đằng Xà yêu kiểu (癸加丁)"), ("丁", "癸"): ("雀投江", "Chu Tước đầu giang (丁加癸)"),
    ("庚", "丙"): ("白入熒", "Thái Bạch nhập Huỳnh (庚加丙)"), ("丙", "庚"): ("熒入白", "Huỳnh nhập Thái Bạch (丙加庚)"),
    ("庚", "癸"): ("大格", "Đại cách (庚加癸)"), ("庚", "己"): ("刑格", "Hình cách (庚加己)"), ("庚", "壬"): ("上格", "Thượng cách (庚加壬)"),
}
# Lục nghi kích hình (六儀擊刑): can nghi của trực phù trên thiên bàn rơi đúng cung này thì gọi tên cách. Chỉ gọi tên, không phán tốt xấu.
# Bảng cách A, 6 sách cổ độc lập chép cùng bảng (doi_chieu/luc_nghi_kich_hinh.md): 武經總要 後集卷二十一,
# 景祐遁甲符應經 (qua 欽定古今圖書集成 藝術典 卷705), 遁甲演義 卷2 (四庫全書本), 奇門遁甲統宗,
# 煙波釣叟歌 (theo địa chi), 太白陰經 卷九 (chỉ nêu ví dụ 甲子). Dị bản 甲辰臨三宮 (古今圖書集成 卷707) là chữ nhầm 三/四
# (chính câu đó giải 辰自刑, mà 辰 ở cung 4), nên không theo.
# Các sách đều nói 「甲子直符加三宮」: chỉ tính can nghi đang làm trực phù (nghi của tuần giờ), không tính nghi khác tình cờ tới cung ấy.
LIUYI_JIXING = {  # can nghi: (tuần giáp, tên Việt của tuần, cung kích hình)
    "戊": ("甲子", "Giáp Tý", 3), "己": ("甲戌", "Giáp Tuất", 2), "庚": ("甲申", "Giáp Thân", 8),
    "辛": ("甲午", "Giáp Ngọ", 9), "壬": ("甲辰", "Giáp Thìn", 4), "癸": ("甲寅", "Giáp Dần", 4),
}


class QimenError(Exception):
    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code, self.message = code, message


def _lodge(p: int) -> int:
    return 2 if p == 5 else p


def _ring_shift(src: int, dst: int) -> int:
    return (RING.index(_lodge(dst)) - RING.index(_lodge(src))) % 8


def _rot(p: int, k: int) -> int:
    return RING[(RING.index(p) + k) % 8]


def plates(dun: str, ju: int, hour_gz60: int, earth: dict[int, str], stars: dict[int, str], doors: dict[int, str]) -> dict:
    """dun YANG/YIN, ju 1..9, hour_gz60 0..59 (0 = 甲子), earth: {cung: can} từ engine."""
    if dun not in ("YANG", "YIN") or not (1 <= ju <= 9) or not (0 <= hour_gz60 < 60):
        raise QimenError("QIMEN_INPUT_INVALID", "dun/ju/giờ không hợp lệ")
    xun = hour_gz60 - hour_gz60 % 10
    lead_yi = XUN_YI[xun]
    where = {s: p for p, s in earth.items()}
    lead_palace = where[lead_yi]
    zhifu_star = stars[lead_palace]
    zhishi_door = doors[_lodge(lead_palace)]
    hour_stem = STEMS[hour_gz60 % 10]
    target_stem = lead_yi if hour_stem == "甲" else hour_stem
    target = where[target_stem]
    # Thiên bàn: tinh + can địa bàn của cung gốc dời cùng nhau trên vòng 8 cung.
    k = _ring_shift(lead_palace, target)
    heaven = {}
    for p in RING:
        q = _rot(p, k)
        moved = [(stars[p], earth[p])] + ([(stars[5], earth[5])] if p == 2 else [])
        heaven[q] = moved
    # Trực sử: đếm số giờ trong tuần, dương thuận âm nghịch qua 9 cung.
    steps = hour_gz60 % 10
    d = 1 if dun == "YANG" else -1
    zs_palace = (lead_palace - 1 + d * steps) % 9 + 1
    kd = _ring_shift(lead_palace, zs_palace)
    door_at = {_rot(p, kd): doors[p] for p in RING}
    # Bát thần: trực phù ở cung trực phù tinh tới; dương thuận, âm nghịch.
    zf_palace = _lodge(target)
    spirit_at = {}
    for off, name, src in SPIRITS:
        spirit_at[_rot(zf_palace, off if dun == "YANG" else -off)] = (name, src)
    palaces = []
    for p in (1, 2, 3, 4, 5, 6, 7, 8, 9):
        if p == 5:
            palaces.append({"palace": 5, "earth_stem": earth[5], "lodged_in": 2})
            continue
        h = heaven[p]
        sp = spirit_at[p]
        earth_all = [earth[p]] + ([earth[5]] if p == 2 else [])
        palaces.append({
            "palace": p, "earth_stem": earth[p], "earth_stems": earth_all,
            "heaven_stems": [s for _, s in h], "stars": [st for st, _ in h],
            "door": door_at[p], "spirit": sp[0], "spirit_source": sp[1],
            "patterns": [{"key": SONG_PATTERNS[(s, e)][0], "vi": SONG_PATTERNS[(s, e)][1], "heaven": s, "earth": e}
                         for _, s in h for e in earth_all if (s, e) in SONG_PATTERNS]
            + [{"key": "六儀擊刑", "vi": f"Lục nghi kích hình (六儀擊刑): {s} ({LIUYI_JIXING[s][1]}) tới cung {p}", "heaven": s}
               for _, s in h if s == lead_yi and LIUYI_JIXING[s][2] == p],
        })
    by_p = {x["palace"]: x for x in palaces}
    dunjia = []
    for x in palaces:
        if x["palace"] == 5:
            continue
        hs = x["heaven_stems"]
        if "丙" in hs and x["door"] == "生" and "丁" in x["earth_stems"]:
            dunjia.append({"palace": x["palace"], "key": "天遁", "vi": "Thiên độn: 生門 + thiên 丙 + địa 丁"})
        if "乙" in hs and x["door"] == "開" and "己" in x["earth_stems"]:
            dunjia.append({"palace": x["palace"], "key": "地遁", "vi": "Địa độn: 開門 + thiên 乙 + địa 己"})
        if "丁" in hs and x["door"] == "休" and x["spirit"] == "太陰":
            dunjia.append({"palace": x["palace"], "key": "人遁", "vi": "Nhân độn: 休門 + thiên 丁 + 太陰"})
    fuyin = k == 0
    fanyin = k == 4
    return {
        "xun": XUN_NAME[xun], "xun_yi": lead_yi, "xun_palace": lead_palace,
        "zhifu": {"star": zhifu_star, "vi": STAR_VI[zhifu_star], "to_palace": _lodge(target), "hour_stem_used": target_stem},
        "zhishi": {"door": zhishi_door + "門", "vi": DOOR_VI[zhishi_door], "to_palace": _lodge(zs_palace),
                   "counted_palace": zs_palace},
        "palaces": palaces, "by_palace": by_p, "three_dun": dunjia,
        "star_fuyin": fuyin, "star_fanyin": fanyin,
    }
