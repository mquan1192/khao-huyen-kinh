"""Kỳ Môn 轉盤: tái tạo các ví dụ 假如… trong 遁甲演義 (程道生, 四庫) và quy tắc 煙波釣叟歌."""
from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import khk_qimen as Q  # noqa: E402
import tam_thuc_cli as C  # noqa: E402


@pytest.fixture(scope="module")
def core():
    return C.load_engine()["qimen_core"]


def gz60(s: str) -> int:
    return next(i for i in range(60) if Q.STEMS[i % 10] + Q.BRANCHES[i % 12] == s)


def plates(core, dun, ju, hour):
    return Q.plates(dun, ju, gz60(hour), core.earth_plate(dun, ju), core.STARS, core.DOORS)


# (dun, cục, giờ, trực phù tinh, trực phù tới cung, can thiên bàn, ở cung, can địa bàn ở cung đó) — 遁甲演義 卷二
STEM_EXAMPLES = [
    ("YANG", 9, "辛未", "天英", 3, "丙", 9, "戊"),   # 飛鳥跌穴
    ("YANG", 3, "丁卯", "天沖", 9, "丙", 3, "戊"),   # 飛鳥跌穴
    ("YANG", 1, "丙寅", "天蓬", 8, "戊", 8, "丙"),   # 青龍返首
    ("YIN", 2, "己亥", "天任", 1, "乙", 8, "辛"),    # 青龍逃走
    ("YIN", 2, "壬申", "天芮", None, "辛", 3, "乙"),  # 白虎猖狂
    ("YIN", 3, "壬申", "天沖", 8, "丁", 7, "癸"),    # 朱雀投江
    ("YANG", 4, "戊子", "天心", 4, "癸", 1, "丁"),   # 螣蛇夭矯
    ("YIN", 4, "丙寅", "天輔", 6, "庚", 8, "癸"),    # 大格
    ("YANG", 8, "丁卯", "天任", 2, "庚", 9, "己"),   # 月朔格 (時干 ở 5 gửi 2)
    ("YIN", 5, "丙寅", "天禽", 7, "庚", 4, "己"),    # 日干格
    ("YANG", 2, "己丑", "天輔", 3, None, None, None),  # 時格
    ("YANG", 3, "丙寅", "天沖", 1, "庚", 4, "己"),   # 刑格 (庚 ở 5 gửi 2, đi cùng 天禽)
    ("YANG", 5, "戊戌", "天任", 2, "丙", 7, "庚"),   # 熒入白
    ("YIN", 6, "丙寅", "天心", None, "丙", 4, "庚"),  # 熒入白
    ("YANG", 4, "壬申", "天輔", 8, "庚", 2, "丙"),   # 白入熒
    ("YIN", 3, "戊寅", "天芮", 3, "庚", 2, "丙"),    # 白入熒 (địa 丙 ở 5 gửi 2)
    ("YANG", 5, "庚午", "天禽", 7, "戊", 7, "庚"),   # 飛干格
    ("YANG", 2, "壬申", "天芮", 6, "庚", 2, None),   # 天乙伏宮格
    ("YANG", 9, "庚午", "天英", 2, None, None, None),  # 天乙飛宮格
    ("YIN", 4, "庚寅", None, None, "丙", 6, None),   # 月奇入墓
]


@pytest.mark.parametrize("dun,ju,hour,star,to,stem,palace,earth", STEM_EXAMPLES)
def test_book_stem_examples(core, dun, ju, hour, star, to, stem, palace, earth):
    r = plates(core, dun, ju, hour)
    if star:
        assert r["zhifu"]["star"] == star
    if to:
        assert r["zhifu"]["to_palace"] == to
    if stem:
        assert stem in r["by_palace"][palace]["heaven_stems"]
    if earth:
        assert earth in r["by_palace"][palace]["earth_stems"]


