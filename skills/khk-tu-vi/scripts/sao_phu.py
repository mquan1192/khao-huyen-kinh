"""Tạp diệu và các vòng sao của Tử Vi, an ngoài engine niêm phong (không sửa gì trong artifact/).

Mỗi sao mang nhãn lớp nguồn (`tier`), để người đọc biết sao nào có bài an trong cổ thư:

- TOAN_THU: có bài an trong Tử Vi Đẩu Số Toàn Thư, quyển 2 (bản chép Wikisource, chưa đối chiếu
  bản khắc: scan_verified = False). Nguyên văn từng bài chép trong `VERSES`.

Module chỉ làm phép đếm cung theo đúng câu chữ của bài an; chỗ nguyên văn không nói rõ thì để
ngỏ (ví dụ Thân chủ tuổi Tý, Ngọ) thay vì tự chọn. Các sao phụ thuộc tháng sinh không an khi sinh
tháng nhuận, theo đúng cách engine đang để ngỏ Tả Phù, Hữu Bật.
"""
from __future__ import annotations

from typing import Any

PROFILE_ID = "KHK_TUVI_SAO_PHU_V1"
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
STEMS = "甲乙丙丁戊己庚辛壬癸"

SOURCES = {
    "TOAN_THU": {
        "source_id": "ziwei_quanshu", "label_vi": "Toàn Thư",
        "locator": "紫微斗數全書/卷二, các bài 安…訣",
        "url": "https://zh.wikisource.org/wiki/紫微斗數全書/卷二", "scan_verified": False,
    },
}

# Nguyên văn (chữ giản thể như bản chép) của từng bài an được dùng.
VERSES = {
    "bac_si": "安十二宫太岁杀禄诀：博士力士青龙续，小耗将军及奏书，蜚廉喜神病符录，天耗伏兵至宫府。"
              "要知不论男女命寻禄存星起，阳男阴女顺推轮，阴男阳女逆流行。",
    "thuong_su": "安天伤天使诀：命前六位是天伤，命后六位天使当。天伤安在奴仆宫，天使安在疾厄宫。",
    "thai_toa": "安三台八座二星诀：三台寻左辅将初一日加在左辅宫，顺数至本生日安之。"
                "八座寻右弼将初一加右弼宫逆数至本生日安之是也。",
    "khoc_hu": "安天哭天虚星诀（论本生年支）：天哭天虚起午宫，午宫起子两分踪，哭逆巳兮虚顺未，数到生年便居中。",
    "giai_than": "安天德月德解神诀：解神从戌上起子，逆数至当生年太岁上是也。",
    "triet": "安截路空亡诀（论本生年）：甲己申酉宫，乙庚午未宫，丙辛辰巳宫，丁壬寅卯宫，戊癸子丑宫。",
    "tuan": "安旬中空亡诀（论本生年）：甲子旬中空戌亥，甲寅旬中空子丑，甲辰旬中空寅卯，"
            "甲午旬中空辰巳，甲申旬中空午未，甲戌旬中空申酉。",
    "menh_chu": "安命主：贪狼子宫，巨门丑亥宫，禄存寅戌宫，文曲卯酉宫，廉真申辰宫，武曲巳未宫，破军午宫。",
    "than_chu": "安身主：子午人火玲星，丑未人天相星，寅申人天梁星，卯酉人天同星，辰戌人文昌星，巳亥人天机星。",
    "luu_tang_ho": "安丧门白虎吊客官府四飞星诀：流年太岁前二位是丧门，后二位是吊客，丧门对照安白虎，吊客对照安官府。",
    "luu_duc": "安天德月德解神诀：天德星从酉上起子，顺数至流年太岁上是也。月德星从子上起子，顺数至流年太岁上是也。",
}

