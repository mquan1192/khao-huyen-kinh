"""Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa (KHK).

- 8 quái, 64 quẻ theo 京房八宮: dựng bằng quy tắc 「安世應要領」 của 增刪卜易 (Wikisource):
  八純卦自初爻續變至五爻、返變四爻成遊魂卦、內卦再變八純成歸魂卦.
- Tên quẻ lấy từ bản chép 增刪卜易/3/八卦各宮全圖 (data/, khóa sha256), không gõ tay.
- Nạp giáp, lục thần, thế ứng, lục thân: gọi operator engine KHK (kiểm sha256 theo CHECKSUMS_FULL_RUN42854).
Vạch quẻ luôn theo thứ tự từ dưới lên (hào 1 = hào sơ). 1 = dương, 0 = âm.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import hashlib
import importlib.util
import os
import re
from functools import lru_cache
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
DEFAULT_ENGINE = REPO / "artifact" / "ENGINE"
ENGINE_RUN = 42854
BAGONG_FILE = HERE.parent / "data" / "zengshan_bagong_quantu.wikisource.txt"
BAGONG_SHA256 = "f1ce58428852263cd73c063834e2a73385f1617b0d4728f6c5e3c06cc42bc11e"

ENGINE_MODULES = {
    "najia": "CURRENT_RUN28254/LIUYAO/najia_six_spirits_k3.py",
    "shi_ying": "CURRENT_RUN28304/LIUYAO/shi_ying_dynamic_k3.py",
    "kin": "CURRENT_RUN22854/LIUYAO/six_kin_e3.py",
    "fushen": "CURRENT_RUN28354/LIUYAO/fushen_k3.py",
    "useful_god": "CURRENT_RUN22904/LIUYAO/useful_god_e3.py",
    "temporal": "CURRENT_RUN22954/LIUYAO/temporal_strength_e3.py",
    "meihua_number": "CURRENT_RUN7554/ADAPTERS/meihua_profiles_v2.py",
    "meihua_body_use": "CURRENT_RUN22804/ADAPTERS/meihua_body_use_e3.py",
}

# Bát quái: vạch dưới→trên, số Tiên Thiên (乾一兌二離三震四巽五坎六艮七坤八), hành, tượng.
TRIGRAMS = {
    "乾": {"bits": (1, 1, 1), "xiantian": 1, "element": "METAL", "vi": "Càn", "image": "天", "image_vi": "Thiên"},
    "兌": {"bits": (1, 1, 0), "xiantian": 2, "element": "METAL", "vi": "Đoài", "image": "澤", "image_vi": "Trạch"},
    "離": {"bits": (1, 0, 1), "xiantian": 3, "element": "FIRE", "vi": "Ly", "image": "火", "image_vi": "Hỏa"},
    "震": {"bits": (1, 0, 0), "xiantian": 4, "element": "WOOD", "vi": "Chấn", "image": "雷", "image_vi": "Lôi"},
    "巽": {"bits": (0, 1, 1), "xiantian": 5, "element": "WOOD", "vi": "Tốn", "image": "風", "image_vi": "Phong"},
    "坎": {"bits": (0, 1, 0), "xiantian": 6, "element": "WATER", "vi": "Khảm", "image": "水", "image_vi": "Thủy"},
    "艮": {"bits": (0, 0, 1), "xiantian": 7, "element": "EARTH", "vi": "Cấn", "image": "山", "image_vi": "Sơn"},
    "坤": {"bits": (0, 0, 0), "xiantian": 8, "element": "EARTH", "vi": "Khôn", "image": "地", "image_vi": "Địa"},
}
TRIGRAM_BY_BITS = {v["bits"]: k for k, v in TRIGRAMS.items()}
TRIGRAM_BY_NUMBER = {v["xiantian"]: k for k, v in TRIGRAMS.items()}
PALACE_ORDER = ("乾", "兌", "離", "震", "巽", "坎", "艮", "坤")  # thứ tự trong 八卦各宮全圖
STAGE_VI = ("Bát thuần", "Nhất thế", "Nhị thế", "Tam thế", "Tứ thế", "Ngũ thế", "Du hồn", "Quy hồn")
STAGE_HAN = ("八純", "一世", "二世", "三世", "四世", "五世", "遊魂", "歸魂")

ELEMENT_VI = {"WOOD": "Mộc", "FIRE": "Hỏa", "EARTH": "Thổ", "METAL": "Kim", "WATER": "Thủy"}
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
STEMS = "甲乙丙丁戊己庚辛壬癸"
BRANCH_ELEMENT = dict(zip(BRANCHES, ("WATER", "EARTH", "WOOD", "WOOD", "EARTH", "FIRE",
                                      "FIRE", "EARTH", "METAL", "METAL", "EARTH", "WATER")))
BRANCH_VI = dict(zip(BRANCHES, ("Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi")))
STEM_VI = dict(zip(STEMS, ("Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý")))
KIN_VI = {"父母": "Phụ Mẫu", "兄弟": "Huynh Đệ", "官鬼": "Quan Quỷ", "妻財": "Thê Tài", "子孫": "Tử Tôn"}
SPIRIT_VI = {"青龍": "Thanh Long", "朱雀": "Chu Tước", "勾陳": "Câu Trần", "螣蛇": "Đằng Xà",
             "白虎": "Bạch Hổ", "玄武": "Huyền Vũ"}
GEN = {"WOOD": "FIRE", "FIRE": "EARTH", "EARTH": "METAL", "METAL": "WATER", "WATER": "WOOD"}
CTRL = {"WOOD": "EARTH", "EARTH": "WATER", "WATER": "FIRE", "FIRE": "METAL", "METAL": "WOOD"}
# 增刪卜易 六沖章第二十 / 六合章第十九 (nguyên văn): 子午相沖… ; 子與丑合、寅與亥合、卯與戌合、辰與酉合、巳與申合，午與未合
CLASH = {a: b for a, b in ("子午", "午子", "丑未", "未丑", "寅申", "申寅", "卯酉", "酉卯", "辰戌", "戌辰", "巳亥", "亥巳")}
COMBINE = {a: b for a, b in ("子丑", "丑子", "寅亥", "亥寅", "卯戌", "戌卯", "辰酉", "酉辰", "巳申", "申巳", "午未", "未午")}

# Lỗi chép đã biết trong bản Wikisource (đối chiếu bằng quy tắc 安世應要領 + nạp giáp, xem tests).
NAME_FIXES = {"山雷顧": "山雷頤"}
NAME_VI = {
    "姤": "Cấu", "遁": "Độn", "否": "Bĩ", "觀": "Quan", "剝": "Bác", "晉": "Tấn", "大有": "Đại Hữu",
    "困": "Khốn", "萃": "Tụy", "咸": "Hàm", "蹇": "Kiển", "謙": "Khiêm", "小過": "Tiểu Quá", "歸妹": "Quy Muội",
    "旅": "Lữ", "鼎": "Đỉnh", "未濟": "Vị Tế", "蒙": "Mông", "渙": "Hoán", "訟": "Tụng", "同人": "Đồng Nhân",
    "豫": "Dự", "解": "Giải", "恆": "Hằng", "升": "Thăng", "井": "Tỉnh", "大過": "Đại Quá", "隨": "Tùy",
    "小畜": "Tiểu Súc", "家人": "Gia Nhân", "益": "Ích", "無妄": "Vô Vọng", "噬嗑": "Phệ Hạp", "頤": "Di", "蠱": "Cổ",
    "節": "Tiết", "屯": "Truân", "旣濟": "Ký Tế", "革": "Cách", "豐": "Phong", "明夷": "Minh Di", "師": "Sư",
    "賁": "Bí", "大畜": "Đại Súc", "損": "Tổn", "睽": "Khuê", "履": "Lý", "中孚": "Trung Phu", "漸": "Tiệm",
    "復": "Phục", "臨": "Lâm", "泰": "Thái", "大壯": "Đại Tráng", "夬": "Quải", "需": "Nhu", "比": "Tỷ",
}


class DichError(Exception):
    def __init__(self, code: str, message: str, ask_user: list[str] | None = None):
        super().__init__(message)
        self.code, self.message, self.ask_user = code, message, ask_user or []


# --------------------------------------------------------------------------- engine

@lru_cache(maxsize=4)
def load_engine(engine_dir: str | None = None) -> dict[str, Any]:
    ed = Path(engine_dir or os.environ.get("KHK_ENGINE_DIR") or DEFAULT_ENGINE)
    sums = ed / "META" / f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"
    if not sums.is_file():
        raise DichError("ENGINE_NOT_FOUND", f"thiếu {sums}; đặt KHK_ENGINE_DIR trỏ tới artifact/ENGINE")
    expected = {}
    for line in sums.read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?\./(.+)$", line.strip())
        if m:
            expected[m.group(2)] = m.group(1).lower()
    mods: dict[str, Any] = {}
    for key, rel in ENGINE_MODULES.items():
        p = ed / rel
        if rel not in expected or not p.is_file() or hashlib.sha256(p.read_bytes()).hexdigest() != expected[rel]:
            raise DichError("BOOT_INTEGRITY_FAIL_ENGINE", f"checksum operator engine không khớp: {rel}")
        spec = importlib.util.spec_from_file_location(f"khk_dich_{key}", p)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)  # type: ignore[union-attr]
        mods[key] = mod
    return mods


# --------------------------------------------------------------------------- bát cung

_NOTE_CODE = re.compile(r"^[A-Z][A-Z0-9_]{2,}: ")


def note_text(w: str) -> str:
    """Bỏ mã ở đầu một ghi chú ('MA_GHI_CHU: lời' thành 'lời') cho bản chữ; mã vẫn còn trong JSON."""
    return _NOTE_CODE.sub("", str(w))


def palace_sequence(palace: str) -> list[tuple[int, ...]]:
    """安世應要領: 八純 → biến hào 1..5 → 返變四爻 (遊魂) → 內卦再變八純 (歸魂)."""
    pure = list(TRIGRAMS[palace]["bits"] * 2)
    seq, cur = [tuple(pure)], list(pure)
    for i in range(5):
        cur[i] = 1 - cur[i]
        seq.append(tuple(cur))
    cur[3] = 1 - cur[3]
    seq.append(tuple(cur))
    cur[0:3] = pure[0:3]
    seq.append(tuple(cur))
    return seq


@lru_cache(maxsize=1)
def transcription() -> list[dict[str, Any]]:
    """Đọc bảng 八卦各宮全圖: [{palace, stage, name, lines(dưới→trên): (kin, branch, element, mark, tag)}]."""
    raw = BAGONG_FILE.read_bytes()
    if hashlib.sha256(raw).hexdigest() != BAGONG_SHA256:
        raise DichError("SOURCE_TABLE_CHECKSUM", f"{BAGONG_FILE.name} đã bị sửa; sha256 không khớp")
    text = raw.decode("utf-8")
    cell = re.compile(r"(父母|兄弟|官鬼|妻財|子孫|妻則)(\S)(\S)(⚊|⚋)(世|應)?")
    parts = re.split(r"(\S)宮八卦屬\S", text)
    out = []
    for i in range(1, len(parts), 2):
        palace, lines = parts[i], parts[i + 1].split("\n")
        stage, j = 0, 0
        while j < len(lines):
            l = lines[j].strip()
            if l and not cell.search(l) and l[0] not in "<{":
                names = [x for x in re.split(r"　+", l) if x]
                rows = [cell.findall(r) for r in lines[j + 1:j + 9] if cell.search(r)][:6]
                for k, n in enumerate(names):
                    l6 = [r[k] if k < len(r) else None for r in rows][::-1]
                    out.append({"palace": palace, "stage": stage, "name": n, "lines": l6})
                    stage += 1
                j += 8
            else:
                j += 1
    if len(out) != 64:
        raise DichError("SOURCE_TABLE_PARSE", f"đọc được {len(out)}/64 quẻ từ bảng 八宮")
    return out


@lru_cache(maxsize=1)
def hexagram_index() -> dict[tuple[int, ...], dict[str, Any]]:
    names = {(r["palace"], r["stage"]): NAME_FIXES.get(r["name"], r["name"]) for r in transcription()}
    idx = {}
    for p in PALACE_ORDER:
        for st, bits in enumerate(palace_sequence(p)):
            idx[bits] = {"palace": p, "stage": st, "name": names[(p, st)]}
    if len(idx) != 64:
        raise DichError("PALACE_CONSTRUCTION", "dựng bát cung không ra đủ 64 quẻ")
    return idx


def name_vi(name: str) -> str:
    if len(name) == 3 and name[1] == "爲":
        return "Thuần " + TRIGRAMS[name[0]]["vi"]
    img = {v["image"]: v["image_vi"] for v in TRIGRAMS.values()}
    return f"{img[name[0]]} {img[name[1]]} {NAME_VI[name[2:]]}"


def hexagram(bits: list[int] | tuple[int, ...], engine: dict[str, Any] | None = None) -> dict[str, Any]:
    """Quẻ đầy đủ: tên, cung, thế ứng, nạp giáp, lục thân theo hành của chính cung quẻ."""
    bits = tuple(int(b) for b in bits)
    if len(bits) != 6 or any(b not in (0, 1) for b in bits):
        raise DichError("INVALID_HEXAGRAM", "quẻ cần 6 vạch 0/1 từ dưới lên")
    eng = engine or load_engine()
    info = hexagram_index()[bits]
    lower, upper = TRIGRAM_BY_BITS[bits[:3]], TRIGRAM_BY_BITS[bits[3:]]
    nj = eng["najia"].construct(lower, upper)
    sy = eng["shi_ying"].shi_ying(info["stage"])
    pal_el = TRIGRAMS[info["palace"]]["element"]
    lines = []
    for l, b in zip(nj["lines"], bits):
        el = BRANCH_ELEMENT[l["branch"]]
        kin = eng["kin"].kin(pal_el, el)
        lines.append({"line": l["line"], "yang": bool(b), "stem": l["stem"], "branch": l["branch"],
                      "element": el, "kin": kin, "kin_vi": KIN_VI[kin],
                      "label_vi": f"{KIN_VI[kin]} {BRANCH_VI[l['branch']]} {ELEMENT_VI[el]}",
                      "shi": l["line"] == sy["world_line"], "ying": l["line"] == sy["responding_line"]})
    br = [l["branch"] for l in lines]
    return {
        "bits": list(bits), "name": info["name"], "name_vi": name_vi(info["name"]),
        "lower": lower, "upper": upper, "palace": info["palace"], "palace_vi": TRIGRAMS[info["palace"]]["vi"],
        "palace_element": pal_el, "stage": info["stage"], "stage_han": STAGE_HAN[info["stage"]],
        "stage_vi": STAGE_VI[info["stage"]], "world_line": sy["world_line"], "responding_line": sy["responding_line"],
        "liu_chong": all(CLASH[br[i]] == br[i + 3] for i in range(3)),
        "liu_he": all(COMBINE[br[i]] == br[i + 3] for i in range(3)),
        "lines": lines,
        "profiles": {"najia": nj["profile"], "najia_witness": nj["witness_layer"], "shi_ying": sy["profile"]},
    }


def mutual(bits: list[int] | tuple[int, ...]) -> tuple[int, ...]:
    """Hỗ quái: hào 2-3-4 làm quẻ dưới, 3-4-5 làm quẻ trên."""
    b = tuple(bits)
    return b[1:4] + b[2:5]


def element_relation(a: str, b: str) -> str:
    """Quan hệ của b đối với a: SAME, B_GENERATES_A, A_GENERATES_B, B_CONTROLS_A, A_CONTROLS_B."""
    if a == b:
        return "SAME"
    if GEN[b] == a:
        return "B_GENERATES_A"
    if GEN[a] == b:
        return "A_GENERATES_B"
    if CTRL[b] == a:
        return "B_CONTROLS_A"
    return "A_CONTROLS_B"
