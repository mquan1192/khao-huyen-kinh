"""Test Lục Hào. Chạy từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-luc-hao
"""
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import khk_dich as D  # noqa: E402
import luc_hao_cli as C  # noqa: E402

# Lỗi chép đã biết trong 增刪卜易/3/八卦各宮全圖 (Wikisource rev 2100341). Ngoài các ô này, bảng phải khớp hết.
KNOWN_TYPOS = {
    ("兌爲澤", "hào6 chi 來≠未"), ("澤水困", "hào1 chi 卯≠寅"), ("地風升", "hào4 妻則≠妻財"),
    ("地火明夷", "hào4 chi 五≠丑"), ("澤天夬", "hào4 thiếu"),
}


def test_64_unique_hexagrams_in_8_palaces():
    idx = D.hexagram_index()
    assert len(idx) == 64 and len({v["name"] for v in idx.values()}) == 64
    for p in D.PALACE_ORDER:
        seq = D.palace_sequence(p)
        assert seq[0] == D.TRIGRAMS[p]["bits"] * 2 and seq[7][:3] == seq[0][:3]


def test_engine_reproduces_zengshan_table():
    diffs = set()
    for rec in D.transcription():
        bits = D.palace_sequence(rec["palace"])[rec["stage"]]
        h = D.hexagram(bits)
        for i, (x, ln) in enumerate(zip(rec["lines"], h["lines"]), 1):
            if x is None:
                diffs.add((rec["name"], f"hào{i} thiếu"))
                continue
            if (1 if x[3] == "⚊" else 0) != bits[i - 1]:
                diffs.add((rec["name"], f"hào{i} vạch"))
            if x[1] != ln["branch"]:
                diffs.add((rec["name"], f"hào{i} chi {x[1]}≠{ln['branch']}"))
            if x[0] != ln["kin"]:
                diffs.add((rec["name"], f"hào{i} {x[0]}≠{ln['kin']}"))
        shi = [i for i, x in enumerate(rec["lines"], 1) if x and x[4] == "世"]
        ying = [i for i, x in enumerate(rec["lines"], 1) if x and x[4] == "應"]
        assert shi == [h["world_line"]] and ying == [h["responding_line"]], rec["name"]
    assert diffs == KNOWN_TYPOS


def test_liu_chong_matches_text():
    # 八宮圖第三: 八宮第一卦皆是六沖卦，再者天雷無妄、雷天大壯也是六沖卦一共十卦
    chong = {v["name"] for b, v in D.hexagram_index().items() if D.hexagram(b)["liu_chong"]}
    assert chong == {"乾爲天", "坎爲水", "艮爲山", "震爲雷", "巽爲風", "離爲火", "坤爲地", "兌爲澤", "天雷無妄", "雷天大壯"}
    # 六合章: 卦逢六合者卽如天地否卦
    assert D.hexagram([0, 0, 0, 1, 1, 1])["liu_he"]


def test_book_example_jiaren_to_bi():
    # 旬空章: 辰月乙卯日占求財得家人之賁 — 丑財持世遇旬空, 巳火化回頭之克
    r = C.run({"question": "cầu tài", "month_branch": "辰", "day_ganzhi": "乙卯", "lines": [7, 8, 7, 8, 9, 7], "useful": "妻財"})
    assert r["ok"] and r["main"]["name"] == "風火家人" and r["changed"]["name"] == "山火賁"
    shi = r["main"]["lines"][1]
    assert shi["shi"] and shi["kin"] == "妻財" and shi["branch"] == "丑" and shi["time"]["xunkong"]
    l5 = r["main"]["lines"][4]
    assert l5["ying"] and l5["moving"] and l5["changes_to"]["branch"] == "子" and "回頭克" in l5["changes_to"]["tags"]
    assert l5["changes_to"]["kin"] == "父母"  # lục thân quẻ biến theo cung Tốn (Mộc) của quẻ chủ
    assert r["time"]["xunkong"] == ["子", "丑"]
    assert [l["spirit"] for l in r["main"]["lines"]][0] == "青龍"