def test_book_door_and_three_dun_examples(core):
    r = plates(core, "YANG", 4, "乙酉")  # 天遁: 生門 + 丙 + 丁 ở cung 1
    assert (r["zhifu"]["star"], r["zhifu"]["to_palace"], r["zhishi"]["door"], r["zhishi"]["to_palace"]) == ("天心", 3, "開門", 7)
    assert {"palace": 1, "key": "天遁"}.items() <= next(d for d in r["three_dun"] if d["key"] == "天遁").items()
    r = plates(core, "YIN", 6, "庚申")
    assert r["zhifu"]["star"] == "天蓬" and r["zhishi"]["to_palace"] == 4 and r["by_palace"][9]["door"] == "生"
    r = plates(core, "YANG", 1, "辛卯")  # 地遁 ở cung 2
    assert r["zhishi"]["door"] == "傷門" and r["zhishi"]["to_palace"] == 1 and "乙" in r["by_palace"][2]["heaven_stems"]
    r = plates(core, "YIN", 9, "丙寅")  # 以甲子天英為直符加坤丙以景加七 … 開門合六己下臨八宮
    assert r["zhifu"]["to_palace"] == 2 and r["zhishi"]["to_palace"] == 7 and r["by_palace"][8]["door"] == "開"
    r = plates(core, "YANG", 7, "丙子")  # 人遁: 休門 + 丁 ở 6, 直符前二 太陰
    assert r["zhishi"]["to_palace"] == 1 and r["by_palace"][6]["door"] == "休" and r["by_palace"][6]["spirit"] == "太陰"
    assert any(d["key"] == "人遁" and d["palace"] == 6 for d in r["three_dun"])


def test_book_spirit_examples(core):
    bp = plates(core, "YANG", 1, "丙寅")["by_palace"]  # 直符臨八 後一九天臨一 後二九地臨六 前二太陰臨四 前三六合臨九
    assert [bp[p]["spirit"] for p in (8, 1, 6, 4, 9)] == ["直符", "九天", "九地", "太陰", "六合"]
    bp = plates(core, "YIN", 9, "丙寅")["by_palace"]  # 直符臨二 前一九天臨七 前二九地臨六 後二太陰臨四 後三六合臨三
    assert [bp[p]["spirit"] for p in (2, 7, 6, 4, 3)] == ["直符", "九天", "九地", "太陰", "六合"]


def test_juan1_hour_walk_yang1(core):
    # 卷一: 陽遁一局 甲子時 蓬休 ở 1; 乙丑時 蓬 ở 9 休 ở 2; 丙寅時 蓬 ở 8 休 ở 3; 甲辰旬 天禽 直符 死門 直使
    for hour, star_p, door_p in (("甲子", 1, 1), ("乙丑", 9, 2), ("丙寅", 8, 3)):
        r = plates(core, "YANG", 1, hour)
        assert r["zhifu"]["to_palace"] == star_p and r["zhishi"]["to_palace"] == door_p
    r = plates(core, "YANG", 1, "甲辰")
    assert (r["zhifu"]["star"], r["zhishi"]["door"]) == ("天禽", "死門")


def test_unreproduced_example_is_documented(core):
    # 卷二 小滿上元陽五局 甲申日壬申時 "天柱為六庚下臨九宮": theo quy tắc chung 天柱 tới cung 2, không tới 9.
    r = plates(core, "YANG", 5, "壬申")
    assert "天柱" in r["by_palace"][2]["stars"]


def test_structure_every_hour(core):
    for dun in ("YANG", "YIN"):
        for ju in range(1, 10):
            for h in range(60):
                r = Q.plates(dun, ju, h, core.earth_plate(dun, ju), core.STARS, core.DOORS)
                outer = [x for x in r["palaces"] if x["palace"] != 5]
                assert sorted(t for x in outer for t in x["stars"]) == sorted(core.STARS.values())
                assert sorted(x["door"] for x in outer) == sorted(core.DOORS.values())
                assert len({x["spirit"] for x in outer}) == 8
                assert r["by_palace"][r["zhifu"]["to_palace"]]["spirit"] == "直符"
                assert r["zhifu"]["star"] in r["by_palace"][r["zhifu"]["to_palace"]]["stars"]
                assert r["by_palace"][r["zhishi"]["to_palace"]]["door"] + "門" == r["zhishi"]["door"]


