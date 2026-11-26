"""PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider knowledge"""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "knowledge" / "tools"))
sys.path.insert(0, str(ROOT / "skills" / "khk-tu-vi" / "scripts"))
sys.path.insert(0, str(ROOT / "skills" / "khk-bat-tu" / "scripts"))
import cards as C  # noqa: E402
import tuvi_cli  # noqa: E402
import bat_tu_cli  # noqa: E402

MAIN_14 = ["紫微", "天機", "太陽", "武曲", "天同", "廉貞", "天府", "太陰", "貪狼", "巨門", "天相", "天梁", "七殺", "破軍"]


def test_cards_valid():
    assert C.validate(C.load()) == []


def test_keys_are_terms_the_clis_emit():
    tuvi_terms = set(tuvi_cli.STAR_VI) | {"化祿", "化權", "化科", "化忌"}
    bazi_terms = set(bat_tu_cli.TEN_GOD_VI) | {"陽刃", "月令", "大運"} | set("甲乙丙丁戊己庚辛壬癸")
    bazi_terms |= {f"{s}日{b}月" for s in "甲乙丙丁戊己庚辛壬癸" for b in "子丑寅卯辰巳午未申酉戌亥"}  # 窮通寶鑑: can ngày theo tháng sinh
    for c in C.load()["cards"]:
        terms = tuvi_terms if c["mon"] == "tu_vi" else bazi_terms
        assert set(c["keys"]) <= terms, c["id"]


def test_coverage_main_stars_and_ten_gods():
    doc = C.load()
    for s in MAIN_14:
        assert C.lookup(doc, [s]), s
    for g in bat_tu_cli.TEN_GOD_VI:
        assert C.lookup(doc, [g]), g


def test_qiongtong_cards_cover_stem_by_month():
    """窮通寶鑑: mỗi can ngày, mỗi tháng sinh có đúng một thẻ; riêng Ất tháng Sửu bản chép không có câu mở."""
    doc = C.load()
    for s in "甲乙丙丁戊己庚辛壬癸":
        for b in "子丑寅卯辰巳午未申酉戌亥":
            got = [c for c in C.lookup(doc, [f"{s}日{b}月"]) if c["kind"] == "dieu_hau"]
            assert len(got) == (0 if (s, b) == ("乙", "丑") else 1), (s, b)
            assert all(c["source_id"] == "qiongtong_baojian" for c in got)