def test_book_example_fushen_dun():
    # 用神章: 天山遁 không có 子孫; 乾爲天初爻子水伏於遁卦初爻辰土之下 … 飛來克伏
    r = C.run({"question": "con cái", "month_branch": "午", "day_ganzhi": "甲子", "lines": [8, 8, 7, 7, 7, 7], "useful": "子孫"})
    fs = r["useful"]["fushen"]
    assert r["main"]["name"] == "天山遁" and fs["state"] == "HIDDEN_SPIRIT_LOCATED"
    assert fs["line"] == 1 and fs["hidden"]["branch"] == "子" and fs["flying"]["branch"] == "辰"
    assert fs["flying_to_hidden"] == "khắc hào"


def test_six_spirits_table_main_text():
    # 六神章第十八: 戊日初爻勾陳, 己日滕蛇, 壬癸日白虎…
    for stem, first in (("甲", "青龍"), ("丙", "朱雀"), ("戊", "勾陳"), ("己", "螣蛇"), ("庚", "白虎"), ("壬", "玄武")):
        dg = next(D.STEMS[i % 10] + D.BRANCHES[i % 12] for i in range(60) if D.STEMS[i % 10] == stem)
        r = C.run({"question": "q", "month_branch": "子", "day_ganzhi": dg, "lines": [7] * 6})
        assert r["main"]["lines"][0]["spirit"] == first


@pytest.mark.parametrize("dg,void", [("甲子", "戌亥"), ("癸酉", "戌亥"), ("甲戌", "申酉"), ("甲申", "午未"),
                                     ("甲午", "辰巳"), ("甲辰", "寅卯"), ("甲寅", "子丑"), ("癸亥", "子丑")])
def test_xunkong(dg, void):
    idx = next(i for i in range(60) if D.STEMS[i % 10] + D.BRANCHES[i % 12] == dg)
    assert "".join(C.xunkong(idx)) == void


def test_time_from_calendar_and_fail_closed():
    r = C.run({"question": "q", "cast_time": "2024-02-04 17:00", "lines": [7] * 6})
    assert r["time"]["month_branch"] == "寅" and r["time"]["year_ganzhi"] == "甲辰"
    assert C.run({"question": "q", "lines": [7] * 6})["error"]["code"] == "CAST_TIME_REQUIRED"
    assert C.run({"question": "", "cast_time": "2024-02-04 17:00", "lines": [7] * 6})["error"]["code"] == "QUESTION_REQUIRED"
    assert C.run({"question": "q", "cast_time": "2024-02-04 23:10", "lines": [7] * 6})["error"]["code"] == "LATE_ZI_RULE_REQUIRED"
    assert C.run({"question": "q", "cast_time": "2024-02-04 17:00", "lines": [7] * 5})["error"]["code"] == "LINES_REQUIRED"
    bad = C.run({"question": "q", "cast_time": "2024-02-04 17:00", "lines": [7, 7, 7, 7, 7, 5]})
    assert bad["error"]["code"] == "LINE_VALUE_INVALID" and bad["ask_user"]


def test_line_notation_equivalent_and_static_has_no_changed():
    a = C.run({"question": "q", "month_branch": "子", "day_ganzhi": "甲子", "lines": [9, 8, 7, 6, 7, 8]})
    b = C.run({"question": "q", "month_branch": "子", "day_ganzhi": "甲子", "lines": ["○", "⚋", "⚊", "ㄨ", "少陽", "少陰"]})
    assert a["main"] == b["main"] and a["moving_lines"] == [1, 4]
    s = C.run({"question": "q", "month_branch": "子", "day_ganzhi": "甲子", "lines": [7, 8, 7, 8, 7, 8]})
    assert s["changed"] is None and s["moving_lines"] == []


