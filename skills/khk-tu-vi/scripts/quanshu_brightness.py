"""Độ sáng sao (廟旺) theo bảng trong Tử Vi Đẩu Số Toàn Thư, quyển 2 (bản chép Wikisource).

Profile: QUANSHU_WIKISOURCE_BRIGHTNESS_7LEVEL_V1 (scan_verified = False).

`data/quanshu_brightness_table.txt` là nguyên văn bảng 7 cột 「庙 旺 得地 利益 平和 不得地 落陷」
chép từ trang 紫微斗數全書/卷二 (chữ giản thể như bản chép). Module chỉ phân tích bảng đó,
không thêm hay sửa ô nào; checksum giữ bảng không bị đổi lặng lẽ.
"""
from __future__ import annotations

import hashlib
from functools import lru_cache
from pathlib import Path

PROFILE_ID = "QUANSHU_WIKISOURCE_BRIGHTNESS_7LEVEL_V1"
TABLE_FILE = Path(__file__).resolve().parents[1] / "data" / "quanshu_brightness_table.txt"
TABLE_SHA256 = "aec26a894adfc54b4b1243dadddd56de8b39b6f85b2b8ad00701be3cb16cf136"
SOURCE = {"source_id": "ziwei_quanshu", "locator": "紫微斗數全書/卷二, bảng 庙旺得地利益平和不得地落陷",
          "url": "https://zh.wikisource.org/wiki/紫微斗數全書/卷二", "scan_verified": False}

ABBR = {"紫": "紫微", "机": "天機", "日": "太陽", "武": "武曲", "同": "天同", "廉": "廉貞", "府": "天府",
        "月": "太陰", "贪": "貪狼", "巨": "巨門", "相": "天相", "梁": "天梁", "杀": "七殺", "破": "破軍",
        "昌": "文昌", "曲": "文曲", "禄": "祿存", "羊": "擎羊", "陀": "陀羅", "火": "火星", "铃": "鈴星"}
LEVELS = ("庙", "旺", "得地", "利益", "平和", "不得地", "落陷")
LEVEL_HAN = {"庙": "廟", "旺": "旺", "得地": "得地", "利益": "利益", "平和": "平和", "不得地": "不得地", "落陷": "落陷"}
LEVEL_VI = {"庙": "Miếu", "旺": "Vượng", "得地": "Đắc địa", "利益": "Lợi ích", "平和": "Bình hòa",
            "不得地": "Bất đắc địa", "落陷": "Hãm"}
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"


class BrightnessTableError(RuntimeError):
    pass


@lru_cache(maxsize=1)
def table() -> dict[str, dict[str, str]]:
    """branch -> {star_han: level (giản thể như bản chép)}."""
    raw = TABLE_FILE.read_bytes()
    if hashlib.sha256(raw).hexdigest() != TABLE_SHA256:
        raise BrightnessTableError("bảng độ sáng bị thay đổi (checksum không khớp)")
    rows: dict[str, dict[str, str]] = {}
    group: list[list[str]] = []
    for line in raw.decode("utf-8").splitlines() + [" ---"]:
        if line.startswith("|") and "庙       |旺" not in line:
            group.append([c.strip() for c in line.strip("|").split("|")])
            continue
        if group:
            branch = "".join(g[0] for g in group)
            cells = ["".join(g[i] for g in group) for i in range(1, 8)]
            stars: dict[str, str] = {}
            for level, txt in zip(LEVELS, cells):
                for ch in txt:
                    if ch not in ABBR or ABBR[ch] in stars:
                        raise BrightnessTableError(f"ô lạ hoặc trùng ở chi {branch}: {ch}")
                    stars[ABBR[ch]] = level
            rows[branch] = stars
            group = []
    if sorted(rows) != sorted(BRANCHES):
        raise BrightnessTableError("bảng không đủ 12 chi")
    return rows


def brightness(star_han: str, branch: str) -> dict | None:
    """Độ sáng của một sao tại một chi; None nếu bảng Toàn Thư không có sao đó."""
    level = table()[branch].get(star_han)
    if level is None:
        return None
    return {"han": LEVEL_HAN[level], "vi": LEVEL_VI[level], "rank": LEVELS.index(level) + 1, "profile": PROFILE_ID}
