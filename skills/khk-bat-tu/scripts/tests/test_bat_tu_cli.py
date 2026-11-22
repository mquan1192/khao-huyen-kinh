"""Test skill Bát Tự. Từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-bat-tu
"""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
REPO = SCRIPTS.parents[2]
sys.path.insert(0, str(SCRIPTS))
import bat_tu_cli as B  # noqa: E402


def chart(**kw):
    return B.run({"birth_time": "1990-05-15 14:30", "sex": "nam"} | kw)


def test_reference_case_1990():
    r = chart(query_year=2026)
    assert r["ok"], r
    P = r["pillars"]
    assert [P[k]["ganzhi"] for k in ("year", "month", "day", "hour")] == ["庚午", "辛巳", "庚辰", "癸未"]
    assert [P[k]["stem_ten_god"]["han"] for k in ("year", "month", "hour")] == ["比肩", "劫財", "傷官"]
    assert [h["stem"] for h in P["month"]["hidden_stems"]] == ["丙", "庚", "戊"]
    assert P["month"]["hidden_stems"][1]["revealed"] is True  # 庚 lộ ở trụ năm/ngày
    assert r["month_command"]["month_ten_god"] == "七殺"
    d = r["dayun"]
    assert d["direction"] == "FORWARD" and d["relevant_jie"]["han"] == "芒種"
    assert [x["ganzhi"] for x in d["pillars"]][:4] == ["壬午", "癸未", "甲申", "乙酉"]
    assert 7.1 < d["start_age_years"] < 7.3
    assert r["liunian"]["ganzhi"] == "丙午" and r["liunian"]["dayun_in_effect_mid_year"] == "甲申"


def test_female_reverses_dayun():
    d = chart(sex="nữ")["dayun"]
    assert d["direction"] == "REVERSE" and [x["ganzhi"] for x in d["pillars"]][:2] == ["庚辰", "己卯"]


@pytest.mark.parametrize("branch,expected", list(B.HIDDEN_STEMS.items()))
def test_hidden_stems_match_yuanhai_song(branch, expected):
    song = ("子宫癸水在其中，丑癸辛金己土同；寅宫甲木兼丙戊，卯宫乙木独相逢。辰藏乙戊三分癸，巳中庚金丙戊丛；"
            "午宫丁火并己土，未宫乙己丁共宗。申位庚金壬水戊，酉宫辛金独丰隆；戌宫辛金及丁戊，亥藏壬甲是真踪。")
    clauses = dict(zip(B.L.BRANCHES, [c for c in song.replace("；", "，").replace("。", "，").split("，") if c]))
    members = {ch for ch in clauses[branch] if ch in B.L.STEMS}
    assert members == set(expected)
    assert B.ELEMENT_VI[B.BRANCH_ELEMENT[branch]] == {"甲": "Mộc", "乙": "Mộc", "丙": "Hỏa", "丁": "Hỏa", "戊": "Thổ",
                                                      "己": "Thổ", "庚": "Kim", "辛": "Kim", "壬": "Thủy",
                                                      "癸": "Thủy"}[expected[0]]


def test_no_auto_strength_or_useful_god():
    r = chart(query_year=2026)
    assert r["strength"]["state_source"] == "NOT_DETERMINED_BY_KHK"
    assert r["strength"]["traditional_tendency"] == "UNRESOLVED"
    assert r["liunian"]["xingyun"]["state"] == "UNRESOLVED_NATAL_XIJI"
    assert r["boundaries"]["universal_useful_god"] is False and r["boundaries"]["predictive_claim"] is False


def test_user_declared_strength_and_xiji_flow_into_engine():
    r = chart(query_year=2026, strength_state="WEAK",
              natal_xiji={"profile_id": "USER_TEACHER_A", "favorable_tokens": ["EARTH"], "unfavorable_tokens": ["FIRE"]})
    assert r["strength"]["state_source"] == "USER_DECLARED" and r["strength"]["traditional_tendency"] == "喜幫喜助"
    x = r["liunian"]["xingyun"]
    assert x["liunian"]["state"] == "ACTIVATES_NATAL_UNFAVORABLE"  # 丙午 toàn Hỏa
    assert x["overlay"]["deterministic_event"] is False and x["overlay"]["probability"] is None


@pytest.mark.parametrize("raw,code", [
    ({"birth_time": "1990-05-15 14:30"}, "MISSING_REQUIRED_INPUT"),
    ({"sex": "nam"}, "MISSING_REQUIRED_INPUT"),
    ({"birth_time": "1970-05-15 14:30", "sex": "nam"}, "UTC_OFFSET_REQUIRED"),
    ({"birth_time": "1990-05-15 23:30", "sex": "nam"}, "LATE_ZI_RULE_REQUIRED"),
    ({"birth_time": "1990-05-15 14:30", "sex": "nam", "calendar_type": "lunar"}, "SOLAR_DATE_REQUIRED"),
    ({"birth_time": "1990-05-15 14:30", "sex": "nam", "strength_state": "AUTO"}, "STRENGTH_STATE_INVALID"),
    ({"birth_time": "15/05/1990", "sex": "nam"}, "BIRTH_TIME_INVALID"),
])
def test_fail_closed_asks_user(raw, code):
    r = B.run(raw)
    assert not r["ok"] and r["error"]["code"] == code


def test_near_jie_warning():
    t = next(x for x in B.L.terms_in_year(2024) if x.longitude == 315)
    local = (t.local(7)).strftime("%Y-%m-%d %H:%M")
    r = B.run({"birth_time": local, "sex": "nam"})
    assert any(w.startswith("BORN_NEAR_JIE") for w in r["warnings"])


def test_engine_tamper_fails_closed(tmp_path):
    eng = tmp_path / "ENGINE"
    for rel in list(B.ENGINE_MODULES.values()) + [f"META/CHECKSUMS_FULL_RUN{B.ENGINE_RUN}.sha256"]:
        (eng / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(B.DEFAULT_ENGINE / rel, eng / rel)
    p = eng / B.ENGINE_MODULES["ten_gods"]
    p.write_text(p.read_text(encoding="utf-8") + "\n# tamper\n", encoding="utf-8")
    r = B.run({"birth_time": "1990-05-15 14:30", "sex": "nam"}, eng)
    assert not r["ok"] and r["error"]["code"] == "BOOT_INTEGRITY_FAIL_ENGINE"


def test_cli_stdin_roundtrip():
    p = subprocess.run([sys.executable, "-B", str(SCRIPTS / "bat_tu_cli.py"), "--input", "-"], text=True,
                       capture_output=True, input=json.dumps({"birth_time": "1990-05-15 14:30", "sex": "nam"}))
    assert p.returncode == 0 and json.loads(p.stdout)["pillars"]["day"]["ganzhi"] == "庚辰"
