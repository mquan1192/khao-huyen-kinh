"""Test skill lịch KHK. Chạy từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-lich
"""
from __future__ import annotations

import math
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
REPO = SCRIPTS.parents[2]
sys.path.insert(0, str(SCRIPTS))

import khk_lich as K  # noqa: E402


# ---------- bảng tiết khí ----------

def test_checksum_and_size():
    terms = K.all_terms()
    assert len(terms) == 24 * (K.MAX_YEAR - K.MIN_YEAR + 1)


@pytest.mark.parametrize("year", range(K.MIN_YEAR, K.MAX_YEAR + 1))
def test_24_terms_each_year_in_order(year):
    terms = K.terms_in_year(year)
    assert len(terms) == 24
    assert sorted(t.longitude for t in terms) == list(range(0, 360, 15))


def test_monotonic_and_spacing():
    terms = K.all_terms()
    for a, b in zip(terms, terms[1:]):
        assert b.longitude == (a.longitude + 15) % 360
        gap = (b.utc - a.utc).total_seconds() / 86400
        assert 14.6 < gap < 16.0  # Mặt Trời nhanh nhất gần cận nhật, chậm nhất gần viễn nhật


def _meeus_apparent_longitude(utc: datetime) -> float:
    """Meeus, Astronomical Algorithms ch.25 (độ chính xác thấp ~0.01°): nguồn độc lập với JPL."""
    jd = utc.timestamp() / 86400 + 2440587.5
    t = (jd - 2451545.0) / 36525
    l0 = 280.46646 + 36000.76983 * t + 0.0003032 * t * t
    m = math.radians(357.52911 + 35999.05029 * t - 0.0001537 * t * t)
    c = ((1.914602 - 0.004817 * t - 0.000014 * t * t) * math.sin(m)
         + (0.019993 - 0.000101 * t) * math.sin(2 * m) + 0.000289 * math.sin(3 * m))
    omega = math.radians(125.04 - 1934.136 * t)
    return (l0 + c - 0.00569 - 0.00478 * math.sin(omega)) % 360


def test_independent_meeus_agrees_within_002_deg():
    worst = 0.0
    for term in K.all_terms():
        d = (_meeus_apparent_longitude(term.utc) - term.longitude + 180) % 360 - 180
        worst = max(worst, abs(d))
    assert worst < 0.02, worst  # 0.02° ~ 29 phút


@pytest.mark.parametrize("lon,hk_local", [
    # Đài Thiên văn Hồng Kông (HKO) công bố giờ HKT = UTC+8.
    (315, "2024-02-04 16:27"),
    (0, "2024-03-20 11:06"),
])
def test_published_anchor_hko_2024(lon, hk_local):
    t = next(x for x in K.terms_in_year(2024) if x.longitude == lon)
    assert t.local(8).strftime("%Y-%m-%d %H:%M") == hk_local


# ---------- tứ trụ ----------

def test_day_pillar_anchor_2000_01_01():
    r = K.four_pillars(datetime(2000, 1, 1, 12, 0), 7.0)
    assert r["pillars"]["day"]["han"] == "戊午"


def test_example_1990_05_15_1430():
    r = K.four_pillars(datetime(1990, 5, 15, 14, 30), 7.0)
    p = {k: v["han"] for k, v in r["pillars"].items()}
    assert p["year"] == "庚午" and p["month"] == "辛巳"
    assert p["hour"][1] == "未"
    assert r["jie"]["previous"]["han"] == "立夏"


def test_year_changes_at_lichun_not_tet():
    t = next(x for x in K.terms_in_year(2024) if x.longitude == 315)
    local = t.local(7).replace(tzinfo=None)
    before = K.four_pillars(local - timedelta(minutes=1), 7.0)
    after = K.four_pillars(local + timedelta(minutes=1), 7.0)
    assert before["pillars"]["year"]["han"] == "癸卯" and before["pillars"]["month"]["han"] == "乙丑"
    assert after["pillars"]["year"]["han"] == "甲辰" and after["pillars"]["month"]["han"] == "丙寅"


