"""Thái Ất 歲計: đối chiếu quy tắc với chữ và bảng của 太乙金鏡式經."""
from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import khk_taiyi as T  # noqa: E402
import tam_thuc_cli as C  # noqa: E402

FIELDS = ("taiyi_palace", "tianmu", "host_suan", "shiji", "guest_suan", "jishen")
# Ô trong bảng 卷三 lệch với quy tắc 卷一/卷二 (ghi trong data/PROVENANCE.md). Mọi ô khác phải khớp.
KNOWN_TABLE_CELLS = {
    "YANG": {(39, "host_suan"), (50, "host_suan")},
    "YIN": {(11, "guest_suan"), (15, "guest_suan"), (25, "host_suan"), (26, "host_suan"), (27, "host_suan"),
            (37, "shiji"), (43, "shiji"), (43, "guest_suan"), (44, "shiji"), (44, "guest_suan"),
            (46, "guest_suan"), (70, "host_suan")},
}


@pytest.fixture(scope="module")
def tables():
    return T.parse_lizheng_tables()


@pytest.mark.parametrize("dun", ["YANG", "YIN"])
def test_rules_reproduce_lizheng_table(tables, dun):
    rows = tables[dun]
    assert [r["ju"] for r in rows] == list(range(1, 73))
    diff = {(r["ju"], f) for r in rows for f in FIELDS if T.ju_chart(r["ju"], dun)[f] != r[f]}
    assert diff == KNOWN_TABLE_CELLS[dun]
    total = 72 * len(FIELDS)
    assert total - len(diff) >= 420  # 430/432 dương, 420/432 âm


def test_first_row_generals_listed(tables):
    # Hàng 1 hai bảng có ghi tướng: dương 主7/1 客3/9, âm 主5/5 客9/7
    for dun, listed in (("YANG", [7, 1, 3, 9]), ("YIN", [5, 5, 9, 7])):
        c = T.ju_chart(1, dun)
        assert tables[dun][0]["generals_listed"] == listed
        assert [c["host_generals"]["big"], c["host_generals"]["deputy"], c["guest_generals"]["big"],
                c["guest_generals"]["deputy"]] == listed


@pytest.mark.parametrize("suan,big,deputy", [(18, 8, 4), (16, 6, 8), (14, 4, 2), (9, 9, 7), (40, 4, 2), (30, 3, 9),
                                             (13, 3, 9), (29, 9, 7), (10, 1, 3)])
def test_generals_match_book_examples(suan, big, deputy):
    # 卷五 ví dụ 日計: 主筭十八大將八參將四, 客筭四十大將四宫參將二宫, 客計三十大將三 …; 卷二 若得十置一
    assert T.general_palace(suan) == {"big": big, "deputy": deputy}


def test_epoch_and_ji_chronology():
    # 卷一: tới 大唐甲子(724) tích 1.937.281; 卷二 帝王年紀
    c = T.year_chart(724)
    assert (c["accumulated_years"], c["year_ganzhi"], c["ji"], c["ju"], c["door"]) == (1937281, "甲子", 3, 49, "開")
    assert T.year_chart(754)["door"] == "休"  # 至三十一年甲午嵗即休門為直使
    for year, ji in ((604, 1), (664, 2), (-236, 5), (-56, 2)):  # 隋仁壽四年, 唐麟德元年, 秦始皇十年, 漢五鳳元年
        r = T.year_chart(year)
        assert r["year_ganzhi"] == "甲子" and r["ji"] == ji


def test_tianmu_cycles_and_jishen():
    assert T.TIANMU_YANG[:6] == ["武德", "太蔟", "陰主", "陰德", "陰德", "大義"]
    assert T.TIANMU_YANG.count("大武") == 2 and T.TIANMU_YIN.count("和德") == 2
    # 卷一 六紀 bảng: 一紀 武徳, 二紀 地主, 三紀 大炅 (kèm 太乙 1/6/1)
    for ji, (palace, god) in enumerate([(1, "武德"), (6, "地主"), (1, "大炅"), (6, "武德"), (1, "地主"), (6, "大炅")]):
        c = T.year_chart(604 + 60 * ji)
        assert (c["taiyi_palace"], c["tianmu"], c["jishen"], c["hexin"]) == (palace, god, "寅", "丑")


def test_cli_year_2026_and_engine_agreement():
    r = C.run({"system": "taiyi", "year": 2026})
    assert r["ok"] and r["year_ganzhi"] == "丙午" and r["ju"] == 55
    assert r["taiyi"]["palace"] == 3 and r["wenchang_tianmu"]["han"] == "武德" and r["shiji_kemu"]["han"] == "和德"
    assert (r["host"]["suan"], r["guest"]["suan"]) == (16, 3)
    assert "掩" in [x["key"] for x in r["relations"]]
    assert r["boundaries"]["predictive_claim"] is False
    r2 = C.run({"system": "taiyi", "accumulated_years": 1938583})
    assert r2["ju"] == 55 and r2["accumulated_source"] == "USER_DECLARED"


# Ví dụ ở 卷五–卷九 (độc lập với bảng 卷三): (cục, độn, giá trị sách ghi)
LATER_EXAMPLES = [
    (1, "YANG", dict(taiyi_palace=1, tianmu="武德", host_suan=7, jishen="寅", shiji="大武", guest_suan=13)),  # 卷六, sách ghi 第二局
    (7, "YANG", dict(taiyi_palace=3)),
    (13, "YANG", dict(taiyi_palace=6, tianmu="大炅", host_suan=18, jishen="寅", shiji="太陽", guest_suan=19)),
    (22, "YANG", dict(taiyi_palace=9, tianmu="陰德", host_suan=16, jishen="巳", shiji="天道", guest_suan=30)),
    (28, "YANG", dict(taiyi_palace=2, tianmu="呂申", host_suan=14, jishen="亥", shiji="大炅", guest_suan=9)),
    (52, "YIN", dict(taiyi_palace=8, tianmu="陽德", jishen="巳", shiji="太蔟", guest_suan=7)),
    (25, "YANG", dict(taiyi_palace=1, tianmu="地主", jishen="寅", shiji="大義", guest_suan=40)),
    (2, "YANG", dict(taiyi_palace=1, tianmu="太蔟", jishen="丑", shiji="陰主", guest_suan=1)),
    (8, "YANG", dict(taiyi_palace=3, tianmu="陽德", jishen="未", shiji="大武", guest_suan=22)),
]


@pytest.mark.parametrize("ju,dun,expected", LATER_EXAMPLES)
def test_later_volume_examples(ju, dun, expected):
    c = T.ju_chart(ju, dun)
    assert {k: c[k] for k in expected} == expected
