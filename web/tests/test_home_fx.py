"""Trang chủ: logo bát quái thay ô triện 考, favicon, tên 考玄經 và hiệu ứng riêng của sáu thẻ."""
import re
from pathlib import Path

STATIC = Path(__file__).resolve().parents[1] / "static"


def read(name):
    return (STATIC / name).read_text(encoding="utf-8")


def test_logo_va_favicon():
    for page in ("index.html", "hom-nay.html"):
        html = read(page)
        assert 'class="seal"' not in html, page
        assert 'class="emblem sm"' in html and "yinyang.svg" in html, page
        for href in re.findall(r'<link rel="(?:icon|apple-touch-icon)"[^>]*href="([^"]+)"', html):
            assert (STATIC / href).read_bytes()[:8] == b"\x89PNG\r\n\x1a\n", href
    assert read("index.html").count('rel="icon"') == 3 and 'rel="apple-touch-icon"' in read("index.html")
    assert ".seal" not in read("style.css") and ".seal" not in read("fx.css")


def test_ten_khao_huyen_kinh():
    html = read("index.html")
    assert [m for m in re.findall(r'<b lang="zh">(.)</b>', html)] == ["考", "玄", "經"]
    assert html.count('class="hk-ch"') == 3 and html.count("data-m=") == 3
    assert 'id="hk-mean"' in html and "sâu kín" not in html
    js = read("home-fx.js")
    assert "hk-mean" in js and "aria-pressed" in js


def test_hieu_ung_sau_the():
    html, css, js = read("index.html"), read("home-fx.css"), read("home-fx.js")
    kinds = re.findall(r'<svg class="tile-fx (fx-[a-z]+)"', html)
    assert kinds == ["fx-sao", "fx-ngay", "fx-lich", "fx-que", "fx-khan", "fx-tran"]
    for k in kinds:
        assert "." + k + " " in css, k
    # CSP style-src 'self': HTML không được mang style nội tuyến, kể cả trong SVG.
    assert " style=" not in html and "<style" not in html
    # Màn mở ngắn, không còn tia tỏa sáng.
    assert "em-rays" not in read("fx.css") + css
    assert "em-ring-intro 1.6s" in css
    # Hiệu ứng chỉ chạy khi thẻ có lớp .play; không dùng blur khi chuyển động.
    assert ".tile.play" in css and "blur(" not in css
    assert "IntersectionObserver" in js and "pointerenter" in js and "import" not in js
    assert "http" not in css
