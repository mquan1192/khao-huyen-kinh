"""Giao diện Sáng/Tối: trang tự khai báo màu để trình duyệt không ép tối, nút một chạm."""
from pathlib import Path

STATIC = Path(__file__).resolve().parents[1] / "static"


def read(name):
    return (STATIC / name).read_text(encoding="utf-8")


def test_trang_khai_bao_mau_va_khoa_dark_reader():
    for page in ("index.html", "hom-nay.html"):
        html = read(page)
        head = html[: html.index("</head>")]
        assert '<meta name="color-scheme" content="light dark">' in head, page
        assert '<meta name="darkreader-lock">' in head, page
        # theme-boot.js phải nạp đồng bộ, trước CSS, để không nháy màu
        assert head.index('<script src="theme-boot.js"></script>') < head.index('rel="stylesheet"'), page
        assert 'class="ic-sun"' in html and 'class="ic-moon"' in html, page
    css = read("style.css")
    assert "color-scheme: only dark;" in css and "color-scheme: only light;" in css


def test_nut_mot_cham():
    boot = read("theme-boot.js")
    assert "function toggle()" in boot and '"only light"' in boot and '"only dark"' in boot
    for js in ("app.js", "hom-nay.js"):
        src = read(js)
        assert "kt.toggle()" in src, js
        # không còn vòng ba nấc Tự động, Sáng, Tối
        assert 'dark: "auto"' not in src and '"Tự động"' not in src, js