def test_useful_category_routes_through_engine_and_no_verdict():
    r = C.run({"question": "q", "month_branch": "子", "day_ganzhi": "甲子", "lines": [7] * 6, "question_category": "WEALTH"})
    assert r["useful"]["kin"] == "妻財" and r["boundaries"]["auto_useful_god"] is True
    assert r["boundaries"]["auto_verdict"] is False and r["boundaries"]["predictive_claim"] is False
    none = C.run({"question": "q", "month_branch": "子", "day_ganzhi": "甲子", "lines": [7] * 6})
    assert any(w.startswith("USEFUL_NOT_CHOSEN") for w in none["warnings"])


def test_cli_text():
    cli = SCRIPTS / "luc_hao_cli.py"
    p = subprocess.run([sys.executable, "-B", str(cli), "--input", "-", "--format", "text"], text=True, capture_output=True,
                       input=json.dumps({"question": "q", "month_branch": "辰", "day_ganzhi": "乙卯", "lines": [7, 8, 7, 8, 9, 7]}))
    assert p.returncode == 0 and "風火家人" in p.stdout and "Thế" in p.stdout


def test_quai_than_reproduces_the_twelve_month_hexagrams():
    """火珠林 「阳世则从子月起，阴世还当午月生」: với 12 quẻ tiêu tức, quái thân phải ra đúng tháng của quẻ."""
    eng = D.load_engine()
    by_name = {v["name"]: k for k, v in D.hexagram_index().items()}
    want = {"乾爲天": "巳", "天風姤": "午", "天山遁": "未", "天地否": "申", "風地觀": "酉", "山地剝": "戌",
            "坤爲地": "亥", "地雷復": "子", "地澤臨": "丑", "地天泰": "寅", "雷天大壯": "卯", "澤天夬": "辰"}
    assert set(want) <= set(by_name), sorted(set(want) - set(by_name))
    for name, branch in want.items():
        main = D.hexagram(list(by_name[name]), eng)
        assert C.quai_than(main)["branch"] == branch, name
    # 易林補遺 卷一: 「革者二月之卦，二月建卯，恰好取初爻卯木爲身」
    ge = next(n for n in by_name if n.endswith("革"))
    q = C.quai_than(D.hexagram(list(by_name[ge]), eng))
    assert q["branch"] == "卯" and q["lines"] == [1] and len(q["also_used_by"]) == 2


def test_quai_than_is_reported_with_both_books():
    r = C.run({"question": "thử", "lines": [7, 8, 7, 9, 8, 8], "month_branch": "亥", "day_ganzhi": "甲子"})
    q = r["quai_than"]                                   # 雷火豐: Thế hào 5 âm, Ngọ Mùi Thân Dậu Tuất
    assert q["branch"] == "戌" and q["lines"] == [l["line"] for l in r["main"]["lines"] if l["branch"] == "戌"]
    assert q["source"]["source_id"] == "huozhulin" and q["variant"]["source_id"] == "zengshan_buyi"
    assert "không nghiệm" in C.render_text(r)


def test_najia_note_names_old_books_and_keeps_code():
    """doi_chieu/nap_giap.md: bảng nạp giáp được 10 sách cổ xác nhận; hào hai, ba chỉ 增刪卜易 nêu trực tiếp."""
    note = C.NAJIA_EDITORIAL_LAYER_NOTE
    assert note.startswith("NAJIA_EDITORIAL_LAYER:")
    assert sum(b in note for b in ("御定星厯考原", "欽定協紀辨方書", "易學啟蒙通釋", "易通變", "增刪卜易", "遁甲演義",
                                   "靈城精義", "天原發微", "催官篇", "三命通會")) == 10
    assert "10 sách" in note and "ghi chú nguồn" in note and "hào hai, hào ba chỉ 增刪卜易" in note
    assert "lấy từ phần người chép" not in note, "lời cũ nói bảng chỉ lấy từ phần người chép thêm"
    r = C.run({"question": "q", "month_branch": "子", "day_ganzhi": "甲子", "lines": [7] * 6})
    if r["main"]["profiles"]["najia_witness"] == "LATER_EDITORIAL_ADDITION":
        assert note in r["warnings"]
