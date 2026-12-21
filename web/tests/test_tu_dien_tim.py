"""Ô tìm Từ điển (web/giao-dien/tu-dien.js): chạy tu_dien_tim.cjs bằng node với câu thử trong
tu_dien_tim_cau.json. Bỏ qua khi máy không có node."""
from __future__ import annotations

import json
import shutil
import subprocess
from pathlib import Path

import pytest

HERE = Path(__file__).resolve().parent


@pytest.mark.skipif(not shutil.which("node"), reason="cần node")
def test_tu_dien_tim_cau_thu():
    r = subprocess.run(["node", str(HERE / "tu_dien_tim.cjs")], capture_output=True, text=True, timeout=60)
    assert r.returncode == 0, r.stdout[-4000:] + r.stderr[-2000:]
    ket = json.loads(r.stdout)["ket_qua"]
    assert len(ket) >= 33


def test_cau_thu_du_33_cau_doi_thuong():
    cau = json.loads((HERE / "tu_dien_tim_cau.json").read_text(encoding="utf-8"))["cau"]
    assert len(cau) >= 33
    assert len({c["q"] for c in cau}) == len(cau)
