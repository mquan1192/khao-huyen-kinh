"""Phần bổ sung cho lá Bát Tự: nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát.

Nằm ngoài gói engine niêm phong. Mọi bảng dưới đây chép theo 三命通會 (Tam Mệnh Thông Hội) quyển 1 đến 3,
bản chép zh.wikisource (chữ giản thể, đọc ngày 2026-11-25). Câu trích trong SOURCES giữ nguyên chữ của bản chép,
kể cả chỗ bản chép lẫn 已/巳/己. Chỉ nêu dữ kiện "an ở đâu", không phán cát hung.

Thiên Đức: 三命通會 chỉ nêu 4 tháng đầu, nên bảng đủ 12 tháng lấy theo 神峰通考, 星學大成 và 協紀辨方書 卷五
(ba sách trùng nhau, trùng cả 4 tháng của 三命通會). Bảng đối chiếu giữa các sách: sources/doi_chieu.yaml.

Chưa an (bản chép không đủ bảng hoặc dị bản chưa đối được): Văn Xương (bài "文昌贵" trong bản chép hỏng chữ),
Học Đường, Từ Quán, Thái Cực, Tam Kỳ, Nguyên Thần, Thiên La Địa Võng.
"""
from __future__ import annotations

from itertools import combinations
from typing import Any

PROFILE_ID = "KHK_BAT_TU_BO_SUNG_V1"
SOURCE_ID = "sanming_tonghui"

STEMS = "甲乙丙丁戊己庚辛壬癸"
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
STEMS_VI = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"]
BRANCHES_VI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]
PILLAR_VI = {"year": "năm", "month": "tháng", "day": "ngày", "hour": "giờ", "dayun": "đại vận", "liunian": "lưu niên"}
ORDER = ("year", "month", "day", "hour")


def _b(branch: str) -> str:
    return BRANCHES_VI[BRANCHES.index(branch)]


def _s(stem: str) -> str:
    return STEMS_VI[STEMS.index(stem)]


