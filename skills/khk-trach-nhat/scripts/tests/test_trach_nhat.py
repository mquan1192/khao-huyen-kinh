"""Test Trạch Nhật. Chạy từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-trach-nhat
"""
from __future__ import annotations

import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import swisseph_kh_shim as SH  # noqa: E402
import trach_nhat_cli as T  # noqa: E402

DEC = {"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-31"}


def test_shim_exact_at_solar_term_nodes():
    for t in SH.L.terms_in_year(2026):
        jd = t.utc.timestamp() / 86400 + 2440587.5
        lon = SH.calc_ut(jd, SH.SUN)[0][0]
        assert min(abs(lon - t.longitude), 360 - abs(lon - t.longitude)) < 1e-6


def test_engine_month_follows_jie_with_shim():
    # Lập Xuân 2024 = 2024-02-04 16:27 giờ Hà Nội: 12:00 hôm đó vẫn là tháng 丑 (index 12), hôm sau là 寅 (index 1)
    r = T.run({"action": "祭祀", "start_date": "2024-02-04", "end_date": "2024-02-05", "top_n": 50})
    rows = {x["date"]: x for x in r["strict_candidates"] + r["review_required"]}
    assert rows["2024-02-04"]["solar_month"]["index"] == 12 and rows["2024-02-05"]["solar_month"]["index"] == 1


def test_all_93_actions_have_vietnamese_names():
    import yaml
    doc = yaml.safe_load((T.DEFAULT_ENGINE / "CURRENT_RUN4204/TRACH_NHAT/ACTION_RULES_V11_FULL_CANDIDATE.yaml").read_text(encoding="utf-8"))
    acts = {a for r in doc["rules"] for a in r["actions"]}
    assert len(acts) == 93 and acts == set(T.ACTION_VI)


def test_search_partitions_every_day_and_strict_have_no_ji():
    r = T.run({**DEC, "top_n": 100})
    assert r["ok"] and r["evaluated"] == 31
    dates = [x["date"] for x in r["strict_candidates"] + r["review_required"]] + r["rejected_dates"]
    assert len(set(dates)) == 31
    for x in r["strict_candidates"]:
        assert x["action_state"] in ("YI", "DEFAULT_PERMISSIVE") and not x["ji_matched"] and x["decision"].startswith("STRICT")
    assert r["boundaries"]["predictive_claim"] is False and r["boundaries"]["historical_calendar_used"] is False


def test_vietnamese_action_alias_and_unknown():
    assert T.run({**DEC, "action": "Cưới gả"})["action"] == "嫁娶"
    bad = T.run({**DEC, "action": "đi chơi"})
    assert bad["error"]["code"] == "ACTION_UNKNOWN" and bad["ask_user"]
    assert T.run({**DEC, "start_date": "x"})["error"]["code"] == "DATE_RANGE_REQUIRED"
    assert T.run({**DEC, "end_date": "2028-12-31"})["error"]["code"] == "DATE_RANGE_INVALID"


def test_person_clash_moves_day_out_of_strict():
    base = T.run({**DEC, "top_n": 100})
    day = base["strict_candidates"][0]
    clash_branch = "子丑寅卯辰巳午未申酉戌亥"[("子丑寅卯辰巳午未申酉戌亥".index(day["day_ganzhi"][1]) + 6) % 12]
    stem = next(s for s in "甲乙丙丁戊己庚辛壬癸" if ("甲乙丙丁戊己庚辛壬癸".index(s) - "子丑寅卯辰巳午未申酉戌亥".index(clash_branch)) % 2 == 0)
    r = T.run({**DEC, "top_n": 100, "people": [{"name": "A", "year_ganzhi": stem + clash_branch}]})
    row = next(x for x in r["strict_candidates"] + r["review_required"] if x["date"] == day["date"])
    assert row["decision"] == "REVIEW" and row["person_conflicts"]
    assert any(w.startswith("NO_PARTNER_AGE_MATCHING") for w in r["warnings"])
    assert T.run({**DEC, "people": [{"name": "A"}]})["error"]["code"] == "PERSON_INVALID"


def test_user_constraints_weekday_and_forbidden():
    r = T.run({**DEC, "top_n": 100, "allowed_weekdays": [6, 7]})
    assert all(x["weekday"] in (6, 7) for x in r["strict_candidates"])
    first = T.run({**DEC, "top_n": 100})["strict_candidates"][0]["date"]
    r2 = T.run({**DEC, "top_n": 100, "forbidden_dates": [first]})
    assert first not in [x["date"] for x in r2["strict_candidates"]]


def test_hours_source_table_or_bounded_fallback():
    r = T.run({**DEC, "top_n": 100})
    for x in r["strict_candidates"] + r["review_required"]:
        if x["hour_source"] == "SOURCE_TABLE_READY":
            assert len(x["hours"]) == 12 and all("shensha" in h for h in x["hours"])
        else:
            assert all(h["relation"] not in ("時破", "時刑") for h in x["hours"])


@pytest.mark.skipif(not __import__("importlib").util.find_spec("swisseph"), reason="máy không có pyswisseph")
def test_shim_matches_real_swisseph():
    # Đã chạy 8372 cặp (việc, ngày) trên 3 khoảng 1990, 2026, 2060: 0 khác biệt. Ở đây kiểm nhanh 1 khoảng.
    code = ("import sys,json;sys.dont_write_bytecode=True;sys.path.insert(0,%r);import trach_nhat_cli as T;"
            "r=T.run({'action':'移徙','start_date':'2026-01-01','end_date':'2026-04-30','top_n':500},use_real_swisseph=%s);"
            "print(json.dumps([(x['date'],x['decision'],x['active_factors']) for x in r['strict_candidates']+r['review_required']]+r['rejected_dates']))")
    outs = [subprocess.run([sys.executable, "-B", "-c", code % (str(SCRIPTS), flag)], capture_output=True, text=True).stdout
            for flag in ("True", "False")]
    assert outs[0] and outs[0] == outs[1]


def test_cli_list_and_text():
    cli = SCRIPTS / "trach_nhat_cli.py"
    lst = subprocess.run([sys.executable, "-B", str(cli), "--list-actions"], capture_output=True, text=True)
    assert lst.returncode == 0 and "嫁娶" in json.loads(lst.stdout)
    p = subprocess.run([sys.executable, "-B", str(cli), "--input", "-", "--format", "text"], capture_output=True, text=True,
                       input=json.dumps({**DEC, "end_date": "2026-12-10"}))
    assert p.returncode == 0 and "Cưới gả" in p.stdout


def test_include_rejected_rows_is_opt_in():
    plain = T.run(dict(DEC))
    assert "rejected_rows" not in plain
    full = T.run({**DEC, "include_rejected_rows": True, "top_n": 400})
    rows = full["rejected_rows"]
    assert [r["date"] for r in rows] == full["rejected_dates"]
    assert all(r["decision"] == "REJECT" and r["lunar"] for r in rows)
    dates = {r["date"] for r in full["strict_candidates"] + full["review_required"] + rows}
    assert len(dates) == full["evaluated"] == 31