BAC_SI_RING = (
    ("bac_si", "博士", "Bác Sĩ"), ("luc_si", "力士", "Lực Sĩ"), ("thanh_long", "青龍", "Thanh Long"),
    ("tieu_hao", "小耗", "Tiểu Hao"), ("tuong_quan", "將軍", "Tướng Quân"), ("tau_thu", "奏書", "Tấu Thư"),
    ("phi_liem", "蜚廉", "Phi Liêm"), ("hy_than", "喜神", "Hỷ Thần"), ("benh_phu", "病符", "Bệnh Phù"),
    ("dai_hao", "大耗", "Đại Hao"), ("phuc_binh", "伏兵", "Phục Binh"), ("quan_phu_bs", "官府", "Quan Phủ"),
)
TRIET_BY_STEM = ((8, 9), (6, 7), (4, 5), (2, 3), (0, 1))
MENH_CHU = {"子": "貪狼", "丑": "巨門", "亥": "巨門", "寅": "祿存", "戌": "祿存", "卯": "文曲", "酉": "文曲",
            "辰": "廉貞", "申": "廉貞", "巳": "武曲", "未": "武曲", "午": "破軍"}
THAN_CHU = {"丑": "天相", "未": "天相", "寅": "天梁", "申": "天梁", "卯": "天同", "酉": "天同",
            "辰": "文昌", "戌": "文昌", "巳": "天機", "亥": "天機"}
CHU_VI = {"貪狼": "Tham Lang", "巨門": "Cự Môn", "祿存": "Lộc Tồn", "文曲": "Văn Khúc", "廉貞": "Liêm Trinh",
          "武曲": "Vũ Khúc", "破軍": "Phá Quân", "天相": "Thiên Tướng", "天梁": "Thiên Lương", "天同": "Thiên Đồng",
          "文昌": "Văn Xương", "天機": "Thiên Cơ"}


def _b(i: int) -> str:
    return BRANCHES[i % 12]


def _star(sid: str, han: str, vi: str, branch: str, group: str, tier: str, verse: str) -> dict[str, Any]:
    return {"id": sid, "han": han, "vi": vi, "branch": branch, "group": group, "tier": tier, "verse": verse}


def tuan_triet(year_stem: str, year_branch: str) -> dict[str, list[str]]:
    """Hai cung Tuần (旬中空亡) theo can chi năm sinh và hai cung Triệt (截路空亡) theo can năm sinh."""
    s, b = STEMS.index(year_stem), BRANCHES.index(year_branch)
    if (s - b) % 2:
        raise ValueError("can chi năm không hợp lệ (can dương đi với chi dương, can âm với chi âm)")
    head = (b - s) % 12  # chi của can Giáp đầu tuần
    t1, t2 = TRIET_BY_STEM[s % 5]
    return {"tuan": [_b(head + 10), _b(head + 11)], "triet": [_b(t1), _b(t2)]}


def menh_chu(ming_branch: str) -> dict[str, Any]:
    han = MENH_CHU[ming_branch]
    return {"han": han, "vi": CHU_VI[han], "tier": "TOAN_THU", "verse": "menh_chu"}


def than_chu(year_branch: str) -> dict[str, Any]:
    if year_branch in "子午":
        return {"han": "火星 / 鈴星", "vi": "Hỏa Tinh hoặc Linh Tinh", "tier": "TOAN_THU", "verse": "than_chu",
                "resolved": False,
                "note": "nguyên văn gộp 「子午人火玲星」, không tách sao nào cho tuổi Tý, sao nào cho tuổi Ngọ; "
                        "sách và phần mềm chia khác nhau, KHK để ngỏ"}
    han = THAN_CHU[year_branch]
    return {"han": han, "vi": CHU_VI[han], "tier": "TOAN_THU", "verse": "than_chu", "resolved": True}


