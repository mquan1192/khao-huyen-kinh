"""Bát Trạch theo 陽宅十書: cung phúc nguyên theo năm sinh và sao du niên của tám phương."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import bat_trach as B  # noqa: E402
import khk_api as A  # noqa: E402
from test_server import _start, jreq  # noqa: E402

# Bảng 三元甲子福德宮定局 của sách (古今圖書集成 藝術典 卷675), chép nguyên: can chi năm, cung nam, cung nữ;
# "中" là chữ sách ghi "男中寄坤" / "女中寄艮". Ba dòng: thượng nguyên (từ 1504, 1684, 1864…), trung nguyên, hạ nguyên.
BOOK = [
    (
    "甲子坎中 乙丑離乾 丙寅艮兌 丁卯兌艮 戊辰乾離 己巳中坎 庚午巽坤 辛未震震 壬申坤巽 癸酉坎中 甲戌離乾 乙亥艮兌 丙子兌艮 丁丑乾離 戊寅中坎 "
    "己卯巽坤 庚辰震震 辛巳坤巽 壬午坎中 癸未離乾 甲申艮兌 乙酉兌艮 丙戌乾離 丁亥中坎 戊子巽坤 己丑震震 庚寅坤巽 辛卯坎中 壬辰離乾 癸巳艮兌 "
    "甲午兌艮 乙未乾離 丙申中坎 丁酉巽坤 戊戌震震 己亥坤巽 庚子坎中 辛丑離乾 壬寅艮兌 癸卯兌艮 甲辰乾離 乙巳中坎 丙午巽坤 丁未震震 戊申坤巽 "
    "己酉坎中 庚戌離乾 辛亥艮兌 壬子兌艮 癸丑乾離 甲寅中坎 乙卯巽坤 丙辰震震 丁巳坤巽 戊午坎中 己未離乾 庚申艮兌 辛酉兌艮 壬戌乾離 癸亥中坎"),
    (
    "甲子巽坤 乙丑震震 丙寅坤巽 丁卯坎中 戊辰離乾 己巳艮兌 庚午兌艮 辛未乾離 壬申中坎 癸酉巽坤 甲戌震震 乙亥坤巽 丙子坎中 丁丑離乾 戊寅艮兌 "
    "己卯兌艮 庚辰乾離 辛巳中坎 壬午巽坤 癸未震震 甲申坤巽 乙酉坎中 丙戌離乾 丁亥艮兌 戊子兌艮 己丑乾離 庚寅中坎 辛卯巽坤 壬辰震震 癸巳坤巽 "
    "甲午坎中 乙未離乾 丙申艮兌 丁酉兌艮 戊戌乾離 己亥中坎 庚子巽坤 辛丑震震 壬寅坤巽 癸卯坎中 甲辰離乾 乙巳艮兌 丙午兌艮 丁未乾離 戊申中坎 "
    "己酉巽坤 庚戌震震 辛亥坤巽 壬子坎中 癸丑離乾 甲寅艮兌 乙卯兌艮 丙辰乾離 丁巳中坎 戊午巽坤 己未震震 庚申坤巽 辛酉坎中 壬戌離乾 癸亥艮兌"),
    (
    "甲子兌艮 乙丑乾離 丙寅中坎 丁卯巽坤 戊辰震震 己巳坤巽 庚午坎中 辛未離乾 壬申艮兌 癸酉兌艮 甲戌乾離 乙亥中坎 丙子巽坤 丁丑震震 戊寅坤巽 "
    "己卯坎中 庚辰離乾 辛巳艮兌 壬午兌艮 癸未乾離 甲申中坎 乙酉巽坤 丙戌震震 丁亥坤巽 戊子坎中 己丑離乾 庚寅艮兌 辛卯兌艮 壬辰乾離 癸巳中坎 "
    "甲午巽坤 乙未震震 丙申坤巽 丁酉坎中 戊戌離乾 己亥艮兌 庚子兌艮 辛丑乾離 壬寅中坎 癸卯巽坤 甲辰震震 乙巳坤巽 丙午坎中 丁未離乾 戊申艮兌 "
    "己酉兌艮 庚戌乾離 辛亥中坎 壬子巽坤 癸丑震震 甲寅坤巽 乙卯坎中 丙辰離乾 丁巳艮兌 戊午兌艮 己未乾離 庚申中坎 辛酉巽坤 壬戌震震 癸亥坤巽")
]


def test_fu_yuan_matches_the_book_table_for_all_180_years():
    for k, row in enumerate(BOOK):
        cells = row.split()
        assert len(cells) == 60
        for n, cell in enumerate(cells):
            gz, male, female = cell[:2], cell[2], cell[3]
            for start in (1504 + 60 * k, 1864 + 60 * k, 2044 + 60 * k):
                y = start + n
                if not B.MIN_YEAR <= y <= B.MAX_YEAR:
                    continue
                assert B.ganzhi(y) == gz
                m, f = B.fu_yuan(y, "nam"), B.fu_yuan(y, "nu")
                assert (m["vi"], m["via_center"]) == ((B.GUA_VI["坤"], True) if male == "中" else (B.GUA_VI[male], False)), y
                assert (f["vi"], f["via_center"]) == ((B.GUA_VI["艮"], True) if female == "中" else (B.GUA_VI[female], False)), y


def test_known_years():
    """Ví dụ trong sách: "中元甲子宅主乙丑年生 … 是謂震宅生人", "中元甲子宅母丙寅年生 … 是謂巽宅生人" (trung nguyên 1924)."""
    assert B.fu_yuan(1925, "nam")["gua"] == "震" and B.fu_yuan(1926, "nu")["gua"] == "巽"
    assert B.fu_yuan(1984, "nam")["gua"] == "兌" and B.fu_yuan(1984, "nu")["gua"] == "艮"
    assert B.fu_yuan(1984, "nam")["yuan"] == {"han": "下元", "vi": "Hạ nguyên", "from": 1984}
    assert B.fu_yuan(1986, "nam")["number"] == 5 and B.fu_yuan(1986, "nam")["gua"] == "坤"   # nam số 5 gửi Khôn


def test_you_nian_matches_the_book_examples():
    by = lambda g: {d["gua"]: d["star"]["han"] for d in B.directions(g)}  # noqa: E731
    # 圖說: "乾上開門坎為六煞 … 艮為天乙 … 震為五鬼 … 巽為禍害 … 離為破軍 … 坤為延年 … 兌為生氣"
    assert by("乾") == {"乾": "伏位", "坎": "六煞", "艮": "天乙", "震": "五鬼", "巽": "禍害", "離": "絕命",
                        "坤": "延年", "兌": "生氣"}
    # 東四位坎宮生人: "門宜走東南巽方 … 生氣門 … 正北坎方福德門 … 正南離方延年門"
    k = by("坎")
    assert (k["巽"], k["坎"], k["離"]) == ("生氣", "伏位", "延年")
    # 東四位離宮生人: "東南巽方己字天乙門 … 正北坎方壬字延年門 … 東方甲卯乙字生氣門"
    li = by("離")
    assert (li["巽"], li["坎"], li["震"]) == ("天乙", "延年", "生氣")


def test_you_nian_structure():
    for g in B.GUA:
        rows = B.directions(g)
        assert [r["gua"] for r in rows] == list("坎艮震巽離坤兌乾")
        groups = [r["star"]["group"] for r in rows]
        assert groups.count("cat") == 3 and groups.count("hung") == 4 and groups.count("ban_cung") == 1
        own = {r["gua"]: r["star"]["han"] for r in rows}
        # Du niên đối xứng: sao của B nhìn từ A bằng sao của A nhìn từ B.
        for h in B.GUA:
            assert own[h] == {r["gua"]: r["star"]["han"] for r in B.directions(h)}[g]
        # Đông tứ mệnh có ba sao tốt ở ba cung Đông tứ còn lại, Tây tứ cũng vậy.
        same = (B.EAST if g in B.EAST else set(B.GUA) - B.EAST) - {g}
        assert {h for h, s in own.items() if s in ("生氣", "天乙", "延年")} == same


def test_build_and_year_boundary():
    r = B.build({"year": 1989, "gender": "nữ", "year_ganzhi_lichun": "庚午"})
    assert r["menh"]["ganzhi"] == "己巳" and r["alt"]["menh"]["ganzhi"] == "庚午"
    assert any(w.startswith("YEAR_BOUNDARY") for w in r["warnings"])
    assert B.build({"year": 1990, "gender": "nam", "year_ganzhi_lichun": "庚午"})["alt"] is None
    for bad, code in (({"year": 1800, "gender": "nam"}, "YEAR_INVALID"), ({"year": 1990}, "GENDER_REQUIRED"),
                      ({"year": "1990", "gender": "nam"}, "YEAR_INVALID")):
        with pytest.raises(A.ApiError) as e:
            B.build(bad)
        assert e.value.code == code


def test_api_needs_token_and_runs():
    srv, url = _start({"KHK_TOKEN": "246810"})
    try:
        body = {"year": 1990, "gender": "nam"}
        assert jreq(f"{url}/api/bat-trach", body)[0] == 401
        s, _, d = jreq(f"{url}/api/bat-trach", body, headers={"Authorization": "Bearer 246810"})
        assert s == 200 and d["schema"] == B.SCHEMA and d["menh"]["vi"] == "Khảm" and len(d["directions"]) == 8
    finally:
        srv.shutdown()
        srv.server_close()
