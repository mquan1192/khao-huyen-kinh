"""Test thẻ "Hôm nay theo KHK": canh giờ, bộ nhớ đệm theo canh giờ, file tính sẵn và API công khai."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import json
from datetime import datetime
from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import hom_nay as H  # noqa: E402
from test_server import _start, jreq, req  # noqa: E402


@pytest.mark.parametrize("stamp, slot, start, end", [
    ("2026-11-23 23:30", ("2026-11-24", 0), "2026-11-23 23:00", "2026-11-24 01:00"),
    ("2026-11-24 00:30", ("2026-11-24", 0), "2026-11-23 23:00", "2026-11-24 01:00"),
    ("2026-11-24 01:00", ("2026-11-24", 1), "2026-11-24 01:00", "2026-11-24 03:00"),
    ("2026-11-24 14:59", ("2026-11-24", 7), "2026-11-24 13:00", "2026-11-24 15:00"),
    ("2026-11-24 22:59", ("2026-11-24", 11), "2026-11-24 21:00", "2026-11-24 23:00"),
    ("2026-12-31 23:10", ("2027-01-01", 0), "2026-12-31 23:00", "2027-01-01 01:00"),
])
def test_slot(stamp, slot, start, end):
    t = datetime.strptime(stamp, "%Y-%m-%d %H:%M")
    assert H.slot_of(t) == slot
    s, e = H.slot_window(t)
    assert (s.strftime("%Y-%m-%d %H:%M"), e.strftime("%Y-%m-%d %H:%M")) == (start, end)


@pytest.fixture(scope="module")
def sample():
    return H.build(datetime(2026, 11, 23, 14, 20))


def test_build_shape(sample):
    d = sample
    assert d["ok"] and d["schema"] == H.SCHEMA
    assert d["slot"] == {"date": "2026-11-23", "index": 7, "branch": "未", "branch_vi": "Mùi",
                         "start": "2026-11-23 13:00", "end": "2026-11-23 15:00"}
    assert d["ganzhi"]["year"]["vi"] == "Bính Ngọ"
    assert d["lunar"] == {"day": 15, "month": 10, "is_leap": False, "year": 2026, "year_ganzhi": "丙午", "year_vi": "Bính Ngọ"}
    assert d["solar_term"]["current"]["vi"] == "Tiểu Tuyết" and d["solar_term"]["next"]["vi"] == "Đại Tuyết"
    assert 0 <= d["solar_term"]["progress"] <= 1
    assert len(d["qimen"]["palaces"]) == 9
    mh = d["mai_hoa"]
    assert len(mh["main"]["bits"]) == 6 and 1 <= mh["moving_line"] <= 6
    # Quẻ biến chỉ khác quẻ chủ đúng ở hào động.
    diff = [i + 1 for i, (a, b) in enumerate(zip(mh["main"]["bits"], mh["changed"]["bits"])) if a != b]
    assert diff == [mh["moving_line"]]
    assert d["boundaries"]["personal_data"] is False and d["boundaries"]["predictive_claim"] is False


@pytest.mark.parametrize("iso, year_vi", [
    ("2028-01-26", "Mậu Thân"),   # mùng 1 Tết Mậu Thân, trước Lập Xuân: can chi năm vẫn Đinh Mùi
    ("2027-02-05", "Bính Ngọ"),   # sau Lập Xuân 2027, chưa tới Tết: can chi năm đã là Đinh Mùi
    ("2027-02-06", "Đinh Mùi"),   # mùng 1 Tết Đinh Mùi
])
def test_lunar_year_changes_at_tet(iso, year_vi):
    """KA-02: đầu trang dùng tên năm âm lịch (đổi ở Tết), không dùng can chi năm theo Lập Xuân."""
    assert H.lunar_of(iso)["year_vi"] == year_vi


def test_lunar_out_of_range_is_none():
    assert H.lunar_of("1900-01-01") is None


def test_cache_per_slot(monkeypatch, sample):
    calls = []
    monkeypatch.setattr(H, "build", lambda t=None: calls.append(t) or {**sample, "computed_at": t.strftime("%H:%M")})
    c = H.Cache()
    a = c.get(datetime(2026, 11, 23, 13, 5))
    b = c.get(datetime(2026, 11, 23, 14, 55))
    assert a is b and len(calls) == 1
    c.get(datetime(2026, 11, 23, 15, 0))
    assert len(calls) == 2


def test_cache_prefers_matching_file(tmp_path, monkeypatch, sample):
    f = tmp_path / "hom-nay.json"
    f.write_text(json.dumps({**sample, "computed_at": "tu-file"}, ensure_ascii=False), encoding="utf-8")
    built = []
    monkeypatch.setattr(H, "build", lambda t=None: built.append(t) or {**sample, "computed_at": "tinh-lai"})
    assert H.Cache(str(f)).get(datetime(2026, 11, 23, 14, 0))["computed_at"] == "tu-file"
    assert built == []
    # File cũ (khác canh giờ) hoặc hỏng thì tự tính lại.
    assert H.Cache(str(f)).get(datetime(2026, 11, 23, 16, 0))["computed_at"] == "tinh-lai"
    f.write_text("{hỏng", encoding="utf-8")
    assert H.Cache(str(f)).get(datetime(2026, 11, 23, 14, 0))["computed_at"] == "tinh-lai"


def test_cli_writes_file(tmp_path):
    out = tmp_path / "x.json"
    assert H.main(["--time", "2026-11-23 14:20", "--output", str(out)]) == 0
    d = json.loads(out.read_text(encoding="utf-8"))
    assert d["slot"]["index"] == 7 and not (tmp_path / "x.json.tmp").exists()


def test_api_public_even_with_token():
    srv, url = _start({"KHK_TOKEN": "bi-mat"})
    try:
        s, h, d = jreq(f"{url}/api/hom-nay")
        assert s == 200 and d["ok"] and d["schema"] == H.SCHEMA
        assert jreq(f"{url}/api/mon")[0] == 401  # các API khác vẫn cần mã
        s, h, body = req(f"{url}/hom-nay.html")
        assert s == 200 and b"hom-nay.js" in body and "default-src 'self'" in h["Content-Security-Policy"]
        for f in ("hom-nay.js", "hom-nay.css", "fx.js", "fx.css", "yinyang.svg", "am-duong.svg", "theme-boot.js", "fonts.css", "fonts/lexend-vietnamese.woff2", "fonts/notoserif-vietnamese.woff2"):
            assert req(f"{url}/{f}")[0] == 200, f
    finally:
        srv.shutdown()
        srv.server_close()


def test_static_has_no_inline_code():
    """CSP chặn script và style nội tuyến, nên HTML không được chứa chúng."""
    for name in ("index.html", "hom-nay.html"):
        html = (WEB / "static" / name).read_text(encoding="utf-8")
        assert " style=" not in html and "<style" not in html, name
        assert "<script>" not in html and " on" + "click=" not in html, name
