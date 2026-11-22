"""Test Mai Hoa. Chạy từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-mai-hoa
"""
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import mai_hoa_cli as M  # noqa: E402


def _declared(yb, mo, d, hb):
    return M.run({"question": "q", "method": "time",
                  "lunar_declared": {"year_branch": yb, "month": mo, "day": d, "hour_branch": hb}})


def test_book_guan_mei():
    # 卷一 觀梅占: 辰年十二月十七日申時 … 是為澤火革。初爻變咸，互見乾巽。兌金為體，離火克之 … 變為艮土，兌金得生
    r = _declared("辰", 12, 17, "申")
    assert r["cast"]["numbers"]["upper_sum"] == 34 and r["cast"]["numbers"]["total"] == 43
    assert r["main"]["name"] == "澤火革" and r["moving_line"] == 1 and r["changed"]["name"] == "澤山咸"
    assert (r["mutual"]["upper"]["han"], r["mutual"]["lower"]["han"]) == ("乾", "巽")
    assert r["body"]["han"] == "兌" and r["use"]["han"] == "離"
    assert r["relations"]["use"]["relation"] == "用克體" and r["relations"]["changed"]["relation"] == "用生體"


def test_book_mu_dan():
    # 卷一 牡丹占: 巳年三月十六日卯時 … 得天風姤 … 五爻動，變鼎卦，互見重乾。巽木為體，乾金克之
    r = _declared("巳", 3, 16, "卯")
    assert r["main"]["name"] == "天風姤" and r["moving_line"] == 5 and r["changed"]["name"] == "火風鼎"
    assert r["mutual"]["upper"]["han"] == r["mutual"]["lower"]["han"] == "乾"
    assert r["body"]["han"] == "巽" and r["relations"]["use"]["relation"] == "用克體"
    assert r["party"]["use_party"] == 2  # hỗ trên, hỗ dưới đều Kim như Dụng


def test_time_method_uses_vn_lunar_calendar():
    # 2026-11-22 = 14 tháng 10 năm Bính Ngọ (lịch Việt, khớp lunar-python); 09:30 giờ Tỵ
    r = M.run({"question": "q", "method": "time", "cast_time": "2026-11-22 09:30"})
    n = r["cast"]["numbers"]
    assert (n["year"], n["month"], n["day"], n["hour"]) == (7, 10, 14, 6)
    assert r["cast"]["upper"] == (7 + 10 + 14 - 1) % 8 + 1 and r["moving_line"] == (37 - 1) % 6 + 1
    assert r["season"]["season"] == "冬" and r["season"]["month_branch"] == "亥"


def test_numbers_methods():
    a = M.run({"question": "q", "method": "numbers", "numbers": [5], "cast_time": "2026-11-22 09:30"})
    assert a["main"]["name"] == "風水渙" and a["moving_line"] == 5  # 5 + giờ Tỵ (6)
    b = M.run({"question": "q", "method": "numbers", "numbers": [16, 8]})
    assert b["main"]["upper"]["han"] == "坤" and b["main"]["lower"]["han"] == "坤" and b["moving_line"] == 6
    assert b["season"] is None


def test_qian_kun_mutual_from_changed():
    r = M.run({"question": "q", "method": "numbers", "numbers": [1, 1]})
    assert r["main"]["name"] == "乾爲天" and r["mutual"]["from"] == "changed"
    assert any(w.startswith("QIAN_KUN_NO_MUTUAL") for w in r["warnings"])


def test_body_is_trigram_without_moving_line():
    for mv_total, body_pos in ((3, "upper"), (4, "lower")):
        r = M.run({"question": "q", "method": "numbers", "numbers": [1, mv_total - 1 if mv_total > 1 else 6]})
        assert r["body"]["han"] == r["main"][body_pos]["han"]


def test_fail_closed():
    assert M.run({"question": "", "method": "time", "cast_time": "2026-11-22 09:30"})["error"]["code"] == "QUESTION_REQUIRED"
    assert M.run({"question": "q"})["error"]["code"] == "METHOD_REQUIRED"
    assert M.run({"question": "q", "method": "time"})["error"]["code"] == "CAST_TIME_REQUIRED"
    assert M.run({"question": "q", "method": "time", "cast_time": "2026-11-22 23:10"})["error"]["code"] == "LATE_ZI_RULE_REQUIRED"
    assert M.run({"question": "q", "method": "numbers", "numbers": [0]})["error"]["code"] == "NUMBERS_INVALID"
    # 2025 có tháng 6 nhuận (lịch Việt): 2025-07-30 thuộc tháng nhuận
    leap = M.run({"question": "q", "method": "time", "cast_time": "2025-07-30 10:00"})
    assert leap["error"]["code"] == "LEAP_MONTH_RULE_REQUIRED" and leap["ask_user"]
    ok = M.run({"question": "q", "method": "time", "cast_time": "2025-07-30 10:00", "leap_month_number": 6})
    assert ok["ok"] and ok["cast"]["numbers"]["month"] == 6


def test_boundaries_and_cli():
    r = M.run({"question": "q", "method": "numbers", "numbers": [3, 4]})
    assert r["boundaries"]["auto_verdict"] is False and r["boundaries"]["authorship_claim"] is False
    p = subprocess.run([sys.executable, "-B", str(SCRIPTS / "mai_hoa_cli.py"), "--input", "-", "--format", "text"],
                       text=True, capture_output=True, input=json.dumps({"question": "q", "method": "numbers", "numbers": [3, 4]}))
    assert p.returncode == 0 and "Thể:" in p.stdout
