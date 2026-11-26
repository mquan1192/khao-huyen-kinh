"""Thất Chính Tứ Dư: vị trí so với pyswisseph (fixture sinh sẵn), 28 tú, 十二次, quy ước 羅計."""
from __future__ import annotations

import json
import sys
from datetime import datetime, timezone
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import khk_qizheng as Z  # noqa: E402
import tam_thuc_cli as C  # noqa: E402

REF = json.loads((HERE / "data" / "swisseph_reference.json").read_text(encoding="utf-8"))
# Sai số tối đa cho phép (giây cung). Đo được: Mặt Trời 0,8", Trăng 15", hành tinh ≤ 1,6", giao điểm 19", viễn điểm 434".
TOL = {"SUN": 3, "MOON": 30, "MERCURY": 5, "VENUS": 5, "MARS": 5, "JUPITER": 5, "SATURN": 5, "ASC_NODE": 30, "APOGEE": 480}


def _utc(s: str) -> datetime:
    return datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)


def _err(a: float, b: float) -> float:
    return abs((a - b + 180) % 360 - 180) * 3600


@pytest.mark.parametrize("row", REF["rows"], ids=lambda r: r["utc"])
def test_positions_match_swisseph(row):
    t = _utc(row["utc"])
    lon = Z.body_longitudes(t)
    got = {**lon, "ASC_NODE": Z.mean_node(t), "APOGEE": Z.mean_apogee(t)}
    for k, tol in TOL.items():
        assert _err(got[k], row[k]) <= tol, (k, got[k], row[k])
    spd = Z.body_speeds(t)
    for k, v in row["speed"].items():
        if abs(v) > 0.02:  # bỏ qua lúc gần đứng (留)
            assert (spd[k] < 0) == (v < 0), k


def test_mansions_cover_circle_and_known_widths():
    jx = Z.juxing_of_year(2026.9)
    order = sorted(jx, key=jx.get)
    widths = {n: Z.mansion(jx[n] + 1e-6, jx)["width"] for n in order}
    assert len(widths) == 28 and abs(sum(widths.values()) - 360) < 0.2
    assert widths["井"] > 25 and widths["鬼"] < 6  # tú Tỉnh rộng, tú Quỷ hẹp như sách cổ ghi
    assert order.index("參") < order.index("觜")  # đảo thứ tự 觜參 với 距星 Minh–Thanh
    assert Z.mansion(jx["角"] + 0.5, jx)["xiu"] == "角"


def test_ci_mapping():
    assert Z.ci_of(270.0)["ci"] == "星紀" and Z.ci_of(270.0)["branch"] == "丑"
    assert Z.ci_of(0.5)["ci"] == "降婁" and Z.ci_of(269.9)["ci"] == "析木"
    assert Z.ci_of(120.0)["branch"] == "午"


def test_luoji_profiles_are_swapped():
    t = datetime(2026, 11, 22, 2, 30, tzinfo=timezone.utc)
    a = {b["han"]: b["longitude"] for b in Z.chart(t, "TANG_SONG_MING")["bodies"]}
    b = {b["han"]: b["longitude"] for b in Z.chart(t, "QING_SHIXIAN")["bodies"]}
    assert a["羅睺"] == b["計都"] and a["計都"] == b["羅睺"] and abs((a["羅睺"] - a["計都"]) % 360 - 180) < 1e-6


def test_cli_chart_2026():
    r = C.run({"system": "qizheng", "time": "2026-11-22 09:30", "luoji_profile": "TANG_SONG_MING"})
    assert r["ok"] and len(r["bodies"]) == 10 and r["not_computed"]["ziqi"].startswith("BLOCKED")
    sun = r["bodies"][0]
    assert sun["han"] == "太陽" and sun["ci"]["ci"] == "大火" and sun["mansion"]["xiu"] == "氐"
    saturn = next(b for b in r["bodies"] if b["key"] == "SATURN")
    assert saturn["retrograde"] is True
    assert r["boundaries"]["predictive_claim"] is False


def test_out_of_range():
    assert C.run({"system": "qizheng", "time": "1919-05-01 10:00", "utc_offset": 7,
                  "luoji_profile": "QING_SHIXIAN"})["error"]["code"] == "DATE_OUT_OF_RANGE"


