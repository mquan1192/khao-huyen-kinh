"""Phi tinh Huyền Không theo Thẩm Thị Huyền Không Học (tttkh): so phép tính với bảng lập sẵn của chính sách.

PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider knowledge/tests/test_huyen_khong.py
"""
import json
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "knowledge" / "tools"))
import phong_thuy as P  # noqa: E402

DATA = Path(__file__).resolve().parent / "data"
HA = json.loads((DATA / "huyen_khong_ha_quai.json").read_text(encoding="utf-8"))
THE = json.loads((DATA / "huyen_khong_the_quai.json").read_text(encoding="utf-8"))
S24 = "壬子癸丑艮寅甲卯乙辰巽巳丙午丁未坤申庚酉辛戌乾亥"
TAM = {s["han"]: s["tam"] for s in P.load_son()}


def huong_deg(son):
    return (TAM[son] + 180) % 360


def test_tables_complete():
    assert len(HA["dong"]) == 216 and len(THE["dong"]) == 216 and len(HA["dia_van"]) == 24
    assert {(r["van"], r["son"]) for r in HA["dong"]} == {(v, s) for v in range(1, 10) for s in S24}
    assert {(r["van"], r["son"]) for r in THE["dong"]} == {(v, s) for v in range(1, 10) for s in S24}


@pytest.mark.parametrize("row", HA["dong"], ids=lambda r: f"{r['van']}{r['son']}")
def test_ha_quai_matches_book_table(row):
    """Quyển 4, 下卦圖: số tới sơn, tới hướng và lời phạm khớp cả 216 dòng; chữ thuận nghịch khớp trừ 3 dòng chép sai."""
    b = P._ban(row["van"], row["son"], False)
    assert b["huong"] == row["huong"]
    assert (b["son_tinh"]["den"], b["huong_tinh"]["den"]) == (row["son_den"], row["huong_den"])
    assert P.PHAM.get(b["pham"], "") == row["pham"]
    di = (b["son_tinh"]["di"], b["huong_tinh"]["di"])
    if row["loi_chep"]:
        assert di != (row["son_di"], row["huong_di"])
    else:
        assert di == (row["son_di"], row["huong_di"])


def test_loi_chep_ha_quai_is_three():
    assert sorted((r["van"], r["son"]) for r in HA["dong"] if r["loi_chep"]) == [(1, "酉"), (4, "卯"), (6, "巽")]


@pytest.mark.parametrize("row", THE["dong"], ids=lambda r: f"{r['van']}{r['son']}")
def test_the_quai_matches_book_table(row):
    """Quyển 5, 起星圖 216 cục: số vào giữa và chiều đi khi dùng sao thế. 4 nửa bàn chép số sai, tên sao thế vẫn khớp."""
    b = P._ban(row["van"], row["son"], True)
    assert b["huong"] == row["huong"]
    for name in ("son_tinh", "huong_tinh"):
        x, got = row[name], b[name]
        assert got["den"] == x["den"]
        if x["loi_chep"]:
            assert got["vao"] != x["vao"] and got["vao"] == x["sao_the"]
            continue
        assert got["vao"] == x["vao"]
        if x["di"]:
            assert got["di"] == x["di"]


def test_dia_van_from_nhap_tu():
    """Quyển 4: thời hạn (地運) của 24 sơn = số năm tới lúc hướng tinh nhập tù, như nhau ở mọi vận."""
    for son, years in HA["dia_van"].items():
        got = {P._ban(v, son, False)["nhap_tu"]["sau"] for v in range(1, 10) if P._ban(v, son, False)["nhap_tu"]}
        assert got == {years}, son


def test_phuc_ngam_list():
    """Quyển 2, 論反吟伏吟: ngũ vào giữa đi thuận cho đúng 12 sơn hướng mà sách kể (vận 1–4, 6–9)."""
    book = {1: "壬丙", 9: "壬丙", 2: "艮坤寅申", 8: "艮坤寅申", 3: "甲庚", 7: "甲庚", 4: "巽乾巳亥", 6: "巽乾巳亥"}
    for v in (1, 2, 3, 4, 6, 7, 8, 9):
        hit = {s for s in S24 if P._ban(v, s, False)["phuc_ngam"]}
        assert hit == set(book[v]), v
    assert not any(P._ban(5, s, False)["phuc_ngam"] for s in S24)
    assert {s for s in S24 if P._ban(5, s, False)["phan_ngam"]} == set("艮坤寅申")