SOURCES = {
    "nap_am": {"section": "卷一 总论纳音; 释六十甲子性质吉凶", "text": "纳音之法，同类娶妻，隔八生子，律吕相生之法也"},
    "truong_sinh": {"section": "卷二 论天干阴阳生死; 论五行旺相休囚死并寄生十二宫",
                    "text": "五行寄生十二宫：长生、沐浴、冠带、临官、帝旺、衰、病、死、墓、绝、胎、养 … 阳生阴死，阳死阴生，循环逆顺，变化见矣"},
    "tuan_khong": {"section": "卷三 论空亡", "text": "故以甲旬尽处曰空亡，盖有是位而无禄，曰空；有支而无干，曰亡"},
    "triet_lo": {"section": "卷三 论空亡", "text": "故甲己见申酉，乙庚见午未，丙辛见辰巳，丁壬见寅卯，戊癸见戌亥"},
    "can_hop": {"section": "卷二 论十干合", "text": "唯阴见阳，阳见阴为合"},
    "luc_hop": {"section": "卷二 论支元六合", "text": "子合丑，寅合亥"},
    "tam_hop": {"section": "卷二 论支元三合", "text": "若三字缺一则化不成局"},
    "luc_xung": {"section": "卷二 论冲击", "text": "地支取七位为冲，犹天干取七位为煞之义"},
    "tam_hinh": {"section": "卷二 论三刑",
                 "text": "极十数而为无礼之刑；寅逆至巳，巳逆至申，极十数而为无恩之刑；丑顺至戌，戌顺至未，极十数而为恃势之刑"},
    "tu_hinh": {"section": "卷二 论三刑", "text": "辰午酉亥何以谓之自刑"},
    "luc_hai": {"section": "卷二 论六害", "text": "六害者，十二支凌战之辰也"},
    "loc": {"section": "卷三 论十干禄", "text": "所以甲禄寅，乙禄卯，庚禄申，辛禄酉，壬禄亥，癸禄子，丙禄已，丁禄午，戊寄已，已寄午"},
    "duong_nhan": {"section": "卷三 论羊刃", "text": "故羊刃常居禄前一辰 … 子平以甲丙戊庚壬五阳干有刃"},
    "kim_du": {"section": "卷三 论金舆", "text": "故金舆常居禄前二辰"},
    "thien_at": {"section": "卷三 论天乙贵人", "text": "所以牛羊为贵 … 所以鼠猴为贵 … 故寻寄火贵于酉亥，寄水贵于卯巳 … 故以马虎为贵"},
    "dich_ma": {"section": "卷三 论驿马", "text": "寅午戌生人，马在申 … 申子辰人，马在寅 … 巳酉丑人，马在亥 … 亥卯未人，马在巳"},
    "tuong_tinh": {"section": "卷二 论将星华盖", "text": "故以三合中位谓之将星"},
    "hoa_cai": {"section": "卷二 论将星华盖", "text": "故以三合底处得库谓之华盖"},
    "ham_tri": {"section": "卷二 论咸池", "text": "寅午戌卯、已酉丑午、申子辰酉、亥卯未子即长生第二位沐浴之宫是也"},
    "kiep_sat": {"section": "卷三 论劫煞亡神", "text": "劫在五行绝处，亡在五行临官，俱属寅申巳亥"},
    "vong_than": {"section": "卷三 论劫煞亡神", "text": "劫在五行绝处，亡在五行临官，俱属寅申巳亥"},
    "co_than": {"section": "卷三 论孤辰寡宿", "text": "如亥子丑逐方三位，进前一辰见寅为孤，退后一辰见戌为寡"},
    "qua_tu": {"section": "卷三 论孤辰寡宿", "text": "如亥子丑逐方三位，进前一辰见寅为孤，退后一辰见戌为寡"},
    "nguyet_duc": {"section": "卷三 论天月德",
                   "text": "申子辰会酉出，庚入垣于壬；亥卯未会干出，丙入垣于甲；寅午戌会卯出，甲入垣于丙；巳酉丑会子出，壬入垣于庚"},
    "nguyet_duc_hop": {"section": "卷三 论天月德",
                       "text": "月备合，如正月丙与辛合，二月甲与己合，三月壬与丁合，四月庚与乙合，余照此",
                       "note": "月备合 là chữ chép nhầm của 月德合 (古今圖書集成 第599卷 chép 月德合). Sáu sách cùng một bảng, không có dị bản: "
                               "三命通會, 五行精紀 (月合), 玉照定真經, 御定星厯考原, 欽定協紀辨方書, 玉匣記."},
    "thien_duc": {"source_id": "shenfeng_tongkao", "section": "神峰通考 (论女命); 星學大成 卷一 論天德貴人歌; 協紀辨方書 卷五 天德",
                  "text": "天德贵人，正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚之例",
                  "note": "Tháng Mão, Ngọ, Dậu, Tý sách ghi quẻ 坤 乾 艮 巽; trên lá số xét chi Thân, Hợi, Dần, Tỵ "
                          "(神峰通考: 「二月生见申字 … 五月生见亥字 … 八月生见寅字」)."},
}

# Số sách theo từng cách ở các điểm có dị bản (chi tiết và câu trích: sources/doi_chieu.yaml, docs/DOI_CHIEU_SACH.md).
DOI_CHIEU = {
    "thien_at": "bt_thien_at", "loc": "bt_loc", "duong_nhan": "bt_duong_nhan", "truong_sinh": "bt_truong_sinh_tho",
    "thien_duc": "bt_thien_duc", "nguyet_duc": "bt_nguyet_duc", "nguyet_duc_hop": "bt_nguyet_duc_hop", "dich_ma": "bt_sao_tam_hop", "ham_tri": "bt_sao_tam_hop",
    "kiep_sat": "bt_sao_tam_hop",
}

# --------------------------------------------------------------------------- nạp âm

