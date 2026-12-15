"""Giao diện Sáng/Tối: trang tự khai báo màu để trình duyệt không ép tối, mỗi lựa chọn một nút riêng."""
from pathlib import Path
from _js import app_text, gloss_text  # noqa: E402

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
        # Ba nút riêng: Sáng, Tối, Tự động
        assert 'id="theme-seg"' in html, page
        for mode in ("light", "dark", "auto"):
            assert f'data-set="{mode}"' in html, (page, mode)
    css = read("style.css")
    assert "color-scheme: only dark;" in css and "color-scheme: only light;" in css


def test_moi_lua_chon_mot_nut():
    boot = read("theme-boot.js")
    assert "function set(mode)" in boot and '"only light"' in boot and '"only dark"' in boot
    for js in ("app.js", "hom-nay.js"):
        src = app_text() if js == "app.js" else read(js)
        assert "kt.set(b.dataset.set)" in src, js
        # không còn nút xoay vòng hay nút lật
        assert 'dark: "auto"' not in src and "toggle()" not in src, js
    html, app = read("index.html"), app_text()
    # Cỡ chữ cũng ba nút riêng: Vừa, To, Rất to
    assert 'id="text-seg"' in html
    for size in ("", "to", "rat-to"):
        assert f'data-set="{size}"' in html, size
    assert '"rat-to": ""' not in app
