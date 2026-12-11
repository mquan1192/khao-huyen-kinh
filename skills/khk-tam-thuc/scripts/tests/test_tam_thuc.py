"""Test Tam Thức. Chạy từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-tam-thuc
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

import tam_thuc_cli as C  # noqa: E402


def test_qimen_example_li_dong_middle_yuan():
    # 2026-11-22 09:30: tiết Lập Đông (小雪 vào chiều hôm đó), ngày 庚子 → phù đầu 己亥 (trung nguyên) → âm độn 9 cục
    r = C.run({"system": "qimen", "time": "2026-11-22 09:30", "profile": "CHAIBU"})
    assert r["ok"] and r["solar_term"]["han"] == "立冬" and r["futou"]["ganzhi"] == "己亥"
    assert (r["dun"], r["yuan"], r["ju"]) == ("YIN", "MIDDLE", 9)
    plate = {x["palace"]: x["stem"] for x in r["earth_plate"]}
    assert plate == {9: "戊", 8: "己", 7: "庚", 6: "辛", 5: "壬", 4: "癸", 3: "丁", 2: "丙", 1: "乙"}


def test_qimen_term_switch_changes_ju():
    # Cùng ngày 庚子, sau giờ giao 小雪 (15:xx) → 小雪 trung nguyên = âm 8 cục
    t = next(x for x in C.L.terms_in_year(2026) if x.longitude == 240).local(7)
    after = C.run({"system": "qimen", "time": (t.replace(tzinfo=None).replace(second=0, microsecond=0)
                                               .__add__(__import__("datetime").timedelta(minutes=2))).strftime("%Y-%m-%d %H:%M"),
                       "profile": "CHAIBU"})
    assert after["solar_term"]["han"] == "小雪" and after["ju"] == 8 and after["dun"] == "YIN"


@pytest.mark.parametrize("time", ["2024-01-10 08:00", "2024-06-21 12:00", "2025-03-03 18:00", "2030-12-31 06:00"])
def test_qimen_structure(time):
    r = C.run({"system": "qimen", "time": time})
    assert r["dun"] in ("YANG", "YIN") and 1 <= r["ju"] <= 9
    assert sorted(x["stem"] for x in r["earth_plate"]) == sorted("戊己庚辛壬癸丁丙乙")
    first = next(x for x in r["earth_plate"] if x["stem"] == "戊")
    assert first["palace"] == r["ju"]  # 戊 luôn khởi ở cung số cục
    assert r["futou"]["ganzhi"][0] in "甲己"
    assert r["zhifu"]["star"] and len(r["palaces"]) == 9 and "heaven_plate" not in r["not_computed"]


def test_qimen_fail_closed():
    assert C.run({"system": "qimen"})["error"]["code"] == "TIME_REQUIRED"
    assert C.run({"system": "qimen", "time": "2026-11-22 23:10"})["error"]["code"] == "LATE_ZI_RULE_REQUIRED"
    assert C.run({"system": "qimen", "time": "2026-11-22 09:30", "profile": "YINPAN"})["error"]["code"] == "PROFILE_BLOCKED"
    for bad in (7, 11, "9", True):
        assert C.run({"system": "qimen", "time": "2026-11-22 09:30", "zhirun_min_days": bad})["error"]["code"] == "ZHIRUN_MIN_DAYS_INVALID"
    assert C.run({"system": "x"})["error"]["code"] == "SYSTEM_REQUIRED"


def test_taiyi_year_or_declared_accumulated_years():
    bad = C.run({"system": "taiyi"})
    assert bad["error"]["code"] == "YEAR_REQUIRED" and bad["ask_user"]
    # 24 năm một vòng, 3 năm một cung, bỏ cung 5; Kế thần khởi Dần đi nghịch (太乙金鏡式經)
    r1, r4, r24 = (C.run({"system": "taiyi", "accumulated_years": n}) for n in (1, 4, 24))
    assert (r1["taiyi"]["palace"], r1["year_in_palace"], r1["jishen"]) == (1, 1, "寅")
    assert r4["taiyi"]["palace"] == 2 and r24["taiyi"]["palace"] == 9 and r24["year_in_palace"] == 3
    assert C.run({"system": "taiyi", "accumulated_years": 2})["jishen"] == "丑"
    assert C.run({"system": "taiyi", "year": "2026"})["error"]["code"] == "YEAR_INVALID"


def test_qizheng_fail_closed_and_cli():
    r = C.run({"system": "qizheng"})
    assert not r["ok"] and r["error"]["code"] == "TIME_REQUIRED" and r["ask_user"]
    r = C.run({"system": "qizheng", "time": "2026-11-22 09:30"})
    assert r["ok"] and r["luoji_profile"] == "TANG_SONG_MING" and any("(mặc định)" in w for w in r["warnings"])
    assert C.run({"system": "qizheng", "time": "2026-11-22 09:30", "luoji_profile": "X"})["error"]["code"] == "LUOJI_PROFILE_INVALID"
    r = C.run({"system": "qizheng", "time": "1970-05-01 10:00", "luoji_profile": "QING_SHIXIAN"})
    assert r["error"]["code"] == "UTC_OFFSET_REQUIRED"
    p = subprocess.run([sys.executable, "-B", str(SCRIPTS / "tam_thuc_cli.py"), "--input", "-"], text=True,
                       capture_output=True, input=json.dumps({"system": "qimen", "time": "2026-11-22 09:30"}))
    assert p.returncode == 0 and json.loads(p.stdout)["ju"] == 8
