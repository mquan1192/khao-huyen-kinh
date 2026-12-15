"""Chạy browser_smoke.cjs với máy chủ thật trên cổng ngẫu nhiên. Bỏ qua khi máy không có node + Playwright."""
from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path

import pytest

from test_server import _start

HERE = Path(__file__).resolve().parent


def _has_playwright() -> bool:
    if not shutil.which("node"):
        return False
    r = subprocess.run(["node", "-e", "require('playwright')"], capture_output=True, cwd=HERE)
    return r.returncode == 0


@pytest.mark.skipif(not _has_playwright(), reason="cần node và Playwright")
def test_browser_smoke():
    srv, url = _start({"KHK_RATE_PER_MIN": "5000", "KHK_COMPUTE_PER_MIN": "1000"})
    try:
        r = subprocess.run(["node", str(HERE / "browser_smoke.cjs")], capture_output=True, text=True, timeout=300,
                           env={**os.environ, "KHK_TEST_URL": url + "/"}, cwd=HERE)
        assert r.returncode == 0, r.stdout[-3000:] + r.stderr[-2000:]
    finally:
        srv.shutdown()
        srv.server_close()