# Ba mươi cặp theo đề mục 「释六十甲子性质吉凶」. Tên Hán ghi dạng phồn thể thông dụng; bản chép viết 金泊金, 砂中金, 砂中土.
_NAP_AM = [
    ("海中金", "Hải Trung Kim"), ("爐中火", "Lư Trung Hỏa"), ("大林木", "Đại Lâm Mộc"), ("路旁土", "Lộ Bàng Thổ"), ("劍鋒金", "Kiếm Phong Kim"),
    ("山頭火", "Sơn Đầu Hỏa"), ("澗下水", "Giản Hạ Thủy"), ("城頭土", "Thành Đầu Thổ"), ("白蠟金", "Bạch Lạp Kim"), ("楊柳木", "Dương Liễu Mộc"),
    ("井泉水", "Tuyền Trung Thủy"), ("屋上土", "Ốc Thượng Thổ"), ("霹靂火", "Tích Lịch Hỏa"), ("松柏木", "Tùng Bách Mộc"), ("長流水", "Trường Lưu Thủy"),
    ("沙中金", "Sa Trung Kim"), ("山下火", "Sơn Hạ Hỏa"), ("平地木", "Bình Địa Mộc"), ("壁上土", "Bích Thượng Thổ"), ("金箔金", "Kim Bạch Kim"),
    ("覆燈火", "Phú Đăng Hỏa"), ("天河水", "Thiên Hà Thủy"), ("大驛土", "Đại Trạch Thổ"), ("釵釧金", "Thoa Xuyến Kim"), ("桑柘木", "Tang Đố Mộc"),
    ("大溪水", "Đại Khê Thủy"), ("沙中土", "Sa Trung Thổ"), ("天上火", "Thiên Thượng Hỏa"), ("石榴木", "Thạch Lựu Mộc"), ("大海水", "Đại Hải Thủy"),
]
_ELEMENT_OF = {"金": "Kim", "木": "Mộc", "水": "Thủy", "火": "Hỏa", "土": "Thổ"}
# Tên Việt quen dùng lệch chữ Hán ở ba chỗ; ghi rõ để người đọc đối chiếu.
NAP_AM_VI_NOTE = {"井泉水": "bản chép viết 井泉水 (Tỉnh Tuyền Thủy); lịch Việt và một số sách viết 泉中水", "大驛土": "chữ Hán đọc Đại Dịch Thổ", "桑柘木": "chữ Hán đọc Tang Chá Mộc"}


def cycle_index(ganzhi: str) -> int:
    """Vị trí 0..59 của một cặp can chi trong lục thập hoa giáp."""
    s, b = STEMS.index(ganzhi[0]), BRANCHES.index(ganzhi[1])
    if (s - b) % 2:
        raise ValueError(f"can chi không hợp lệ: {ganzhi}")
    return (6 * s - 5 * b) % 60


