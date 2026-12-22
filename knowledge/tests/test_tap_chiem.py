"""Giải mộng, điềm theo giờ, Tiểu Lục Nhâm: đủ mục, đúng ví dụ của sách, tìm được bằng tiếng Việt."""
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import tap_chiem as T  # noqa: E402


def test_du_lieu():
    assert T.kiem() == []
    assert sum(len(m["diem"]) for m in T._doc("giai_mong.yaml")["muc"]) == 988
    assert len(T._doc("diem_theo_gio.yaml")["loai"]) == 12


def test_bam_theo_vi_du_cua_sach():
    r = T.bam(3, 5, "辰")
    assert (r["cung_thang"], r["cung_ngay"], r["han"]) == ("速喜", "大安", "小吉")
    assert T.bam(1, 1, "子")["han"] == "大安"
    for sai in [(0, 1, "子"), (13, 1, "子"), (1, 31, "子"), (1, 1, "x"), (1, 1, "子丑")]:
        with pytest.raises(ValueError):
            T.bam(*sai)


def test_tim_mong():
    ran = [x["han"] for x in T.mong("rắn")]
    assert "蛇蛟人主得大財" in ran and ran
    assert set(ran) <= {x["han"] for x in T.mong("ran")}
    assert T.mong("蛇")
    assert not any("tự sát" in x["vi"] for x in T.mong("dao"))
    assert any("tự sát" in x["vi"] for x in T.mong("dao", ca_nen_an=True))
    with pytest.raises(ValueError):
        T.mong("  ")


def test_diem_theo_gio():
    assert T.theo_gio("may_mat", "寅")["vi"] == {"trai": "Người xa đến", "phai": "Có việc mừng"}
    assert isinstance(T.theo_gio("hat_hoi", "子")["vi"], str)
    with pytest.raises(ValueError):
        T.theo_gio("may_mat", "x")


def test_online_bat_cau_sai():
    assert len(T.online(lambda trang: "")) > 1000
