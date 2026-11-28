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
    # Vận 20 năm còn là suy luận; 15 độ mỗi sơn và mốc Lập Xuân đã có sách (P0, 28/11/2026).
    notes = P.van_of(2026)["ghi_chu"]
    assert any("Suy luận" in x and "20 năm" in x for x in notes) and any("Lập Xuân" in x and "xkbf" in x for x in notes)
    assert not any("Suy luận" in x for x in P.toa_huong(10)["ghi_chu"])
    assert any("xkbf" in x and "15 độ" in x for x in P.toa_huong(10)["ghi_chu"])


def test_nien_tinh_follows_xkbf():
    # xkbf quyển 8: Giáp Tý Thượng nguyên Nhất Bạch, Trung nguyên Tứ Lục, Hạ nguyên Thất Xích vào giữa.
    assert [P.nien_tinh(y)["so"] for y in (1684, 1744, 1804, 1864, 1924, 1984)] == [1, 4, 7, 1, 4, 7]
    # 「甲子一白入中宫二黑在乾三碧在兌四緑在艮五黄在離六白在坎七赤在坤八白在震九紫在巽」
    assert [(c["cung"], c["so"]) for c in P.nien_tinh(1684)["cung"]] == list(zip("中乾兌艮離坎坤震巽", range(1, 10)))
    # Mỗi năm lùi một sao: 2024 Tam Bích, 2025 Nhị Hắc, 2026 Nhất Bạch, 2027 Cửu Tử.
    assert [P.van_of(y)["nien"]["sao"] for y in (2024, 2025, 2026, 2027)] == ["Tam Bích", "Nhị Hắc", "Nhất Bạch", "Cửu Tử"]
    r = P.nien_tinh(2026)["cung"]
    assert sorted(c["so"] for c in r) == list(range(1, 10)) and r[4] == {**r[4], "cung": "離", "phuong": "Nam", "so": 5}


@pytest.mark.parametrize("bad,code", [("10", "DEGREE_INVALID"), (float("nan"), "DEGREE_INVALID"), (True, "DEGREE_INVALID")])
def test_bad_degree(bad, code):
    with pytest.raises(P.PhongThuyError) as e:
        P.son_at(bad)
    assert e.value.code == code


def test_bad_year():
    with pytest.raises(P.PhongThuyError) as e:
        P.van_of(1400)
    assert e.value.code == "YEAR_OUT_OF_RANGE"


def test_the_dat_from_dttt():
    d = P.load_the_dat()
    assert d["nguon"] == "dttt" and d["quyen"] == 675 and d["muc_sach"] == "論宅外形第一"
    han = {m["id"]: m["han"] for m in d["muc"]}
    # Bốn phía theo nguyên văn 「凡宅，左有流水，謂之青龍；右有長道，謂之白虎；前有汙池，謂之朱雀；後有丘陵，謂之元武，為最貴地」.
    assert [han[k] for k in ("thanh_long", "bach_ho", "chu_tuoc", "huyen_vu")] == [
        "左有流水，謂之青龍", "右有長道，謂之白虎", "前有汙池，謂之朱雀", "後有丘陵，謂之元武"]
    assert all(m["loai"] in P.LOAI_THE_DAT for m in d["muc"])
    r = P.the_dat(["phai_thap", "dong_tay_dai"])
    assert r["dem"] == {"cat": 0, "hung": 1, "ghi": 1} and not r["du_tu_linh"]


def test_bo_tri_from_dttt():
    import bat_trach as B
    d = P.load_bo_tri()
    assert d["nguon"] == "dttt" and d["quyen"] == 675 and d["muc_sach"] == "論福元第二"
    for g, c in d["cung"].items():
        # Câu quyết du niên trong bo_tri phải trùng bảng đang chạy của mô-đun Bát Trạch.
        assert c["quyet"] == g + B.YOU_NIAN[g]
        assert c["nhom"] == ("dong" if g in B.EAST else "tay")
        star = {x["gua"]: x["star"]["han"] for x in B.directions(g)}
        for m in c["muc"]:
            for p, s in zip(m.get("phuong") or [], m.get("sao") or []):
                if s is not None:
                    assert star[p] == B.STAR[s]["han"], (g, m["viec"], p)
        # Cửa sách khuyên không bao giờ rơi vào phương sao xấu của cung đó.
        cua = next(m for m in c["muc"] if m["viec"] == "cua")
        bad = {x["gua"] for x in B.directions(g) if x["star"]["group"] == "hung"}
        assert not bad & set(cua["phuong"]), g
    r = P.bo_tri("坎")
    assert r["nhom"] == "dong" and [m["viec"] for m in r["muc"]][:3] == ["o", "trach", "cua"]
    assert r["muc"][2]["phuong"][0] == {"cung": "巽", "vi": "Tốn", "phuong": "Đông Nam", "sao": "生"}
    assert any("Suy luận" in x for x in r["ghi_chu"])
    for bad_in in ("", "中", "坎離", 1, None):
        with pytest.raises(P.PhongThuyError) as e:
            P.bo_tri(bad_in)
        assert e.value.code == "CUNG_INVALID"
