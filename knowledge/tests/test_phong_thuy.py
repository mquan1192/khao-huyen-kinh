"""PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider knowledge"""
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "knowledge" / "tools"))
sys.path.insert(0, str(ROOT / "web"))
import phong_thuy as P  # noqa: E402


def test_data_valid():
    assert P.validate() == []


@pytest.mark.parametrize("deg,son,ke", [(0, "子", "癸"), (7.49, "子", "癸"), (7.5, "癸", "子"), (352.49, "壬", "子"),
                                       (180, "午", "丁"), (225, "坤", "申"), (-10, "壬", "子"), (720.0, "子", "癸")])
def test_son_at_borders(deg, son, ke):
    s = P.son_at(deg)
    assert s["han"] == son and P.son_at(deg)["ke"]["han"] == ke


def test_toa_huong_is_opposite():
    r = P.toa_huong(172)
    assert r["goi"] == "Tọa Nhâm hướng Bính"
    for d in range(0, 360, 5):
        r = P.toa_huong(d)
        assert (r["toa"]["tam"] - r["huong"]["tam"]) % 360 == 180


def test_que_matches_bat_trach_directions():
    import bat_trach as B  # mô-đun Bát Trạch đang chạy trên web
    for s in P.load_son():
        assert B.DIRECTION_VI[s["que"]] == s["phuong"], s["han"]


@pytest.mark.parametrize("year,yuan,van,span", [(1864, "上元", 1, (1864, 1883)), (1884, "上元", 2, (1884, 1903)),
                                               (2004, "下元", 8, (2004, 2023)), (2024, "下元", 9, (2024, 2043)),
                                               (2043, "下元", 9, (2024, 2043)), (2044, "上元", 1, (2044, 2063))])
def test_van(year, yuan, van, span):
    r = P.van_of(year)
    assert r["nguyen"]["han"] == yuan and r["van"]["so"] == van and (r["van"]["tu"], r["van"]["den"]) == span


def test_yuan_matches_bat_trach():
    import bat_trach as B
    for y in range(1504, 2100, 7):
        assert P.van_of(y)["nguyen"]["tu"] == B.yuan_of(y)[1]


def test_inference_is_labeled():
    assert any("Suy luận" in x for x in P.van_of(2026)["ghi_chu"])
    assert any("Suy luận" in x for x in P.toa_huong(10)["ghi_chu"])


@pytest.mark.parametrize("bad,code", [("10", "DEGREE_INVALID"), (float("nan"), "DEGREE_INVALID"), (True, "DEGREE_INVALID")])
def test_bad_degree(bad, code):
    with pytest.raises(P.PhongThuyError) as e:
        P.son_at(bad)
    assert e.value.code == code


def test_bad_year():
    with pytest.raises(P.PhongThuyError) as e:
        P.van_of(1400)
    assert e.value.code == "YEAR_OUT_OF_RANGE"