def place(*, year_stem: str, year_branch: str, lunar_day: int, is_leap: bool, sex: str, ming: str,
          palace_branch: dict[str, str], aux: dict[str, Any]) -> dict[str, Any]:
    """An các sao lớp TOAN_THU cho lá số gốc.

    `palace_branch`: tên cung chữ Hán -> chi (từ engine). `aux`: sao phụ engine đã an (chữ Hán -> chi);
    sao nào engine chưa an (tháng nhuận) thì các sao tính từ nó cũng để ngỏ. `sex`: "M" hoặc "F".
    """
    if sex not in {"M", "F"}:
        raise ValueError("sex phải là M hoặc F")
    if not 1 <= int(lunar_day) <= 30:
        raise ValueError("ngày âm lịch phải từ 1 đến 30")
    y = BRANCHES.index(year_branch)
    stars: list[dict[str, Any]] = []
    unresolved: list[dict[str, str]] = []

    # Vòng Bác Sĩ: khởi từ Lộc Tồn; dương nam, âm nữ đi thuận, âm nam, dương nữ đi nghịch.
    loc_ton = aux.get("祿存")
    if isinstance(loc_ton, str) and loc_ton in BRANCHES:
        yang = STEMS.index(year_stem) % 2 == 0
        step = 1 if yang == (sex == "M") else -1
        start = BRANCHES.index(loc_ton)
        for i, (sid, han, vi) in enumerate(BAC_SI_RING):
            stars.append(_star(sid, han, vi, _b(start + step * i), "bac_si", "TOAN_THU", "bac_si"))
    else:
        unresolved.append({"id": "bac_si", "vi": "Vòng Bác Sĩ", "reason": "engine chưa an Lộc Tồn"})

    stars.append(_star("thien_thuong", "天傷", "Thiên Thương", palace_branch["奴僕"], "tap_dieu", "TOAN_THU", "thuong_su"))
    stars.append(_star("thien_su", "天使", "Thiên Sứ", palace_branch["疾厄"], "tap_dieu", "TOAN_THU", "thuong_su"))

    # Tam Thai, Bát Tọa: theo ngày sinh, khởi từ Tả Phù và Hữu Bật (hai sao này theo tháng sinh).
    for sid, han, vi, base, step in (("tam_thai", "三台", "Tam Thai", "左輔", 1), ("bat_toa", "八座", "Bát Tọa", "右弼", -1)):
        b = aux.get(base)
        if isinstance(b, str) and b in BRANCHES and not is_leap:
            stars.append(_star(sid, han, vi, _b(BRANCHES.index(b) + step * (int(lunar_day) - 1)), "tap_dieu", "TOAN_THU", "thai_toa"))
        else:
            unresolved.append({"id": sid, "vi": vi, "reason": "sinh tháng nhuận: Tả Phù, Hữu Bật chưa an nên chưa an sao này"})

    stars.append(_star("thien_khoc", "天哭", "Thiên Khốc", _b(6 - y), "tap_dieu", "TOAN_THU", "khoc_hu"))
    stars.append(_star("thien_hu", "天虛", "Thiên Hư", _b(6 + y), "tap_dieu", "TOAN_THU", "khoc_hu"))
    stars.append(_star("giai_than", "解神", "Giải Thần", _b(10 - y), "tap_dieu", "TOAN_THU", "giai_than"))

    return {
        "profile": PROFILE_ID, "stars": stars, **tuan_triet(year_stem, year_branch),
        "menh_chu": menh_chu(ming), "than_chu": than_chu(year_branch), "unresolved": unresolved,
    }


def luu_nien(query_branch: str) -> dict[str, Any]:
    """Sao lưu niên Toàn Thư an theo Thái Tuế của năm xem."""
    q = BRANCHES.index(query_branch)
    return {
        "tang_mon": _b(q + 2), "dieu_khach": _b(q - 2), "bach_ho": _b(q + 8), "quan_phu": _b(q + 4),
        "thien_duc": _b(9 + q), "nguyet_duc": _b(5 + q),
        "tier": "TOAN_THU", "verses": ["luu_tang_ho", "luu_duc"],
        "nguyet_duc_note": "bản chép ghi 「月德星从子上起子」 (trùng với chính Thái Tuế, ngờ là chép sai); "
                           "KHK dùng lối thông dụng khởi Tý tại Tỵ",
    }
