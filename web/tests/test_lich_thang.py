"""Test lịch vạn niên (lịch tháng): âm dương lịch, can chi, tiết khí, trực, thần hoàng đạo, API và trang web."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import khk_api as A  # noqa: E402
import lich_thang as L  # noqa: E402
import xem_ngay as X  # noqa: E402
from test_server import _start, jreq  # noqa: E402

RUN = lambda k, p: A.run_mon(k, p)  # noqa: E731
CHI = "子丑寅卯辰巳午未申酉戌亥"


def month(y: int, m: int) -> dict:
    return L.build({"year": y, "month": m}, RUN)


def day(r: dict, iso: str) -> dict:
    return next(d for d in r["days"] if d["date"] == iso)


@pytest.fixture(scope="module")
def nov():
    return month(2026, 11)


def test_month_has_every_day_in_order(nov):
    assert nov["ok"] and nov["schema"] == L.SCHEMA and nov["range"] == ["2026-11-01", "2026-11-30"]
    assert [d["date"] for d in nov["days"]] == [f"2026-11-{i:02d}" for i in range(1, 31)]
    assert nov["days"][0]["weekday"] == 7  # 1/11/2026 là Chủ nhật
    assert [(m["month"], m["from"]) for m in nov["lunar_months"]] == [(9, "2026-11-01"), (10, "2026-11-09")]
    assert [(t["han"], t["date"], t["time"], t["is_jie"]) for t in nov["terms"]] == \
        [("立冬", "2026-11-07", "16:52", True), ("小雪", "2026-11-22", "14:23", False)]
    assert nov["boundaries"]["predictive_claim"] is False and nov["boundaries"]["personal_data"] is False


def test_one_day_by_hand(nov):
    """25/11/2026: 17 tháng 10 Bính Ngọ, ngày Quý Mão, tháng Kỷ Hợi (sau Lập Đông), trực Định (亥 kiến, đếm tới 卯)."""
    d = day(nov, "2026-11-25")
    assert d["weekday"] == 3
    assert (d["lunar"]["day"], d["lunar"]["month"], d["lunar"]["is_leap"], d["lunar"]["year_vi"]) == (17, 10, False, "Bính Ngọ")
    assert [d["ganzhi"][k]["han"] for k in ("day", "month", "year")] == ["癸卯", "己亥", "丙午"]
    assert d["ganzhi"]["day"]["vi"] == "Quý Mão"
    assert d["nap_am"]["han"] == "金箔金" and d["nap_am"]["element"] == "Kim"
    assert d["truc"] == {"han": "定", "vi": "Định"}
    # Tháng Hợi: Thanh Long khởi ở Ngọ; đếm thuận tới Mão là thần thứ 10, Nguyên (Huyền) Vũ, hắc đạo.
    assert d["than"] == {"han": "元武", "vi": "Huyền Vũ", "hoang_dao": False}
    assert d["xung"] == {"branch": "酉", "vi": "Dậu"}
    assert d["term"] is None and d["alt"] is None
    assert d["tiet"]["current"] == {"han": "小雪", "vi": "Tiểu Tuyết", "since": "2026-11-22"}
    assert d["tiet"]["next"] == {"han": "大雪", "vi": "Đại Tuyết", "at": "2026-12-07"}
    assert [g["branch"] for g in nov["hoang_dao"]["卯"]] == ["子", "寅", "卯", "午", "未", "酉"]
    assert {"han": "三合", "vi": "Tam hợp"} in d["factors"]
    assert not any(f["han"].endswith("日") and f["han"][0] in L.TRUC + L.STEMS + CHI and len(f["han"]) == 2 for f in d["factors"])


def test_day_god_follows_the_quoted_rule():
    """其法則寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰 月起日則建寅之月子日為青龍丑日為明堂
    日起時則子日申時起青龍酉時為明堂 (Hiệp Kỷ quyển 7)."""
    assert "建寅之月子日為青龍丑日為明堂" in L.SOURCE["rule"] and "子日申時起青龍酉時為明堂" in L.SOURCE["rule"]
    assert L.day_god("寅", "子") == "青龍" and L.day_god("寅", "丑") == "明堂"
    assert X.hour_gods("子")["申"] == "青龍" and X.hour_gods("子")["酉"] == "明堂"
    for months, start in (("寅申", "子"), ("卯酉", "寅"), ("辰戌", "辰"), ("巳亥", "午"), ("子午", "申"), ("丑未", "戌")):
        for m in months:
            assert L.day_god(m, start) == "青龍"
            # thuận 12 chi: 一青龍二明堂三天刑四朱雀五金匱六天德七白虎八玉堂九天牢十元武十一司命十二勾陳
            seq = [L.day_god(m, CHI[(CHI.index(start) + i) % 12]) for i in range(12)]
            assert seq == ["青龍", "明堂", "天刑", "朱雀", "金匱", "寶光", "白虎", "玉堂", "天牢", "元武", "司命", "勾陳"]
    assert sum(g in X.HOANG_DAO_GOOD for g in X.HOANG_DAO_SEQ) == 6


def test_truc_formula():
    """從月建上起建 … 如正月建寅則寅日起建順行十二辰 (Hiệp Kỷ quyển 4)."""
    assert L.truc_of("寅", "寅") == "建" and L.truc_of("寅", "卯") == "除" and L.truc_of("寅", "丑") == "閉"
    assert [L.truc_of("亥", b) for b in "亥子丑寅卯"] == list("建除滿平定")


@pytest.mark.parametrize("ym", [(2026, 3), (2026, 11), (2027, 2), (1985, 6), (2060, 12)])
def test_engine_truc_matches_formula_and_one_per_day(ym):
    """Trực do engine Trạch Nhật an phải đúng phép đếm từ nguyệt kiến, mỗi ngày đúng một trực."""
    for d in month(*ym)["days"]:
        assert d["truc"]["han"] == L.truc_of(d["month_branch"], d["ganzhi"]["day"]["han"][1]), d["date"]
        assert d["than"]["han"] == L.day_god(d["month_branch"], d["ganzhi"]["day"]["han"][1])
        assert d["than"]["hoang_dao"] == (d["than"]["han"] in X.HOANG_DAO_GOOD)


def test_day_factors_do_not_depend_on_the_action():
    """lich_thang gọi engine với một việc bất kỳ: thần sát của ngày phải như nhau dù việc gì."""
    out = []
    for action in (L.ANY_ACTION, "嫁娶", "安葬"):
        tn = RUN("trach-nhat", {"action": action, "start_date": "2026-05-01", "end_date": "2026-05-31", "people": [],
                                "top_n": 400, "include_rejected_rows": True})
        rows = tn["strict_candidates"] + tn["review_required"] + tn.get("rejected_rows", [])
        out.append({r["date"]: (r["day_ganzhi"], r["lunar"], r["solar_month"], r["active_factors"]) for r in rows})
    assert len(out[0]) == 31 and out[0] == out[1] == out[2]


def test_jie_day_after_noon_gives_both_conventions():
    """Kinh Trập 5/3/2026 lúc 20:58: lúc 12:00 còn tháng Dần (ngày Mậu Dần là trực Kiến); lịch tính cả ngày theo tháng
    Mão ghi trực Bế, lặp lại trực của hôm trước (每月交節則疊兩值日)."""
    r = month(2026, 3)
    d = day(r, "2026-03-05")
    assert d["term"] == {"han": "驚蟄", "vi": "Kinh Trập", "time": "20:58", "is_jie": True}
    assert d["month_branch"] == "寅" and d["ganzhi"]["month"]["han"] == "庚寅" and d["truc"]["han"] == "建"
    assert d["alt"]["month_branch"] == "卯" and d["alt"]["truc"] == {"han": "閉", "vi": "Bế"}
    assert d["alt"]["than"]["han"] == "青龍" and d["alt"]["than"]["hoang_dao"] is True
    assert day(r, "2026-03-04")["truc"]["han"] == "閉" and day(r, "2026-03-06")["truc"]["han"] == "建"
    assert all(x["alt"] is None for x in r["days"] if x["date"] != "2026-03-05")


def test_jie_day_before_noon_and_tet():
    """Lập Xuân 4/2/2026 lúc 03:02 (trước 12:00): cả ngày đã là tháng Canh Dần, không có cách tính thứ hai.
    Tết Đinh Mùi 6/2/2027; hai ngày 4, 5/2/2027 đã qua Lập Xuân (can chi năm Đinh Mùi) nhưng âm lịch còn năm Bính Ngọ."""
    feb = month(2026, 2)
    d = day(feb, "2026-02-04")
    assert d["term"]["han"] == "立春" and d["term"]["time"] == "03:02" and d["alt"] is None
    assert d["ganzhi"]["month"]["han"] == "庚寅" and d["ganzhi"]["year"]["han"] == "丙午"
    assert day(feb, "2026-02-03")["ganzhi"]["year"]["han"] == "乙巳"
    r = month(2027, 2)
    tet = day(r, "2027-02-06")
    assert (tet["lunar"]["day"], tet["lunar"]["month"], tet["lunar"]["year"], tet["lunar"]["year_vi"]) == (1, 1, 2027, "Đinh Mùi")
    eve = day(r, "2027-02-05")
    assert (eve["lunar"]["day"], eve["lunar"]["month"], eve["lunar"]["year_vi"]) == (29, 12, "Bính Ngọ")
    assert eve["ganzhi"]["year"]["vi"] == "Đinh Mùi"
    assert [m["year_vi"] for m in r["lunar_months"]] == ["Bính Ngọ", "Đinh Mùi"]


def test_folk_days_and_leap_month(nov):
    assert [f["code"] for f in day(nov, "2026-11-11")["folk"]] == ["TAM_NUONG"]   # mùng 3 tháng 10
    assert [f["code"] for f in day(nov, "2026-11-13")["folk"]] == ["NGUYET_KY"]   # mùng 5 tháng 10
    assert day(nov, "2026-11-12")["folk"] == []
    # Năm Ất Tỵ 2025 nhuận tháng 6: 25/7/2025 là mùng 1 tháng 6 nhuận.
    r = month(2025, 7)
    d = day(r, "2025-07-25")
    assert (d["lunar"]["day"], d["lunar"]["month"], d["lunar"]["is_leap"]) == (1, 6, True)
    assert [(m["month"], m["is_leap"]) for m in r["lunar_months"]] == [(6, False), (6, True)]


def test_before_1968_uses_utc8_calendar_with_warning():
    r = month(1950, 2)
    assert any(w.startswith("LUNAR_PRE1968_UTC8") for w in r["warnings"])
    tet = day(r, "1950-02-17")  # Tết Canh Dần 17/2/1950
    assert (tet["lunar"]["day"], tet["lunar"]["month"], tet["lunar"]["year_vi"]) == (1, 1, "Canh Dần")
    assert not month(1968, 3)["warnings"]


@pytest.mark.parametrize("payload", [None, [], {}, {"year": 2026}, {"year": 1900, "month": 1}, {"year": 2101, "month": 1},
                                     {"year": 2026, "month": 0}, {"year": 2026, "month": 13}, {"year": "2026", "month": 1},
                                     {"year": True, "month": 1}, {"year": 2026.0, "month": 1}])
def test_rejects_bad_input(payload):
    with pytest.raises(A.ApiError) as e:
        L.build(payload, RUN)
    assert e.value.status in (400, 422)


def test_api_needs_token_and_runs():
    srv, url = _start({"KHK_TOKEN": "246810"})
    try:
        body = {"year": 2027, "month": 2}
        assert jreq(f"{url}/api/lich-thang", body)[0] == 401
        s, _, d = jreq(f"{url}/api/lich-thang", body, headers={"Authorization": "Bearer 246810"})
        assert s == 200 and d["schema"] == L.SCHEMA and len(d["days"]) == 28
        s, _, d = jreq(f"{url}/api/lich-thang", {"year": 2027}, headers={"Authorization": "Bearer 246810"})
        assert s == 422 and d["error"]["code"] == "MONTH_INVALID"
    finally:
        srv.shutdown()
        srv.server_close()


def test_page_is_wired_without_inline_code():
    static = WEB / "static"
    html = (static / "index.html").read_text(encoding="utf-8")
    app = (static / "app.js").read_text(encoding="utf-8")
    js = (static / "lich.js").read_text(encoding="utf-8")
    assert html.index('src="lich.js"') < html.index('src="app.js"') and 'href="#lich-van-nien"' in html
    assert 'key === "lich-van-nien"' in app and 'href: "#lich-van-nien"' in app
    assert "function showLich()" in js and '"api/lich-thang"' in js
    assert "innerHTML" not in js and "style=" not in js and ".style." not in js
    css = (static / "style.css").read_text(encoding="utf-8")
    assert ".lv-grid" in css and ".lv-day" in css


def test_cross_check_lunar_python():
    """Đối chiếu một năm với lunar-python nếu máy có cài (chỉ để kiểm, không phải phụ thuộc).
    Ngày giao tiết sau 12:00 so bằng cách tính "alt" (cả ngày theo tháng mới), là quy ước của thư viện đó."""
    lp = pytest.importorskip("lunar_python")
    t2s = str.maketrans("滿執開閉龍匱寶陳", "满执开闭龙匮宝陈")
    alias = {"元武": "玄武", "寶光": "天德"}
    for m in range(1, 13):
        for d in month(2026, m)["days"]:
            y, mo, dd = map(int, d["date"].split("-"))
            ln = lp.Solar.fromYmd(y, mo, dd).getLunar()
            a = d["alt"] or d
            assert d["ganzhi"]["day"]["han"] == ln.getDayInGanZhi(), d["date"]
            assert a["truc"]["han"].translate(t2s) == ln.getZhiXing(), d["date"]
            assert alias.get(a["than"]["han"], a["than"]["han"]).translate(t2s) == ln.getDayTianShen(), d["date"]
            assert d["xung"]["branch"] == ln.getDayChong(), d["date"]
            # Năm 2026 âm lịch Việt Nam và Trung Quốc trùng nhau từng ngày.
            assert (d["lunar"]["month"] * (-1 if d["lunar"]["is_leap"] else 1), d["lunar"]["day"]) == (ln.getMonth(), ln.getDay())