@pytest.mark.parametrize("van,son,want", [
    # 章仲山宅斷 (quyển 3), lời án: 雙一到向; 向首一九; 二運雙二到向, 中宮是九二; 雙二到山.
    (1, "癸", {"huong": (1, 1)}), (1, "亥", {"huong_van": 9, "huong_huong": 1}),
    (2, "辛", {"huong": (2, 2), "giua": (4, 9)}), (2, "乙", {"son": (2, 2)})])
def test_zhang_cases(van, son, want):
    b = P._ban(van, son, False)
    s, h, n, hn = b["son_tinh"]["ban"], b["huong_tinh"]["ban"], b["cung_son"], b["cung_huong"]
    if "huong" in want:
        assert (s[hn], h[hn]) == want["huong"]
    if "son" in want:
        assert (s[n], h[n]) == want["son"]
    if "giua" in want:
        assert (b["son_tinh"]["vao"], b["huong_tinh"]["vao"]) == want["giua"]
    if "huong_van" in want:
        assert b["van_ban"][hn] == want["huong_van"] and h[hn] == want["huong_huong"]


def test_the_quai_examples_from_book():
    # 論起星: 六運壬山丙向兼亥巳, hướng tới 1, 1 là 壬, 壬 thế 巨 nên 2 vào giữa; sơn vẫn 2.
    b = P._ban(6, "壬", True)
    assert (b["huong_tinh"]["den"], b["huong_tinh"]["vao"], b["son_tinh"]["vao"]) == (1, 2, 2)
    # 宁波府基 八運 癸丁兼丑未: hướng tới 3, 3 là 乙, 乙 thế 巨 âm đi nghịch, 2 vào giữa.
    b = P._ban(8, "癸", True)
    assert (b["huong_tinh"]["den"], b["huong_tinh"]["vao"], b["huong_tinh"]["di"]) == (3, 2, "nghich")


def test_phi_tinh_api_shape():
    r = P.phi_tinh({"huong": 180, "nam": 2015})
    assert r["toa_huong"]["goi"] == "Tọa Tý hướng Ngọ" and r["van"]["so"] == 8 and r["pham"] == "ha_thuy"
    assert [c["cung"] for c in r["cung"]] == list(P.LUO_PATH)
    mid = r["cung"][0]
    assert (mid["van"], mid["son"], mid["huong"]) == (8, 4, 3)
    assert {c["la"] for c in r["cung"]} == {"son", "huong", None}
    assert r["nhap_tu"] == {"van": 3, "sau": 80, "nam": 2084}
    assert any("Thẩm Thị Huyền Không Học" in x and "một sách" in x for x in r["ghi_chu"])
    assert not r["kiem"]["dung_the"] and r["the_quai"] is None
    # Không có điểm số.
    assert "diem" not in json.dumps(r) and "score" not in json.dumps(r)


def test_phi_tinh_kiem_uses_the_quai():
    # Hướng 180 + 4 độ: lệch 4 độ sang Đinh (cùng quái, cùng âm) → dùng sao thế, kiêm được.
    r = P.phi_tinh({"huong": 184, "van": 3})
    assert r["kiem"]["dung_the"] and r["kiem"]["loai"] == "kiem_duoc"
    assert r["the_quai"]["son_tinh"]["vao"] == 7 and r["the_quai"]["son_tinh"]["doi"]  # 3運子山: 8 là 艮, 艮 thế 破 (7)
    assert r["pham"] == "dao_son_dao_huong"  # sách: 三運子山午向兼, 此局用替，到山到向
    # Lệch 2 độ: chưa dùng sao thế.
    assert not P.phi_tinh({"huong": 182, "van": 3})["kiem"]["dung_the"]
    # Ngọ lệch sang Bính (khác âm dương) → sai âm dương, sách dặn tránh.
    r = P.phi_tinh({"huong": 176, "van": 3})
    assert r["kiem"]["loai"] == "sai_am_duong" and any(c["id"] == "kiem_sai" for c in r["cach"])
    # Bính lệch sang Tỵ → ra khỏi quái.
    assert P.phi_tinh({"huong": 165 - 4, "van": 3})["kiem"]["loai"] == "xuat_quai"


@pytest.mark.parametrize("p,code", [
    ({"huong": 180}, "VAN_INVALID"), ({"huong": 180, "nam": 2015, "van": 8}, "VAN_INVALID"),
    ({"huong": 180, "van": 10}, "VAN_INVALID"), ({"huong": 180, "van": True}, "VAN_INVALID"),
    ({"huong": "a", "van": 1}, "DEGREE_INVALID"), ({"huong": 180, "van": 1, "x": 1}, "FIELD_UNKNOWN"),
    ({"huong": 180, "van": 1, "the": "abc"}, "THE_INVALID"), ({"huong": 180, "nam": 1200}, "YEAR_OUT_OF_RANGE")])
