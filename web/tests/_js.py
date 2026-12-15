"""Đọc mã giao diện đã tách tệp (audit 15/12/2026): app.js thành app-*.js, glossary.js thành glossary-data.js + glossary.js.
Test kiểm nội dung theo chuỗi thì đọc cả nhóm tệp, theo đúng thứ tự nạp trong index.html."""
from __future__ import annotations

from pathlib import Path

STATIC = Path(__file__).resolve().parents[1] / "static"
APP_FILES = ("app-core.js", "app-form.js", "app-main.js", "app-render.js", "app-laso.js", "app.js")
GLOSS_FILES = ("glossary-data.js", "glossary.js")


def app_text() -> str:
    return "\n".join((STATIC / f).read_text(encoding="utf-8") for f in APP_FILES)


def gloss_text() -> str:
    return "\n".join((STATIC / f).read_text(encoding="utf-8") for f in GLOSS_FILES)
