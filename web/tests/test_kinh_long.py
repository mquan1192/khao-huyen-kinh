"""Kính lỏng (liquid glass, 16/12/2026): kiểm bằng đọc mã. Ảnh và hành vi thật đã kiểm bằng Playwright."""
from __future__ import annotations

import re
from pathlib import Path

S = Path(__file__).resolve().parents[1] / "static"
HTML = (S / "index.html").read_text(encoding="utf-8")
CSS = (S / "kinh-long.css").read_text(encoding="utf-8")
JS = (S / "kinh-long.js").read_text(encoding="utf-8")
LG = (S / "liquid-glass.js").read_text(encoding="utf-8")


def test_files_are_linked_after_their_dependencies():
    assert HTML.index('href="fx.css"') < HTML.index('href="kinh-long.css"') < HTML.index('href="wide.css"')
    assert HTML.index('src="app.js"') < HTML.index('src="liquid-glass.js"') < HTML.index('src="kinh-long.js"')


def test_every_fallback_returns_to_solid():
    for q in ("prefers-reduced-transparency: reduce", "prefers-contrast: more", "forced-colors: active",
              "prefers-reduced-motion: reduce", "data-lg-solid", "@supports ((backdrop-filter", "@media print"):
        assert q in CSS, q
    # liquid-glass.js tự tắt khúc xạ trong các trường hợp này.
    for q in ("prefers-reduced-transparency: reduce", "prefers-contrast: more", "forced-colors: active", "data-lg-solid"):
        assert q in LG, q


def test_tint_stays_at_or_above_checked_alpha():
    """.76 tối, .74 sáng là mức thấp nhất đạt contrast_gate (4,5:1 chữ phụ, 3:1 chữ vàng trên nền đen và trắng)."""
    tints = [float(a) for a in re.findall(r"--lg-tint: rgb\([\d ]+/ (\.\d+)\)", CSS)]
    assert len(tints) == 2 and tints[0] >= 0.76 and tints[1] >= 0.74, tints


def test_at_most_three_glass_surfaces():
    sels = re.findall(r'"(header#top\.lg[^"]*)"', JS)
    assert sels and all(len(s.split(",")) <= 3 for s in sels), sels


def test_dock_is_built_from_menu_and_more_is_solid():
    assert 'getElementById("nav")' in JS and "aria-expanded" in JS and "aria-controls" in JS
    assert "Escape" in JS
    more = CSS[CSS.index(".lg-more:not([hidden]) {"):]
    assert "background: var(--lg-solid)" in more.split("}")[0]


def test_embed_mode_untouched():
    assert 'classList.contains("embed")' in JS
    assert "body:not(.embed) nav#nav { display: none; }" in CSS


def test_footer_github_link_small_and_safe():
    foot = HTML[HTML.index('<footer id="foot">'):]
    assert 'href="https://github.com/mquan1192/khao-huyen-kinh"' in foot
    assert 'rel="noopener noreferrer"' in foot and 'aria-label="Mã nguồn trên GitHub' in foot
    assert "footer#foot a.gh-link" in (S / "ve-khk.css").read_text(encoding="utf-8")
    # Điện thoại: chừa chỗ ở chân trang để thanh đáy không che link.
    assert "footer#foot { margin-bottom: calc(96px" in CSS