def test_phi_tinh_bad_input(p, code):
    with pytest.raises(P.PhongThuyError) as e:
        P.phi_tinh(p)
    assert e.value.code == code


def test_thanh_mon_theo_sach():
    """Thành môn (quyển 1, 论城门): ví dụ 巽山乾向 thành môn 子 dùng được ở vận 2, 4, 5, 7, 9; hướng 午 lấy 巽 坤,
    丙 lấy 辰 未, 丁 lấy 巳 申; bốn thành môn chính của bốn hướng chính."""
    dung = []
    for v in range(1, 10):
        r = P.phi_tinh({"huong": TAM["乾"], "van": v})
        dung.append(next(x for x in r["thanh_mon"] if x["son"]["han"] == "子")["dung_duoc"])
    assert [v for v, ok in enumerate(dung, 1) if ok] == [2, 4, 5, 7, 9]
    for huong, hai in (("午", "巽坤"), ("丙", "辰未"), ("丁", "巳申")):
        assert {x["son"]["han"] for x in P.phi_tinh({"huong": TAM[huong], "van": 1})["thanh_mon"]} == set(hai)
    for huong, chinh in (("卯", "艮"), ("午", "巽"), ("酉", "坤"), ("子", "乾")):
        tm = P.phi_tinh({"huong": TAM[huong], "van": 1})["thanh_mon"]
        assert [x["son"]["han"] for x in tm if x["chinh"]] == [chinh] and all(x["chinh_theo"] == "sach" for x in tm if x["chinh"])
    # Hướng góc: thành môn chính theo hợp số Hà Đồ, ghi là suy luận.
    tm = P.phi_tinh({"huong": TAM["乾"], "van": 1})["thanh_mon"]
    assert [x["chinh_theo"] for x in tm if x["chinh"]] == ["suy_luan"]
    # Án trong sách: vận 2, 子山午向, nước ở 巽 "正合城门一吉".
    tm = P.phi_tinh({"huong": TAM["午"], "van": 2})["thanh_mon"]
    assert next(x for x in tm if x["son"]["han"] == "巽")["dung_duoc"]


def test_linh_chinh_va_luu_nien():
    lc = P.van_of(2026)["linh_chinh"]
    assert (lc["chinh"]["cung"], lc["linh"]["cung"]) == ("離", "坎") and not lc["gui"]
    assert P.linh_chinh(1)["linh"]["so"] == 9 and P.linh_chinh(2)["linh"]["so"] == 8
    # Vận 5: mười năm đầu gửi Khôn, linh thần Bát Bạch; mười năm sau gửi Cấn, linh thần Nhị Hắc.
    assert P.van_of(1944)["linh_chinh"]["linh"]["so"] == 8 and P.van_of(1954)["linh_chinh"]["linh"]["so"] == 2
    # Sách: nhà tọa 丙午丁, năm Nhất Bạch vào giữa là năm Ngũ Hoàng của nhà đó. 2026 Nhất Bạch vào giữa, năm Ngọ.
    r = P.phi_tinh({"huong": TAM["子"], "nam": 2015, "nam_xem": 2026})
    ln = r["luu_nien"]
    assert ln["so"] == 1 and ln["ngu_hoang"]["cung"] == "離" and ln["ngu_hoang"]["toi_toa"]
    assert ln["thai_tue"]["chi"] == "午" and ln["thai_tue"]["cung"] == "離" and ln["thai_tue"]["o_toa"]
    assert any(c["id"] == "ngu_hoang_tu_tao" and c["loai"] == "ky" for c in r["cach"])
    r2 = P.phi_tinh({"huong": TAM["午"], "nam": 2015, "nam_xem": 2026})
    assert not r2["luu_nien"]["ngu_hoang"]["toi_toa"] and all(c["loai"] != "ky" for c in r2["cach"] if c["id"] == "ngu_hoang_tu_tao")
    assert all(c["loai"] == "ghi" for c in r["cach"] if c["id"] == "thai_tue")
    assert P.phi_tinh({"huong": 0, "van": 1})["luu_nien"] is None
    with pytest.raises(P.PhongThuyError):
        P.phi_tinh({"huong": 0, "van": 1, "nam_xem": "2026"})
