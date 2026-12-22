"""Cửa, phòng chính, bếp: tên sao sách ghi phải khớp bài Đại Du Niên, bảng mệnh của sách phải khớp Bát Trạch của KHK."""
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
GOC = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(GOC / "knowledge" / "tools"), str(GOC / "web")]
import bat_trach as BT  # noqa: E402
import cua_bep as C  # noqa: E402


def test_du_lieu():
    assert C.kiem() == []
    assert C.DU_NIEN == BT.YOU_NIAN


def test_thong_ke_nhu_readme():
    assert C.thong_ke() == {"cung_nhom": {"sách chê": 2, "khen chê lẫn nhau": 34, "sách khen": 92},
                            "khac_nhom": {"sách chê": 310, "khen chê lẫn nhau": 71, "sách khen": 3}}


def test_bang_menh_cua_sach():
    moc = {"thuong": 1684, "trung": 1744, "ha": 1804}
    for r in C._doc("bat_trach_minh_canh.yaml")["menh_vi_du"]["nam"]:
        nam = moc[r["nguyen"]] + (r["can_chi"] == "乙丑")
        assert BT.ganzhi(nam) == r["can_chi"]
        assert (BT.fu_yuan(nam, "nam")["gua"], BT.fu_yuan(nam, "nu")["gua"]) == (r["nam"], r["nu"]), r


def test_xem():
    r = C.xem("乾", "坤", "艮", "坎")
    assert (r["sao_chu"], r["sao_bep_tu_cua"], r["cung_nhom"], r["sach_noi"]) == ("延年", "天乙", True, "sách khen")
    assert r["menh"]["bep_dat_o"] == ["乾", "艮", "坤", "兌"]
    with pytest.raises(ValueError):
        C.xem("乾", "坤", "x")