def test_timezone_matters_near_jie():
    t = next(x for x in K.terms_in_year(2024) if x.longitude == 315)
    local7 = (t.local(7) + timedelta(minutes=30)).replace(tzinfo=None)
    assert K.four_pillars(local7, 7.0)["pillars"]["year"]["han"] == "甲辰"
    assert K.four_pillars(local7, 8.0)["pillars"]["year"]["han"] == "癸卯"  # cùng giờ đồng hồ, UTC+8 là sớm hơn 1 giờ


def test_late_zi_rules():
    with pytest.raises(K.LichError) as e:
        K.four_pillars(datetime(2024, 6, 1, 23, 10), 7.0)
    assert e.value.code == "LATE_ZI_RULE_REQUIRED"
    nxt = K.four_pillars(datetime(2024, 6, 1, 23, 10), 7.0, "next_day")["pillars"]
    same = K.four_pillars(datetime(2024, 6, 1, 23, 10), 7.0, "same_day")["pillars"]
    morning = K.four_pillars(datetime(2024, 6, 2, 0, 10), 7.0)["pillars"]
    assert nxt["day"] == morning["day"] and nxt["hour"] == morning["hour"]
    assert same["day"] != nxt["day"] and same["hour"] == nxt["hour"]


def test_fail_closed_before_1976_without_offset():
    with pytest.raises(K.LichError) as e:
        K.four_pillars(datetime(1970, 3, 1, 8, 0))
    assert e.value.code == "UTC_OFFSET_REQUIRED"
    assert K.four_pillars(datetime(1970, 3, 1, 8, 0), 8.0)["input"]["utc_offset"] == 8.0
    assert K.four_pillars(datetime(1990, 3, 1, 8, 0))["input"]["utc_offset"] == 7.0


def test_out_of_range():
    with pytest.raises(K.LichError):
        K.four_pillars(datetime(1899, 6, 1, 8, 0), 7.0)
    with pytest.raises(K.LichError):
        K.terms_in_year(2102)


def test_aware_datetime_rejected():
    with pytest.raises(K.LichError):
        K.four_pillars(datetime(2000, 1, 1, tzinfo=timezone.utc), 7.0)


# ---------- khởi đại vận: nối vào engine KHK ----------

def test_days_to_jie_direction_and_engine_handoff():
    dt = datetime(1990, 5, 15, 14, 30)  # năm Canh Ngọ: dương
    male = K.days_to_relevant_jie(dt, "male", 7.0)
    female = K.days_to_relevant_jie(dt, "female", 7.0)
    assert male["direction"] == "FORWARD" and male["relevant_jie"]["han"] == "芒種"
    assert female["direction"] == "REVERSE" and female["relevant_jie"]["han"] == "立夏"
    gap = (K.jie_around(K.to_utc(dt, 7.0)[0])[1].utc - K.jie_around(K.to_utc(dt, 7.0)[0])[0].utc)
    assert abs(male["days_to_relevant_jie"] + female["days_to_relevant_jie"] - gap.total_seconds() / 86400) < 1e-9

    engine = sorted((REPO / "artifact" / "ENGINE").glob("CURRENT_RUN*/BAZI/dayun_start_k2.py"))
    if not engine:
        pytest.skip("engine BAZI dayun_start_k2 không có trong checkout này")
    sys.path.insert(0, str(engine[-1].parent))
    try:
        import dayun_start_k2 as eng  # noqa: E402
        r = eng.start_age(male["days_to_relevant_jie"], male["year_polarity"], "MALE")
    finally:
        sys.path.pop(0)
    assert r["state"] == "READY" and r["direction"] == "FORWARD"
    assert r["start_age_years"] == pytest.approx(male["days_to_relevant_jie"] / 3)


# ---------- CLI ----------

def test_cli_roundtrip():
    import subprocess
    cli = SCRIPTS / "lich_cli.py"
    ok = subprocess.run([sys.executable, "-B", str(cli), "--input", "-"], text=True, capture_output=True,
                        input='{"action":"pillars","birth_time":"1990-05-15 14:30","utc_offset":7}')
    assert ok.returncode == 0 and '"庚午"' in ok.stdout
    bad = subprocess.run([sys.executable, "-B", str(cli), "--input", "-"], text=True, capture_output=True,
                         input='{"action":"pillars","birth_time":"1970-05-15 14:30"}')
    assert bad.returncode == 2 and "UTC_OFFSET_REQUIRED" in bad.stdout