def test_generated_tables_match_provenance():
    import hashlib
    import re
    text = (Z.DATA / "PROVENANCE.md").read_text(encoding="utf-8")
    for name in ("qizheng_daily_lon.csv.gz", "juxing_lon.csv"):
        sha = re.search(rf"- {re.escape(name)}: ([0-9a-f]{{64}})", text).group(1)
        assert hashlib.sha256((Z.DATA / name).read_bytes()).hexdigest() == sha


# ---- Cung theo độ tú của sách (元史 卷五十四 黃道十二次宿度; 張果星宗, 星學大成, 星命總括 chép tròn độ) ----

def test_cung_sach_boundaries_are_equal_parts_of_the_1281_equator():
    """Sách chia đều mười hai thứ trên xích đạo: đổi mười hai ranh về xích kinh năm 1281 phải cách nhau 30° ± 0,25°."""
    import math
    eps = math.radians(23.5350)  # độ nghiêng hoàng đạo năm 1281
    ra = [math.degrees(math.atan2(math.sin(math.radians(l)) * math.cos(eps), math.cos(math.radians(l)))) % 360
          for _, _, _, l in Z.CUNG_SACH]
    base = [(a - 30 * k) % 360 for k, a in enumerate(ra)]
    mean = sum(base) / 12
    assert 273.5 < mean < 274.5 and all(abs(b - mean) < 0.25 for b in base)
    assert [b for b, *_ in Z.CUNG_SACH] == list("丑子亥戌酉申未午巳辰卯寅")


def test_cung_sach_in_the_books_own_epoch():
    y = Z.CUNG_SACH_EPOCH
    for (b, x, d, lon), (b2, *_rest) in zip(Z.CUNG_SACH, Z.CUNG_SACH[1:] + Z.CUNG_SACH[:1]):
        at = Z.cung_sach(lon + 0.01, y)
        assert (at["branch"], at["from_xiu"], at["from_degree_co"], at["near_boundary"]) == (b, x, d, True)
        assert Z.cung_sach(lon - 0.01, y)["branch"] != b
        assert Z.cung_sach(lon + 15, y) == {**at, "degree_in": 15.0, "near_boundary": False}
    # 星命總括: 「軫十度過辰至角初度始為得辰上九度」: từ ranh cung Thìn (Chẩn 10) tới đầu tú Giác là chín độ.
    zhen_width = 18.75  # 元史 卷五十四 黃道宿度: 軫十八{{*|七十五}}
    jiao0 = Z.CUNG_SACH[9][3] + (zhen_width - 10.0797) * 360 / 365.25
    r = Z.cung_sach(jiao0, y)
    assert r["branch"] == "辰" and round(r["degree_in"] * 365.25 / 360) == 9


def test_cung_sach_drifts_with_precession():
    """Ranh gắn với sao: tới năm 2000 trôi khoảng 10°, nên Mặt Trời ở Đông chí (270°) nằm cung Dần theo sách."""
    shift = Z._precession_deg(2000.0) - Z._precession_deg(Z.CUNG_SACH_EPOCH)
    assert 9.9 < shift < 10.15
    assert Z.cung_sach(270.0, 2000.0)["branch"] == "寅" and Z.ci_of(270.0)["branch"] == "丑"
    assert Z.cung_sach(273.856 + shift + 0.5, 2000.0)["branch"] == "丑"
    # Sao Giác (α Vir) năm 2000 ở kinh độ 203,84°: thuộc cung Thìn (壽星), như sách xếp Giác vào cung Thìn.
    assert Z.cung_sach(Z.juxing_of_year(2000.0)["角"], 2000.0)["branch"] == "辰"


def test_cli_chart_has_cung_sach():
    r = C.run({"system": "qizheng", "time": "2026-11-22 09:30", "luoji_profile": "TANG_SONG_MING"})
    sun = r["bodies"][0]
    assert sun["cung_sach"]["branch"] == "卯" and sun["cung_sach"]["basis"].startswith("SIDEREAL")
    assert r["frame"]["cung_sach_profile"].startswith("SIDEREAL") and any(w.startswith("CUNG_SACH") for w in r["warnings"])
    assert all("cung_sach" in b for b in r["bodies"])
