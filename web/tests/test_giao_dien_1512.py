"""Audit Q Kit 15/12/2026, PR 2: các điểm giao diện kiểm được bằng đọc mã (trình duyệt đã kiểm bằng Playwright)."""
from __future__ import annotations

import re
from pathlib import Path
from _js import app_text, gloss_text  # noqa: E402

S = Path(__file__).resolve().parents[1] / "static"
CSS = {p.name: p.read_text(encoding="utf-8") for p in S.glob("*.css")}
APP = app_text()


def test_theme_swap_uses_one_view_transition():
    assert "fx-theming" not in "".join(CSS.values()) + (S / "fx.js").read_text(encoding="utf-8")
    assert "function themeSwap" in APP and "startViewTransition" in APP
    assert "html.vt-theme::view-transition-old(root)" in CSS["fx.css"]


def test_hover_only_rules_are_gated():
    """Luật chỉ có :hover phải nằm trong @media (hover: hover), để chạm trên điện thoại không kẹt màu."""
    bad = []
    for name, css in CSS.items():
        if name == "wide.css":
            continue
        for ln in css.splitlines():
            m = re.match(r"^([^{@/\s][^{]*)\{", ln)
            if m and all(":hover" in p for p in m.group(1).split(",")):
                bad.append(f"{name}: {ln[:80]}")
    assert not bad, bad


def test_glass_fallbacks():
    fx = CSS["fx.css"]
    assert "prefers-reduced-transparency: reduce" in fx and "prefers-contrast: more" in fx
    assert "--gl-lite-a" in fx


def test_tab_title_and_friendly_errors():
    assert "document.title = t ?" in APP
    assert "const FRIENDLY" in APP and "DATE_RANGE_REQUIRED" in APP


def test_orbit_uses_transform():
    hn = CSS["hom-nay.css"]
    assert "transition: width" not in hn and "transition: left" not in hn
    assert "scaleX(" in hn and "1cqw" in hn
