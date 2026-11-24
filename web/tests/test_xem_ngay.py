"""Test Chọn ngày dạng lịch: thang điểm, tục lệ Việt, đọc âm Hán Việt và API /api/xem-ngay."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import han_viet as V  # noqa: E402
import khk_api as A  # noqa: E402
import xem_ngay as X  # noqa: E402
from test_server import _start, jreq  # noqa: E402


@pytest.mark.parametrize("age, rem", [(19, 1), (37, 1), (21, 3), (33, 6), (60, 6), (17, 8), (35, 8)])
def test_kim_lau_hits(age, rem):
    assert X.kim_lau(age)["remainder"] == rem


@pytest.mark.parametrize("age", [18, 20, 22, 23, 27, 36, 38])
def test_kim_lau_clear(age):
    assert X.kim_lau(age) is None


@pytest.mark.parametrize("age, cung", [(10, 1), (20, 2), (30, 3), (40, 4), (50, 5), (60, 6), (70, 1), (80, 2), (37, 4), (35, 2), (9, None)])
def test_hoang_oc(age, cung):
    r = X.hoang_oc(age)
    assert (r["cung"] if r else None) == cung


def test_tam_tai():
    # Thân Tý Thìn phạm năm Dần Mão Thìn; Dần Ngọ Tuất phạm Thân Dậu Tuất.
    assert [X.tam_tai("子", y) for y in (2034, 2035, 2036, 2037)] == [True, True, True, False]
    assert [X.tam_tai("午", y) for y in (2028, 2029, 2030, 2031)] == [True, True, True, False]
    assert X.year_branch(2026) == "午" and X.year_branch(1990) == "午"


def test_scale_covers_0_to_10_and_score_rules():
    pts = sorted(p for s in X.SCALE for p in range(s["min"], s["max"] + 1))
    assert pts == list(range(11))
    base = {"decision": "STRICT_DATE_HOUR", "action_state": "YI", "yi_matched": ["a"], "person_conflicts": [], "person_supports": []}
    assert X.score(base) == 7
    assert X.score({**base, "yi_matched": ["a", "b", "c"]}) == 8
    assert X.score({**base, "person_supports": [{}], "yi_matched": ["a", "b", "c"]}) == 10
    assert X.score({**base, "decision": "REVIEW"}) == 5
    assert X.score({**base, "decision": "REVIEW", "action_state": "BOTH"}) == 4
    assert X.score({**base, "decision": "REVIEW", "action_state": "NEITHER"}) == 3
    assert X.score({**base, "decision": "REVIEW", "person_conflicts": [{}]}) == 2
    assert X.score({**base, "decision": "REJECT"}) == 1
    assert X.score({**base, "decision": "REJECT", "person_conflicts": [{}]}) == 0


def test_han_viet_reading():
    assert V.read("天徳合") == "Thiên Đức Hợp"
    assert V.read("成日") == "Trực Thành" and V.read("壬日") == "Ngày Nhâm"
    assert V.read("元武") == "Huyền Vũ" and V.read("天乙貴人") == "Thiên Ất Quý Nhân"
    assert V.read("丙寅") == "Bính Dần"


@pytest.fixture(scope="module")
def year_result():
    return X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-12-31",
                    "people": [{"name": "Anh", "birth_date": "1990-05-15"}, {"name": "Em", "birth_date": "1995-01-20"}]},
                   lambda k, p: A.run_mon(k, p))


def test_build_year(year_result):
    r = year_result
    assert r["ok"] and len(r["days"]) == 365 and sum(r["counts"].values()) == 365
    assert [d["date"] for d in r["days"]] == sorted(d["date"] for d in r["days"])
    # Sinh 20/01/1995 là trước Tết: năm âm Giáp Tuất 1994; trụ năm Bát Tự cũng Giáp Tuất (trước Lập Xuân).
    em = r["people"][1]
    assert em["lunar_birth_year"] == 1994 and em["year_ganzhi"] == "甲戌"
    for d in r["days"]:
        assert X.level(d["score"])["key"] == d["level"]
        if d["decision"].startswith("STRICT"):
            assert d["score"] >= 7 and not d["ji"]
    anh_2026 = next(t for t in r["tuc_viet"] if t["person"] == "Anh" and t["lunar_year"] == 2026)
    assert anh_2026["tuoi_mu"] == 37 and anh_2026["flags"][0]["code"] == "KIM_LAU"
    assert any("TUC_VIET_SEPARATE" in w for w in r["warnings"])


def test_build_rejects_bad_input():
    run = lambda k, p: A.run_mon(k, p)  # noqa: E731
    with pytest.raises(A.ApiError):
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2028-03-01"}, run)
    with pytest.raises(A.ApiError):
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-01-31", "people": [{"birth_date": "x"}]}, run)


def test_api_xem_ngay_needs_token_and_runs():
    srv, url = _start({"KHK_TOKEN": "246810"})
    try:
        body = {"action": "移徙", "start_date": "2027-03-01", "end_date": "2027-03-31",
                "people": [{"name": "A", "birth_date": "1990-05-15"}], "site": {"sitting_branch": "子"}}
        assert jreq(f"{url}/api/xem-ngay", body)[0] == 401
        s, _, d = jreq(f"{url}/api/xem-ngay", body, headers={"Authorization": "Bearer 246810"})
        assert s == 200 and d["schema"] == X.SCHEMA and d["site"]["facing_branch"] == "午" and not d["needs_site"]
        s, _, d = jreq(f"{url}/api/xem-ngay", {"action": "嫁娶"}, headers={"Authorization": "Bearer 246810"})
        assert s == 422 and d["error"]["code"] == "DATE_RANGE_REQUIRED"
    finally:
        srv.shutdown()
        srv.server_close()
