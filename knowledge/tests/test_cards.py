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
    for c in C.load()["cards"]:
        terms = tuvi_terms if c["mon"] == "tu_vi" else bazi_terms
        assert set(c["keys"]) <= terms, c["id"]


def test_coverage_main_stars_and_ten_gods():
    doc = C.load()
    for s in MAIN_14:
        assert C.lookup(doc, [s]), s
    for g in bat_tu_cli.TEN_GOD_VI:
        assert C.lookup(doc, [g]), g