def test_source_files_match_provenance():
    import hashlib
    import re
    data = Path(__file__).resolve().parents[2] / "data"
    rows = re.findall(r"\| (\S+\.wikisource\.txt) \| [^|]+ \| ([0-9a-f]{64}) \|", (data / "PROVENANCE.md").read_text(encoding="utf-8"))
    assert len(rows) == 4
    for name, sha in rows:
        assert hashlib.sha256((data / name).read_bytes()).hexdigest() == sha


def test_juan1_three_qi_walk_yang1(core):
    # 卷一: 甲子時 生門丙奇在艮, 乙奇在離, 丁奇在兌; 乙丑時 休門丙奇在坤, 乙在坎, 丁在震; 丙寅時 休門丙奇在震, 乙在二, 丁在六
    for hour, door, pos in (("甲子", ("生", 8), {"丙": 8, "乙": 9, "丁": 7}),
                            ("乙丑", ("休", 2), {"丙": 2, "乙": 1, "丁": 3}),
                            ("丙寅", ("休", 3), {"丙": 3, "乙": 2, "丁": 6})):
        bp = plates(core, "YANG", 1, hour)["by_palace"]
        assert bp[door[1]]["door"] == door[0]
        for stem, p in pos.items():
            assert stem in bp[p]["heaven_stems"], (hour, stem, p)


def test_liuyi_jixing_table_is_book_table_a():
    # doi_chieu/luc_nghi_kich_hinh.md, cách A: 甲子戊 3, 甲戌己 2, 甲申庚 8, 甲午辛 9, 甲辰壬 4, 甲寅癸 4
    assert {s: (x, p) for s, (x, _, p) in Q.LIUYI_JIXING.items()} == {
        "戊": ("甲子", 3), "己": ("甲戌", 2), "庚": ("甲申", 8), "辛": ("甲午", 9), "壬": ("甲辰", 4), "癸": ("甲寅", 4)}


def test_liuyi_jixing_named_exactly_when_zhifu_stem_in_its_palace(core):
    seen = set()
    for dun in ("YANG", "YIN"):
        for ju in range(1, 10):
            for h in range(60):
                r = Q.plates(dun, ju, h, core.earth_plate(dun, ju), core.STARS, core.DOORS)
                for x in r["palaces"]:
                    if x["palace"] == 5:
                        continue
                    named = [d for d in x["patterns"] if d["key"] == "六儀擊刑"]
                    lead = Q.XUN_YI[h - h % 10]      # nghi của tuần giờ, tức can của trực phù (sách: 甲子直符加三宮)
                    expect = [s for s in x["heaven_stems"] if s == lead and Q.LIUYI_JIXING[s][2] == x["palace"]]
                    assert [d["heaven"] for d in named] == expect
                    seen.update(expect)
                    for d in named:  # chỉ gọi tên: không có trường phán tốt xấu
                        assert set(d) == {"key", "vi", "heaven"}
    assert seen == set(Q.LIUYI_JIXING)  # cả sáu trường hợp đều xuất hiện ở đâu đó


def test_liuyi_jixing_label_and_other_patterns_unchanged(core):
    # 陽遁一局 丙寅時: 戊 ở cung 8 (青龍返首), không phải cung 3 nên không kích hình
    r = plates(core, "YANG", 1, "丙寅")
    assert [d["key"] for d in r["by_palace"][8]["patterns"]] == ["龍返首"]
    # tìm một bàn có 戊 ở cung 3 và kiểm nhãn
    for h in range(60):
        r = Q.plates("YANG", 1, h, core.earth_plate("YANG", 1), core.STARS, core.DOORS)
        named = [d for d in r["by_palace"][3]["patterns"] if d["key"] == "六儀擊刑"]
        if named:
            assert h < 10 and "戊" in r["by_palace"][3]["heaven_stems"]      # chỉ trong tuần 甲子, khi 戊 là can của trực phù
            d = named[0]
            assert d["vi"] == "Lục nghi kích hình (六儀擊刑): 戊 (Giáp Tý) tới cung 3"
            return
    raise AssertionError("không tìm thấy bàn có trực phù 戊 tới cung 3")
