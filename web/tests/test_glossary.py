"""Test chú giải: file được nạp, mỗi thuật ngữ có nghĩa và nguồn, không trùng, tra được theo tên và tên khác."""
from __future__ import annotations

import json
import shutil
import subprocess
from pathlib import Path

import pytest

STATIC = Path(__file__).resolve().parents[1] / "static"
JS = STATIC / "glossary.js"

# Chạy phần dữ liệu và hàm tra (không cần DOM) trong Node.
PROBE = r"""
const fs = require("fs");
const src = fs.readFileSync(process.argv[1], "utf8");
const head = src.slice(0, src.indexOf("// Gắn ⓘ"));
const out = new Function(head + "; return { rows: GLOSS_ROWS, find: glossFind };")();
const ask = JSON.parse(process.argv[2]);
console.log(JSON.stringify({
  rows: out.rows,
  found: Object.fromEntries(ask.map((q) => [q, (out.find(q) || {}).term || null])),
}));
"""


def test_index_loads_glossary_before_app():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert html.index('src="glossary.js"') < html.index('src="app.js"')
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert 'key === "tu-dien"' in app and 'href: "#tu-dien"' in app


@pytest.mark.skipif(not shutil.which("node"), reason="cần node")
def test_rows_and_lookup():
    ask = ["Mệnh", "Thiên Ất Quý Nhân", "Kim Lâu", "Tam Tai", "Thất Sát · 七殺", "không có thuật ngữ này"]
    r = subprocess.run(["node", "-e", PROBE, str(JS), json.dumps(ask, ensure_ascii=False)],
                       capture_output=True, text=True, timeout=30, check=True)
    data = json.loads(r.stdout)
    rows = data["rows"]
    assert len(rows) >= 100
    keys = []
    for row in rows:
        group, term, definition, src = row[:4]
        assert group and term and len(definition) >= 10 and src, row
        assert len(definition) <= 260, term  # chú giải phải gọn
        keys += [k.lower() for k in [term, *row[4:]]]
    assert len(keys) == len(set(keys)), "trùng thuật ngữ hoặc tên khác"
    found = data["found"]
    assert found["không có thuật ngữ này"] is None
    for q in ask[:-1]:
        assert found[q], q


def test_home_has_dismissible_guide():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert 'id="guide"' in html and 'id="guide-ok"' in html and 'id="guide-show"' in html and 'href="#tu-dien"' in html
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert "GUIDE_KEY" in app and "store.set(GUIDE_KEY" in app
