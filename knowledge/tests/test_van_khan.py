"""PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider knowledge"""
import sys
from datetime import date, datetime, timedelta
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "knowledge" / "tools"))
sys.path.insert(0, str(ROOT / "skills" / "khk-lich" / "scripts"))
import khk_lich as K  # noqa: E402
import van_khan as VK  # noqa: E402


def test_data_valid():
    assert VK.validate() == []


def test_five_rites_of_first_batch():
    assert {"ong_tao", "tat_nien", "giao_thua", "gio_thuong", "mung_mot_ram"} <= set(VK.load_bai())


def test_day_ganzhi_matches_khk_lich():
    d = date(1990, 1, 1)
    for _ in range(400):
        assert VK.day_ganzhi(d) == K.four_pillars(datetime(d.year, d.month, d.day, 12, 0), 7.0)["pillars"]["day"]["vi"], d
        d += timedelta(days=97)


def test_hanh_khien_matches_dated_prayers():
    # vne_gt: năm Quý Mão 2023 Trịnh vương, Thạch tinh, Liễu tào; năm Giáp Thìn 2024 Sở vương, Hỏa tinh, Biểu tào
    assert VK.hanh_khien_of(2023) == {"hanh_khien": "Trịnh Vương", "hanh_binh": "Thạch Tinh", "phan_quan": "Liễu Tào"}
    assert VK.hanh_khien_of(2024) == {"hanh_khien": "Sở Vương", "hanh_binh": "Hỏa Tinh", "phan_quan": "Biểu Tào"}


@pytest.mark.parametrize("d", [date(2027, 2, 5), date(2027, 2, 6)])  # 29 Chạp Bính Ngọ và mùng 1 Đinh Mùi
def test_giao_thua_same_years_eve_and_new_year_day(d):
    r = VK.fill("giao_thua", d)
    text = "\n".join(r["bai_khan"][0]["loi"])
    assert "năm Bính Ngọ sang năm Đinh Mùi" in text
    assert "Cựu niên Hành khiển Tần Vương" in text and "Tân niên Hành khiển Tống Vương" in text


def test_suggest_dates():
    bai = VK.load_bai()
    t = VK.suggest_date(bai["ong_tao"], date(2026, 11, 28))
    lt = VK.lunar_of(t)
    assert (lt.month, lt.day) == (12, 23) and t > date(2026, 11, 28)
    gt = VK.suggest_date(bai["giao_thua"], date(2026, 11, 28))
    assert gt == date(2027, 2, 5) and VK.lunar_of(gt + timedelta(days=1)).day == 1
    assert VK.suggest_date(bai["tat_nien"], date(2026, 11, 28)) == gt  # tháng Chạp thiếu: lấy ngày 29
    m = VK.suggest_date(bai["mung_mot_ram"], date(2026, 11, 28))
    assert VK.lunar_of(m).day in (1, 15) and (m - date(2026, 11, 28)).days < 16


def test_fill_user_fields_and_blanks():
    r = VK.fill("ong_tao", date(2027, 1, 30), {"tin_chu": "  Nguyễn   Văn A ", "dia_chi": "Quận 3, TP.HCM"})
    text = "\n".join(r["bai_khan"][0]["loi"])
    assert "Tín chủ con là Nguyễn Văn A, ngụ tại Quận 3, TP.HCM." in text
    assert "ngày 23 tháng Chạp năm Bính Ngọ" in text
    assert "{" not in text and r["con_trong"] == []
    r2 = VK.fill("gio_thuong", date(2027, 3, 1))
    assert {x["key"] for x in r2["con_trong"]} == {"ho", "tin_chu", "dia_chi", "nguoi_mat"}
    assert all("{" not in line for s in r2["bai_khan"] for line in s["loi"])


def test_phat_lines_optional():
    on = VK.fill("mung_mot_ram", date(2027, 1, 7))
    off = VK.fill("mung_mot_ram", date(2027, 1, 7), phat=False)
    assert any("Nam mô" in x for x in on["bai_khan"][0]["loi"])
    assert not any("Nam mô" in x for s in off["bai_khan"] for x in s["loi"])
    assert not any(x.startswith("[phat]") for s in on["bai_khan"] for x in s["loi"])


def test_bad_input():
    with pytest.raises(VK.VanKhanError) as e:
        VK.fill("khong_co", date(2027, 1, 1))
    assert e.value.code == "BAI_UNKNOWN"
    with pytest.raises(VK.VanKhanError) as e:
        VK.fill("ong_tao", date(2027, 1, 1), {"email": "x"})
    assert e.value.code == "FIELD_UNKNOWN"
    with pytest.raises(VK.VanKhanError) as e:
        VK.fill("ong_tao", date(2027, 1, 1), {"tin_chu": "a" * 200})
    assert e.value.code == "FIELD_TOO_LONG"
    with pytest.raises(VK.VanKhanError) as e:
        VK.fill("ong_tao", date(1900, 1, 1))
    assert e.value.code == "DATE_OUT_OF_RANGE"


def test_every_rite_has_southern_notes_or_is_common():
    # Anh Quân chốt lối miền Nam làm gốc (27/11/2026): lễ nào có khác vùng thì phải có mục sam_le.nam
    for b in VK.load_bai().values():
        if "bac" in b["sam_le"]:
            assert "nam" in b["sam_le"], b["id"]


def test_third_batch_rites():
    bai = VK.load_bai()
    assert {"dong_tho", "nhap_trach", "khai_truong", "ta_dat", "mung_mot_tet", "hoa_vang", "ram_thang_gieng",
            "via_than_tai", "thanh_minh", "ram_thang_bay"} <= set(bai)
    for k, md in {"mung_mot_tet": (1, 1), "hoa_vang": (1, 3), "via_than_tai": (1, 10), "ram_thang_gieng": (1, 15),
                  "ram_thang_bay": (7, 15)}.items():
        lt = VK.lunar_of(VK.suggest_date(bai[k], date(2026, 11, 28)))
        assert (lt.month, lt.day) == md, k


def test_thanh_minh_follows_solar_term():
    bai = VK.load_bai()["thanh_minh"]
    assert VK.suggest_date(bai, date(2026, 11, 28)) == date(2027, 4, 5)
    assert VK.suggest_date(bai, date(2027, 4, 6)) > date(2028, 4, 1)


def test_chosen_day_rites_use_given_date():
    r = VK.fill("dong_tho", date(2027, 3, 10), {"tin_chu": "A", "dia_chi": "B"})
    lt = VK.lunar_of(date(2027, 3, 10))
    assert f"ngày {lt.day} tháng {VK.thang_vi(lt.month, lt.is_leap)}" in "\n".join(r["bai_khan"][0]["loi"])


def test_fourth_batch_rites():
    bai = VK.load_bai()
    assert {"vong_tang", "cai_tang", "cuoi_hoi", "cung_mu", "doan_ngo"} <= set(bai)
    lt = VK.lunar_of(VK.suggest_date(bai["doan_ngo"], date(2026, 11, 28)))
    assert (lt.month, lt.day) == (5, 5)
    r = VK.fill("cung_mu", date(2027, 3, 10), {"ten_be": "Minh An"})
    assert any("đặt tên là Minh An" in x for x in r["bai_khan"][0]["loi"])
    r = VK.fill("cai_tang", date(2027, 3, 10))
    assert {x["key"] for x in r["con_trong"]} >= {"tin_chu", "nguoi_mat"}
