"""Test lịch một ngày cho thẻ Lịch của dashboard (GET /api/lich-ngay) và tệp dùng chung /assets/…"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import hashlib
import http.client
from datetime import date, datetime, timezone
from pathlib import Path
from urllib.parse import urlsplit

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import khk_api as A  # noqa: E402
import lich_ngay as LN  # noqa: E402
import server as S  # noqa: E402
from test_server import _start, jreq  # noqa: E402

STEMS = "甲乙丙丁戊己庚辛壬癸"


@pytest.fixture(scope="module")
def day():
    return LN.build(date(2026, 12, 11))


def test_one_day_by_hand(day):
    """11/12/2026: mùng 3 tháng 11 Bính Ngọ, ngày Kỷ Mùi, tháng Canh Tý; tháng 子 ngày 未 là trực Nguy, thần Câu Trần."""
    assert day["ok"] and day["schema"] == "KHK_LICH_NGAY_V1" and day["date"] == "2026-12-11" and day["weekday"] == 5
    assert day["lunar"] == {"day": 3, "month": 11, "is_leap": False, "year": 2026, "year_ganzhi": "丙午",
                            "year_vi": "Bính Ngọ"}
    assert {k: v["vi"] for k, v in day["ganzhi"].items()} == {"day": "Kỷ Mùi", "month": "Canh Tý", "year": "Bính Ngọ"}
    assert day["nap_am"]["vi"] == "Thiên Thượng Hỏa" and day["nap_am"]["element"] == "Hỏa"
    assert day["truc"]["vi"] == "Nguy" and day["truc"]["tot"] is True
    assert day["than"] == {"han": "勾陳", "vi": "Câu Trần", "hoang_dao": False}
    assert day["quality"] == {"key": "hac-dao", "vi": "Hắc đạo"} and "hắc đạo" in day["y_nghia"]
    # Can 己: Hỷ thần 艮 (甲己在艮), Tài thần 坎 (戊己正北), Phúc thần 離 (己南).
    assert {k: v["han"] for k, v in day["huong"].items()} == {"hy_than": "艮", "tai_than": "坎", "phuc_than": "離"}
    assert day["huong"]["tai_than"]["vi"] == "Bắc (Khảm)"
    assert day["ngay_mai"]["date"] == "2026-12-12" and day["ngay_mai"]["quality"]["key"] == "hoang-dao"
    assert day["ngay_mai"]["than"]["vi"] == "Thanh Long"
    assert day["hop"] == [] and "Cưới gả" in day["ky"] and "Chuyển nhà" in day["ky"]
    assert day["warnings"] == [] and day["boundaries"]["personal_data"] is False


def test_same_as_lich_thang(day):
    """Phần lịch lấy nguyên từ Lịch vạn niên: không có phép tính thứ hai."""
    import lich_thang as L
    m = L.build({"year": 2026, "month": 12}, lambda k, pl: A.run_mon(k, pl, "json"))
    row = next(x for x in m["days"] if x["date"] == "2026-12-11")
    for k in ("lunar", "ganzhi", "nap_am", "than", "folk", "alt"):
        assert day[k] == row[k], k
    assert {k: day["truc"][k] for k in ("han", "vi")} == row["truc"]


# Bảng theo can ngày, chép tay từ câu trích (Hiệp Kỷ 卷7 喜神; Ngọc Hạp Ký 喜神/財神/福神方位歌).
HY = {"甲": "艮", "己": "艮", "乙": "乾", "庚": "乾", "丙": "坤", "辛": "坤", "丁": "離", "壬": "離", "戊": "巽", "癸": "巽"}
TAI = {"甲": "艮", "乙": "艮", "丙": "坤", "丁": "坤", "戊": "坎", "己": "坎", "庚": "震", "辛": "震", "壬": "離", "癸": "離"}
PHUC = {"甲": "巽", "乙": "巽", "丙": "震", "丁": "震", "戊": "坎", "己": "離", "庚": "坤", "辛": "坤", "壬": "乾", "癸": "兌"}


@pytest.mark.parametrize("stem", list(STEMS))
def test_directions_follow_the_quoted_songs(stem):
    h = LN.huong(stem + "子")
    assert (h["hy_than"]["han"], h["tai_than"]["han"], h["phuc_than"]["han"]) == (HY[stem], TAI[stem], PHUC[stem])
    for v in h.values():
        assert v["vi"] == LN.HUONG_VI[v["han"]]


def test_direction_quotes_are_the_ones_used():
    src = LN.SOURCE_HUONG
    assert "甲巳日艮方" in src["hy_than"][0]["text"] and "戊癸遊來在巽間" in src["hy_than"][1]["text"]
    assert "庚辛正東" in src["tai_than"][0]["text"] and "壬在乾方癸在西" in src["phuc_than"][0]["text"]
    assert src["rule_type"] == {"hy_than": "TRADITIONAL_RULE", "tai_than": "FOLK_CUSTOM", "phuc_than": "FOLK_CUSTOM"}


def test_truc_meaning_and_grade_cover_all_twelve():
    assert set(LN.TRUC_NGHIA) == set("建除滿平定執破危成收開閉")
    # 考原: 除危定執成開為吉 建破平收滿閉為凶
    assert {k for k, (_, tot) in LN.TRUC_NGHIA.items() if tot} == set("除危定執成開")


def test_jie_day_after_noon_keeps_engine_and_gives_alt():
    """5/3/2026 tiết Kinh Trập sau 12:00: engine (12:00) còn tháng 寅, lịch in tính tháng 卯 (alt)."""
    d = LN.build(date(2026, 3, 5))
    assert (d["truc"]["vi"], d["than"]["vi"], d["quality"]["key"]) == ("Kiến", "Thiên Hình", "hac-dao")
    assert d["alt"]["month_branch"] == "卯" and d["alt"]["truc"]["vi"] == "Bế" and d["alt"]["than"]["vi"] == "Thanh Long"


def _fake_run(states: dict[str, str]):
    """Trạch Nhật giả cho các việc; riêng việc mà Lịch vạn niên dùng (出行) chạy thật."""
    def run(key, payload):
        if payload.get("action") == LN.L.ANY_ACTION:
            return A.run_mon(key, payload, "json")
        s = states.get(payload["action"], "NEITHER")
        if s == "FAIL":
            return {"ok": False, "error": {"code": "X", "message": "lỗi"}}
        row = {"date": "2026-02-10", "action_state": s}
        return {"ok": True, "strict_candidates": [], "review_required": [row], "rejected_rows": []}
    return run


def test_yi_ji_follow_engine_state_and_order():
    LN._yiji.clear()
    try:
        run = _fake_run({"安葬": "YI", "祭祀": "YI", "嫁娶": "JI", "移徙": "BOTH", "開市": "JI"})
        d = LN.build(date(2026, 2, 10), run)
        assert d["hop"] == ["Cúng tế", "An táng"]  # thứ tự VIEC, không theo thứ tự gọi
        assert d["ky"] == ["Cưới gả", "Khai trương"]  # BOTH (Chuyển nhà) không xếp bên nào
    finally:
        LN._yiji.clear()


def test_engine_failure_keeps_calendar_and_is_not_cached():
    LN._yiji.clear()
    try:
        cache = LN.Cache(_fake_run({"嫁娶": "FAIL"}))
        d = cache.get(date(2026, 2, 10))
        assert d["hop"] is None and d["ky"] is None and d["warnings"][0].startswith("YIJI_UNAVAILABLE")
        assert d["lunar"]["day"] == 23 and d["than"]["vi"]
        assert cache.values == {} and LN._yiji == {}
    finally:
        LN._yiji.clear()


def test_every_viec_is_an_engine_action():
    acts = A.trach_nhat_actions()
    assert all(h in acts for h, _ in LN.VIEC) and len({h for h, _ in LN.VIEC}) == len(LN.VIEC)


@pytest.mark.parametrize("now, left", [
    (datetime(2026, 12, 11, 16, 55, tzinfo=timezone.utc), 300),   # 23:55 giờ VN
    (datetime(2026, 12, 11, 16, 59, 30, tzinfo=timezone.utc), 30),
    (datetime(2026, 12, 11, 17, 0, tzinfo=timezone.utc), 86400),  # 00:00 giờ VN
])
def test_seconds_to_midnight(now, left):
    assert LN.seconds_to_midnight(now) == left
    assert LN.today_local(now) == (date(2026, 12, 12) if left == 86400 else date(2026, 12, 11))


@pytest.fixture(scope="module")
def secured():
    srv, url = _start({"KHK_TOKEN": "bi-mat", "KHK_BASE_PATH": "/khk", "KHK_CORS_ORIGINS": "https://nha.example"})
    yield url
    srv.shutdown()
    srv.server_close()


def _get(url: str, headers: dict[str, str] | None = None):
    u = urlsplit(url)
    c = http.client.HTTPConnection(u.hostname, u.port, timeout=60)
    c.request("GET", u.path + (f"?{u.query}" if u.query else ""), headers=headers or {})
    r = c.getresponse()
    body = r.read()
    c.close()
    return r.status, r.headers, body


def test_api_is_public_cacheable_with_etag(secured):
    s, h, d = jreq(f"{secured}/khk/api/lich-ngay")
    assert s == 200 and d["ok"] and d["date"] == LN.today_local().isoformat()
    assert h["Cache-Control"].startswith("public, max-age=") and 0 < int(h["Cache-Control"].rsplit("=", 1)[1]) <= 300
    assert jreq(f"{secured}/khk/api/mon")[0] == 401  # các API khác vẫn cần mã
    s2, h2, b2 = _get(f"{secured}/khk/api/lich-ngay", {"If-None-Match": h["ETag"]})
    assert s2 == 304 and b2 == b"" and h2["ETag"] == h["ETag"]


ASSETS = {
    "fonts/inter-core.woff2": "font/woff2", "fonts/inter-rest.woff2": "font/woff2",
    "fonts/InterVariable.woff2": "font/woff2", "fonts/OFL-Inter.txt": "text/plain; charset=utf-8",
    **{f"brand/{n}": "image/png" for n in ("favicon-180.png", "pwa-192.png", "pwa-512.png", "pwa-maskable-512.png",
                                           "qn-dock-96.png", "qn-dock-on-light-96.png")},
    "brand/qn-home.svg": "image/svg+xml", "brand/qn-home-on-light.svg": "image/svg+xml",
    "icons/bitwarden.svg": "image/svg+xml", "icons/chung-khoan.svg": "image/svg+xml",
    "icons/immich.svg": "image/svg+xml",
}


def test_asset_folder_holds_exactly_the_listed_files():
    root = S.STATIC / "assets"
    assert sorted(p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()) == sorted(ASSETS)
    assert "SIL Open Font License" in (root / "fonts" / "OFL-Inter.txt").read_text(encoding="utf-8")


@pytest.mark.parametrize("name", list(ASSETS))
def test_assets_are_public_long_cached_with_cors(secured, name):
    s, h, body = _get(f"{secured}/khk/assets/{name}?v=1", {"Origin": "https://nha.example"})
    assert s == 200 and h["Content-Type"] == ASSETS[name]
    assert body == (S.STATIC / "assets" / name).read_bytes()
    assert h["Cache-Control"] == "public, max-age=31536000, immutable"
    assert h.get_all("Access-Control-Allow-Origin") == ["*"]  # không lặp header khi origin cũng được phép
    assert h["ETag"] == '"' + hashlib.sha256(body).hexdigest()[:32] + '"' and h["X-Content-Type-Options"] == "nosniff"
    s2, h2, b2 = _get(f"{secured}/khk/assets/{name}", {"If-None-Match": h["ETag"]})
    assert s2 == 304 and b2 == b"" and h2["Cache-Control"] == h["Cache-Control"]


@pytest.mark.parametrize("path", ["/khk/assets/fonts/../../server.py", "/khk/assets/%2e%2e/%2e%2e/server.py",
                                  "/khk/assets/fonts/khong-co.woff2", "/khk/assets/"])
def test_assets_404(secured, path):
    assert _get(f"{secured}{path}")[0] == 404


def test_other_static_files_keep_no_cache(secured):
    s, h, _ = _get(f"{secured}/khk/app.js", {"Origin": "https://nha.example"})
    assert s == 200 and h["Cache-Control"] == "no-cache"
    assert h.get_all("Access-Control-Allow-Origin") == ["https://nha.example"]
