"""Bộ mẫu Đại Lục Nhâm phải khớp phép tính, lá số trong sách và các danh sách ngày sách liệt kê."""
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import luc_nham as L  # noqa: E402

MAU = json.loads(L.MAU.read_text(encoding="utf-8"))


def test_la_so_trong_sach_va_bo_mau():
    assert L.kiem() == []


def test_du_720_khoa_va_17_di_ban():
    assert len({(r["ngay"], r["lech"]) for r in MAU}) == 720
    assert sum("di_ban" in r for r in MAU) == 17


def test_moi_khoa_co_du_muoi_hai_thien_tuong():
    assert all(len(set(r["tuong_ngay"])) == len(set(r["tuong_dem"])) == 12 for r in MAU)