def nap_am(ganzhi: str) -> dict[str, Any]:
    han, vi = _NAP_AM[cycle_index(ganzhi) // 2]
    out = {"han": han, "vi": vi, "element": _ELEMENT_OF[han[-1]]}
    if han in NAP_AM_VI_NOTE:
        out["note"] = NAP_AM_VI_NOTE[han]
    return out


# --------------------------------------------------------------------------- thập nhị trường sinh

STAGES = ["長生", "沐浴", "冠帶", "臨官", "帝旺", "衰", "病", "死", "墓", "絕", "胎", "養"]
STAGES_VI = ["Trường Sinh", "Mộc Dục", "Quan Đới", "Lâm Quan", "Đế Vượng", "Suy", "Bệnh", "Tử", "Mộ", "Tuyệt", "Thai", "Dưỡng"]
# Chi trường sinh của mười can: can dương đi thuận, can âm đi nghịch; Mậu theo Bính, Kỷ theo Đinh (hỏa thổ đồng cung).
_SINH = {"甲": "亥", "丙": "寅", "戊": "寅", "庚": "巳", "壬": "申", "乙": "午", "丁": "酉", "己": "酉", "辛": "子", "癸": "卯"}


def truong_sinh(stem: str, branch: str) -> dict[str, Any]:
    start, b = BRANCHES.index(_SINH[stem]), BRANCHES.index(branch)
    i = (b - start) % 12 if STEMS.index(stem) % 2 == 0 else (start - b) % 12
    return {"han": STAGES[i], "vi": STAGES_VI[i], "index": i}


# --------------------------------------------------------------------------- tuần không

def tuan_khong(ganzhi: str) -> dict[str, Any]:
    """Tuần chứa cặp can chi và hai chi không có can trong tuần ấy."""
    idx = cycle_index(ganzhi)
    head = idx - idx % 10
    head_gz = STEMS[head % 10] + BRANCHES[head % 12]
    void = [BRANCHES[(head + 10) % 12], BRANCHES[(head + 11) % 12]]
    return {"tuan": head_gz, "tuan_vi": f"{_s(head_gz[0])} {_b(head_gz[1])}", "void": void, "void_vi": [_b(v) for v in void]}


_TRIET_LO = {"甲": "申酉", "己": "申酉", "乙": "午未", "庚": "午未", "丙": "辰巳", "辛": "辰巳", "丁": "寅卯", "壬": "寅卯", "戊": "戌亥", "癸": "戌亥"}

# --------------------------------------------------------------------------- hợp xung hình hại

_CAN_HOP = {frozenset("甲己"): ("Thổ", "中正之合", "trung chính"), frozenset("乙庚"): ("Kim", "仁義之合", "nhân nghĩa"),
            frozenset("丙辛"): ("Thủy", "威制之合", "uy chế"), frozenset("丁壬"): ("Mộc", "淫慝之合", "dâm thắc"),
            frozenset("戊癸"): ("Hỏa", "無情之合", "vô tình")}
_LUC_HOP = {frozenset(p) for p in ("子丑", "寅亥", "卯戌", "辰酉", "巳申", "午未")}
_LUC_HAI = {frozenset(p) for p in ("子未", "丑午", "寅巳", "卯辰", "申亥", "酉戌")}
_TAM_HOP = {"申子辰": "Thủy", "亥卯未": "Mộc", "寅午戌": "Hỏa", "巳酉丑": "Kim"}
_HINH_GROUP = {"寅巳申": ("無恩之刑", "vô ân"), "丑戌未": ("恃勢之刑", "cậy thế")}
_TU_HINH = "辰午酉亥"


def _pair(a: tuple[str, str, str], b: tuple[str, str, str]) -> list[dict[str, Any]]:
    """Quan hệ giữa hai trụ a, b; mỗi trụ là (khóa, can, chi)."""
    (ka, sa, ba), (kb, sb, bb) = a, b
    out: list[dict[str, Any]] = []
    between = [ka, kb]

    def add(kind: str, han: str, vi: str, chars: str, text: str, **extra: Any) -> None:
        out.append({"type": kind, "han": han, "vi": vi, "between": between, "chars": chars, "text_vi": text, **extra})

    hop = _CAN_HOP.get(frozenset((sa, sb))) if sa != sb else None
    if hop:
        add("can_hop", "天干合", "Can hợp", sa + sb, f"{_s(sa)} hợp {_s(sb)}", transforms_to=hop[0], name_han=hop[1], name_vi=hop[2])
    pair = frozenset((ba, bb))
    if ba != bb:
        if pair in _LUC_HOP:
            add("luc_hop", "六合", "Lục hợp", ba + bb, f"{_b(ba)} hợp {_b(bb)}")
        if (BRANCHES.index(ba) - BRANCHES.index(bb)) % 12 == 6:
            add("luc_xung", "六沖", "Lục xung", ba + bb, f"{_b(ba)} xung {_b(bb)}")
        if pair in _LUC_HAI:
            add("luc_hai", "六害", "Lục hại", ba + bb, f"{_b(ba)} hại {_b(bb)}")
        if pair == frozenset("子卯"):
            add("tam_hinh", "無禮之刑", "Hình vô lễ", ba + bb, f"{_b(ba)} hình {_b(bb)}")
        for group, (han, vi) in _HINH_GROUP.items():
            if ba in group and bb in group:
                add("tam_hinh", han, f"Hình {vi}", ba + bb, f"{_b(ba)} hình {_b(bb)}")
    elif ba in _TU_HINH:
        add("tu_hinh", "自刑", "Tự hình", ba + bb, f"{_b(ba)} gặp {_b(bb)}")
    return out


def relations(pillars: dict[str, dict[str, str]]) -> list[dict[str, Any]]:
    """Hợp xung hình hại giữa bốn trụ. `adjacent` cho biết hai trụ có liền nhau không."""
    items = [(k, pillars[k]["stem"], pillars[k]["branch"]) for k in ORDER]
    out: list[dict[str, Any]] = []
    for (i, a), (j, b) in combinations(enumerate(items), 2):
        for r in _pair(a, b):
            r["adjacent"] = j - i == 1
            out.append(r)
    out.extend(_triples(items))
    return out


def _triples(items: list[tuple[str, str, str]]) -> list[dict[str, Any]]:
    out = []
    for trio in combinations(items, 3):
        chis = {t[2] for t in trio}
        if len(chis) < 3:
            continue
        keys = [t[0] for t in trio]
        for group, element in _TAM_HOP.items():
            if chis == set(group):
                out.append({"type": "tam_hop", "han": "三合", "vi": "Tam hợp", "between": keys, "chars": group,
                            "text_vi": " ".join(_b(c) for c in group) + f" hợp cục {element}", "transforms_to": element})
        for group, (han, vi) in _HINH_GROUP.items():
            if chis == set(group):
                out.append({"type": "tam_hinh_du", "han": han, "vi": f"Tam hình {vi} đủ ba chi", "between": keys, "chars": group,
                            "text_vi": " ".join(_b(c) for c in group) + " đủ bộ"})
    return out


def relations_with(key: str, ganzhi: str, pillars: dict[str, dict[str, str]]) -> list[dict[str, Any]]:
    """Quan hệ của một cặp can chi bên ngoài (đại vận, lưu niên) với bốn trụ gốc."""
    ext = (key, ganzhi[0], ganzhi[1])
    items = [(k, pillars[k]["stem"], pillars[k]["branch"]) for k in ORDER]
    out: list[dict[str, Any]] = []
    for it in items:
        out.extend(_pair(ext, it))
    for a, b in combinations(items, 2):
        out.extend(_triples([ext, a, b]))
    return out


# --------------------------------------------------------------------------- thần sát

_LOC = dict(zip(STEMS, "寅卯巳午巳午申酉亥子"))
_THIEN_AT = {"甲": "丑未", "戊": "丑未", "庚": "丑未", "乙": "子申", "己": "子申", "丙": "亥酉", "丁": "亥酉", "壬": "卯巳", "癸": "卯巳", "辛": "午寅"}
# Theo chi tháng. Chữ là can thì xét can bốn trụ, chữ là chi (bốn tháng giữa mùa: 坤 乾 艮 巽) thì xét chi bốn trụ.
_THIEN_DUC = {"寅": "丁", "卯": "申", "辰": "壬", "巳": "辛", "午": "亥", "未": "甲", "申": "癸", "酉": "寅", "戌": "丙", "亥": "乙", "子": "巳", "丑": "庚"}
_NGUYET_DUC = {"寅": "丙", "午": "丙", "戌": "丙", "申": "壬", "子": "壬", "辰": "壬", "亥": "甲", "卯": "甲", "未": "甲", "巳": "庚", "酉": "庚", "丑": "庚"}
# Nguyệt Đức Hợp (月德合): can ngũ hợp với Nguyệt Đức: 寅午戌 丙 hợp 辛; 申子辰 壬 hợp 丁; 亥卯未 甲 hợp 己; 巳酉丑 庚 hợp 乙.
_NGUYET_DUC_HOP = {"寅": "辛", "午": "辛", "戌": "辛", "申": "丁", "子": "丁", "辰": "丁", "亥": "己", "卯": "己", "未": "己", "巳": "乙", "酉": "乙", "丑": "乙"}
# Nhận của can âm (dị bản, chỉ tham khảo, KHÔNG tính điểm và không nằm trong `than_sat`; luận Bát Tự chỉ dùng Nhận can dương).
# (a) chi sau Lộc (禄前一位, `_next(Lộc, 1)`): 乙辰 丁未 己未 辛戌 癸丑; 9 sách (doi_chieu/duong_nhan.md, cách B).
# (b) chi trước Lộc: 乙寅 丁巳 辛申 癸亥 theo 滴天髓闡微 (doi_chieu/duong_nhan.md, cách D). Câu của sách không nói can Kỷ nên để trống, không suy ra 巳.
_AM_NHAN_TRUOC_LOC = {"乙": "寅", "丁": "巳", "辛": "申", "癸": "亥"}
_AM_NHAN_NOTE = "Dị bản, chỉ tham khảo: luận Bát Tự chỉ dùng Nhận của can dương; dòng này không tính điểm và không đưa vào lời giải."
_AM_NHAN_SOURCES = {
    "sau_loc": {"source_id": "yilin_buyi", "position_vi": "chi sau Lộc (禄前一位)",
                "books": "李虛中命書, 五行精紀, 張果星宗, 星學大成, 星命溯源, 易林補遺, 神峰通考 (羊刃歌), 紫微斗數全書, 欽定協紀辨方書",
                "section": "易林補遺 卷74 总论星煞值鬼诀之四 (một trong 9 sách)",
                "text": "羊刃煞起例：甲日在卯，乙日在辰，丙戊日在午，丁己日在未，庚日在酉，辛日在戌，壬日在子，癸日在丑"},
    "truoc_loc": {"source_id": "ditiansui_chanwei", "position_vi": "chi trước Lộc",
                  "books": "滴天髓闡微 (Nhậm Thiết Tiều)", "section": "滴天髓闡微 (任氏曰, câu 兵权獬豸弁冠客)",
                  "text": "如春之甲用卯刃，乙用寅刃；夏之丙用午刃丁用巳刃，秋之庚用酉刃，辛用申刃，冬之用子刃，癸用亥刃是也",
                  "note": "Chữ 「冬之用子刃」 sót chữ 壬. Sách không nói can Kỷ."},
}
_CUC = {c: g for g in _TAM_HOP for c in g}                      # chi -> bộ tam hợp chứa nó
_PHUONG = {c: g for g in ("亥子丑", "寅卯辰", "巳午未", "申酉戌") for c in g}  # chi -> phương


def _next(branch: str, n: int) -> str:
    return BRANCHES[(BRANCHES.index(branch) + n) % 12]


def _by_cuc(branch: str) -> dict[str, str]:
    """Các sao an theo bộ tam hợp của một chi (trường sinh, vượng, mộ của cục)."""
    sinh, vuong, mo = _CUC[branch]
    return {"tuong_tinh": vuong, "hoa_cai": mo, "dich_ma": _next(sinh, 6), "ham_tri": _next(sinh, 1),
            "kiep_sat": _next(mo, 1), "vong_than": _next(vuong, -1)}


_NAMES = {
    "thien_at": ("天乙貴人", "Thiên Ất Quý Nhân"), "loc": ("祿", "Lộc"), "duong_nhan": ("羊刃", "Dương Nhận"), "kim_du": ("金輿", "Kim Dư"),
    "dich_ma": ("驛馬", "Dịch Mã"), "tuong_tinh": ("將星", "Tướng Tinh"), "hoa_cai": ("華蓋", "Hoa Cái"), "ham_tri": ("咸池", "Hàm Trì (Đào Hoa)"),
    "kiep_sat": ("劫煞", "Kiếp Sát"), "vong_than": ("亡神", "Vong Thần"), "co_than": ("孤辰", "Cô Thần"), "qua_tu": ("寡宿", "Quả Tú"),
    "thien_duc": ("天德", "Thiên Đức"), "nguyet_duc": ("月德", "Nguyệt Đức"), "nguyet_duc_hop": ("月德合", "Nguyệt Đức Hợp"), "khong_vong": ("空亡", "Không Vong"), "triet_lo": ("截路空亡", "Triệt Lộ Không Vong"),
}
_BASIS_VI = {"day_stem": "theo can ngày", "year_stem": "theo can năm", "day_branch": "theo chi ngày", "year_branch": "theo chi năm",
             "month_branch": "theo chi tháng", "day_pillar": "theo tuần của trụ ngày", "year_pillar": "theo tuần của trụ năm"}
_SRC_KEY = {"khong_vong": "tuan_khong"}


def than_sat_targets(pillars: dict[str, dict[str, str]]) -> list[dict[str, Any]]:
    """Mỗi mục: sao, căn cứ (can/chi nào), vị trí an (`targets`). Chưa xét trụ nào trúng."""
    P = pillars
    rows: list[tuple[str, str, str, list[str]]] = []  # id, basis, on ("branch"/"stem"), targets
    for basis, pk in (("day_stem", "day"), ("year_stem", "year")):
        s = P[pk]["stem"]
        rows.append(("thien_at", basis, "branch", list(_THIEN_AT[s])))
        rows.append(("loc", basis, "branch", [_LOC[s]]))
        rows.append(("kim_du", basis, "branch", [_next(_LOC[s], 2)]))
        if STEMS.index(s) % 2 == 0:
            rows.append(("duong_nhan", basis, "branch", [_next(_LOC[s], 1)]))
    for basis, pk in (("year_branch", "year"), ("day_branch", "day")):
        for sid, target in _by_cuc(P[pk]["branch"]).items():
            rows.append((sid, basis, "branch", [target]))
    phuong = _PHUONG[P["year"]["branch"]]
    rows.append(("co_than", "year_branch", "branch", [_next(phuong[2], 1)]))
    rows.append(("qua_tu", "year_branch", "branch", [_next(phuong[0], -1)]))
    td = _THIEN_DUC[P["month"]["branch"]]
    rows.append(("thien_duc", "month_branch", "stem" if td in STEMS else "branch", [td]))
    rows.append(("nguyet_duc", "month_branch", "stem", [_NGUYET_DUC[P["month"]["branch"]]]))
    rows.append(("nguyet_duc_hop", "month_branch", "stem", [_NGUYET_DUC_HOP[P["month"]["branch"]]]))
    rows.append(("khong_vong", "day_pillar", "branch", tuan_khong(P["day"]["stem"] + P["day"]["branch"])["void"]))
    rows.append(("khong_vong", "year_pillar", "branch", tuan_khong(P["year"]["stem"] + P["year"]["branch"])["void"]))
    rows.append(("triet_lo", "day_stem", "hour_branch", list(_TRIET_LO[P["day"]["stem"]])))
    out = []
    for sid, basis, on, targets in rows:
        han, vi = _NAMES[sid]
        src = SOURCES[_SRC_KEY.get(sid, sid)]
        vis = [_s(t) if on == "stem" else _b(t) for t in targets]
        row = {"id": sid, "han": han, "vi": vi, "basis": basis, "basis_vi": _BASIS_VI[basis], "on": on,
               "targets": targets, "targets_vi": vis, "source": {"source_id": SOURCE_ID, **src}}
        if sid in DOI_CHIEU:
            row["doi_chieu"] = DOI_CHIEU[sid]
        out.append(row)
    return out


def than_sat_tham_khao(pillars: dict[str, dict[str, str]]) -> list[dict[str, Any]]:
    """Nhận của can âm (dị bản), chỉ để tham khảo: không tính điểm, không nằm trong `than_sat`, không đưa vào lời giải.
    Mỗi can âm (của can ngày và can năm) có hai dòng: chi sau Lộc (9 sách) và chi trước Lộc (滴天髓闡微).
    Can Kỷ không có vị trí trước Lộc vì sách không nói can Kỷ. Can dương không sinh dòng nào."""
    out = []
    for basis, pk in (("day_stem", "day"), ("year_stem", "year")):
        s = pillars[pk]["stem"]
        if STEMS.index(s) % 2 == 0:
            continue
        for pos, target in (("sau_loc", _next(_LOC[s], 1)), ("truoc_loc", _AM_NHAN_TRUOC_LOC.get(s))):
            src = _AM_NHAN_SOURCES[pos]
            row = {"id": "duong_nhan_am", "han": "羊刃 (can âm)", "vi": "Nhận can âm (dị bản, chỉ tham khảo)", "variant": True,
                   "scored": False, "basis": basis, "basis_vi": _BASIS_VI[basis], "on": "branch", "position": pos,
                   "position_vi": src["position_vi"], "targets": [target] if target else [], "targets_vi": [_b(target)] if target else [],
                   "note": _AM_NHAN_NOTE if target else f"Sách không nói can {_s(s)} ({s}) ở vị trí này, để trống. {_AM_NHAN_NOTE}",
                   "source": {k: v for k, v in src.items() if k != "position_vi"}}
            out.append(row)
    return out


def than_sat(pillars: dict[str, dict[str, str]]) -> list[dict[str, Any]]:
    """Thần sát kèm danh sách trụ trúng (`at`). Sao an theo chi của một trụ thì không tính chính trụ ấy."""
    base_pillar = {"day_branch": "day", "year_branch": "year", "day_pillar": "day", "year_pillar": "year"}
    out = []
    for row in than_sat_targets(pillars):
        if row["on"] == "stem":
            hits = [k for k in ORDER if pillars[k]["stem"] in row["targets"]]
        elif row["on"] == "hour_branch":
            hits = ["hour"] if pillars["hour"]["branch"] in row["targets"] else []
        else:
            skip = base_pillar.get(row["basis"])
            hits = [k for k in ORDER if k != skip and pillars[k]["branch"] in row["targets"]]
        out.append({**row, "at": hits, "at_vi": [f"trụ {PILLAR_VI[k]}" for k in hits]})
    return out


def than_sat_hits_for(ganzhi: str, pillars: dict[str, dict[str, str]]) -> list[dict[str, Any]]:
    """Một cặp can chi bên ngoài (đại vận, lưu niên) rơi vào vị trí thần sát nào của lá số gốc."""
    out = []
    for row in than_sat_targets(pillars):
        if row["on"] == "hour_branch":
            continue
        char = ganzhi[0] if row["on"] == "stem" else ganzhi[1]
        if char in row["targets"]:
            out.append({k: row[k] for k in ("id", "han", "vi", "basis", "basis_vi")})
    return out


# --------------------------------------------------------------------------- gộp

def enrich(pillars: dict[str, dict[str, str]]) -> dict[str, Any]:
    """Toàn bộ phần bổ sung cho bốn trụ. `pillars[k]` cần có `stem` và `branch`."""
    day_stem = pillars["day"]["stem"]
    day_void = tuan_khong(day_stem + pillars["day"]["branch"])
    year_void = tuan_khong(pillars["year"]["stem"] + pillars["year"]["branch"])
    per = {}
    for k in ORDER:
        s, b = pillars[k]["stem"], pillars[k]["branch"]
        per[k] = {"nap_am": nap_am(s + b), "truong_sinh": truong_sinh(day_stem, b), "tu_toa": truong_sinh(s, b),
                  "void_by_day": k != "day" and b in day_void["void"], "void_by_year": k != "year" and b in year_void["void"]}
    return {"profile": PROFILE_ID, "pillars": per,
            "tuan_khong": {"day": day_void, "year": year_void},
            "relations": relations(pillars), "than_sat": than_sat(pillars),
            "than_sat_tham_khao": than_sat_tham_khao(pillars),
            "not_placed": ["Văn Xương", "Học Đường", "Từ Quán", "Thái Cực", "Tam Kỳ", "Nguyên Thần", "Thiên La Địa Võng"],
            "variants": ["Trường sinh: Mậu theo Bính (sinh ở Dần), Kỷ theo Đinh (sinh ở Dậu), khớp với Lộc của Mậu ở Tỵ, Kỷ ở Ngọ mà mọi sách đều chép. "
                         "Câu 水土长生居申 (Thổ theo Thủy, sinh ở Thân) trong 神峰通考, 玉照定真經 nói về hành Thổ, không phải can Mậu Kỷ.",
                         "Can âm đi nghịch (阳生阴死) theo 三命通會, 淵海子平, 神峰通考. Lời chú 滴天髓 dặn 「若專執生死推斷，則誤矣」: "
                         "đừng lấy riêng chữ Tử, Tuyệt của can âm mà kết luận là yếu.",
                         "Dương Nhận: luận Bát Tự chỉ dùng năm can dương theo phép Tử Bình (淵海子平, 三命通會, 神峰通考). Nhận của can âm chỉ hiện "
                         "ở `than_sat_tham_khao`, gắn nhãn dị bản, không tính điểm, không đưa vào lời giải, theo hai vị trí: "
                         "(a) chi sau Lộc: Ất Thìn, Đinh Mùi, Kỷ Mùi, Tân Tuất, Quý Sửu (9 sách: 李虛中命書, 五行精紀, 張果星宗, 星學大成, "
                         "星命溯源, 易林補遺, 神峰通考 bài 羊刃歌, 紫微斗數全書, 協紀辨方書); (b) chi trước Lộc: Ất Dần, Đinh Tỵ, Tân Thân, "
                         "Quý Hợi (滴天髓闡微; sách không nói can Kỷ nên để trống).",
                         "Tam hợp chỉ tính khi đủ ba chi (若三字缺一则化不成局); không báo bán hợp.",
                         "Thiên Ất: Giáp Mậu Canh ở Sửu Mùi, Tân ở Dần Ngọ theo bốn sách (三命通會, 協紀辨方書, 張果星宗, 星學大成). "
                         "Bài vè trong 神峰通考 để Canh Tân ở Dần Ngọ.",
                         "Thiên Đức: tháng Tý ở Tỵ (巽) theo bốn sách; một chỗ trong 神峰通考 ghi Tý, ngờ chép nhầm."],
            "doi_chieu": "sources/doi_chieu.yaml",
            "source": {"source_id": SOURCE_ID, "edition": "zh.wikisource, chữ giản thể", "sections": SOURCES}}
