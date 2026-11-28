"""Bảng chữ Hán của giao diện (web/static/han.js): âm đọc phải khớp các bảng tên của KHK, phủ đủ chữ đang hiện trên trang."""
from __future__ import annotations

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
STATIC = REPO / "web" / "static"
for p in ("web", "skills/khk-luc-hao/scripts", "skills/khk-lich/scripts"):
    sys.path.insert(0, str(REPO / p))

import han_viet as V  # noqa: E402
import khk_dich as D  # noqa: E402
import khk_lich as K  # noqa: E402

JS = (STATIC / "han.js").read_text(encoding="utf-8")
ROW = re.compile(r'\["([^"]+)", "([^"]+)", "([^"]+)"\]')
_groups, _words = JS.split("const HAN_WORDS = [")
_groups = _groups.split("const HAN_GROUPS = [")[1]
_words = _words.split("const HAN = new Map()")[0]
CHARS = ROW.findall(_groups)
WORDS = ROW.findall(_words)
C = {c: r for c, r, _ in CHARS}
W = {w: r for w, r, _ in WORDS}
CJK = re.compile(r"[㐀-鿿]")


def read(text: str) -> str:
    """Cùng phép với hanSplit / hanRead: ưu tiên cụm dài nhất, rồi từng chữ."""
    out, i = [], 0
    longest = max(map(len, W))
    while i < len(text):
        for n in range(min(longest, len(text) - i), 1, -1):
            if text[i:i + n] in W:
                out.append(W[text[i:i + n]])
                i += n
                break
        else:
            out.append(C[text[i]])
            i += 1
    return " ".join(out)


def test_table_shape():
    assert len(CHARS) >= 330 and len(WORDS) >= 70
    assert len(C) == len(CHARS), "trùng chữ: " + "".join(sorted({c for c, _, _ in CHARS if [x[0] for x in CHARS].count(c) > 1}))
    assert len(W) == len(WORDS)
    for c, r, m in CHARS:
        assert len(c) == 1 and CJK.fullmatch(c), c
        assert r[0].isupper() and 0 < len(m) <= 60, (c, r, m)
    for w, r, m in WORDS:
        assert len(w) >= 2 and all(ch in C for ch in w), w   # cụm nào cũng tra được từng chữ
        assert r[0].isupper() and 0 < len(m) <= 70, (w, r, m)


def test_readings_match_han_viet():
    """Âm đọc trên thẻ chữ Hán không được lệch với âm máy chủ dùng để đọc tên thần sát."""
    for c, r in V.CHAR.items():
        assert C.get(c) == r, (c, r, C.get(c))
    for name, r in V.WHOLE.items():
        if CJK.search(name):
            assert read(name).lower() == r.lower(), name


def test_readings_match_skill_tables():
    tables = {
        "tiết khí": dict(K.TERMS.values()), "tên quẻ": D.NAME_VI, "lục thân": D.KIN_VI, "lục thần": D.SPIRIT_VI,
        "bát quái": {k: v["vi"] for k, v in D.TRIGRAMS.items()}, "tượng quẻ": {v["image"]: v["image_vi"] for v in D.TRIGRAMS.values()},
        "thế quẻ": dict(zip(D.STAGE_HAN, D.STAGE_VI)), "can": D.STEM_VI, "chi": D.BRANCH_VI,
    }
    for label, table in tables.items():
        for han, vi in table.items():
            assert read(han).lower() == vi.lower(), (label, han, vi, read(han))


def test_covers_glyphs_on_pages():
    """Chữ trang trí trên trang (ô trang chủ, đầu trang, việc cần chọn ngày) đều có trong bảng."""
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    cn = (STATIC / "chon-ngay.js").read_text(encoding="utf-8")
    html = (STATIC / "index.html").read_text(encoding="utf-8") + (STATIC / "hom-nay.html").read_text(encoding="utf-8")
    glyphs = set(CJK.findall(html)) | set(CJK.findall(re.search(r"const GLYPH = \{.*?\};", app).group(0)))
    glyphs |= set(CJK.findall(re.search(r"const CN_ACTIONS = \[.*?\];", cn, re.S).group(0))) | set("曆典命")
    assert not glyphs - set(C), "".join(sorted(glyphs - set(C)))
    for word in re.findall(r'"([㐀-鿿]{2,})"', re.search(r"const GLYPH = \{.*?\};", app).group(0)):
        assert word in W, word


def test_pages_load_han_script():
    index = (STATIC / "index.html").read_text(encoding="utf-8")
    assert index.index('src="han.js"') < index.index('src="glossary.js"') < index.index('src="app.js"')
    assert 'src="han.js"' in (STATIC / "hom-nay.html").read_text(encoding="utf-8")
    assert index.count('class="tile-han"') == 6 and 'id="mon-glyph"></span>' in index
    # Không viết HTML thô, không kiểu nội tuyến (CSP).
    assert "innerHTML" not in JS and "style=" not in JS
    gloss = (STATIC / "glossary.js").read_text(encoding="utf-8")
    assert "hanLine(" in gloss and "hanDict(" in gloss and "// Gắn ⓘ" in gloss
    css = (STATIC / "style.css").read_text(encoding="utf-8")
    assert ".hanzi {" in css and ".hz-pop" in css
    # Lớp .hz đã dùng cho dòng hạn ở lá số Tử Vi: thẻ chữ Hán phải dùng tên lớp khác.
    assert 'hanEl("span", "hanzi"' in JS
