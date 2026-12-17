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


def test_ten_qmystic():
    """17/12/2026: tên hiển thị đổi thành QMystic, vẫn giữ Khảo Huyền Kinh làm phụ đề."""
    html = read("index.html")
    assert "<title>QMystic · Khảo Huyền Kinh</title>" in html and "<strong>QMystic</strong>" in html
    assert "Về QMystic" in read("app-main.js") and "Hôm nay theo QMystic" in read("hom-nay.html")
    ring = read("yinyang.svg")
    assert 'aria-label="QMystic"' in ring and "#F6C552" in ring and ring.count('rotate(') == 8


def test_ten_khao_huyen_kinh():
    html = read("index.html")
    assert [m for m in re.findall(r'<b lang="zh">(.)</b>', html)] == ["考", "玄", "經"]
    assert html.count('class="hk-ch"') == 3 and html.count("data-m=") == 3
    assert 'id="hk-mean"' in html and "sâu kín" not in html
    js = read("home-fx.js")
    assert "hk-mean" in js and "aria-pressed" in js



def test_am_duong_quay_lien_mach():
    """Sửa sau bản 7615a7e: hình âm dương trang chủ từng giật 180 độ mỗi 40 giây."""
    css = read("home-fx.css")
    rule = re.search(r"\.home-hero \.em-core \{ animation: ([^}]+)\}", css).group(1)
    intro, turn = re.match(r"([\w-]+) 1\.6s .* both, ([\w-]+) 40s linear 1\.6s infinite;", rule).groups()

    def goc(name):
        body = re.search(r"@keyframes %s \{(.*?\})\s*\}" % re.escape(name), css).group(1)
        return {k: int(v) for k, v in re.findall(r"(from|to) \{ transform: rotate\((-?\d+)deg\); \}", body)}

    dung, quay = goc(intro)["to"], goc(turn)
    # Phải ghi cả góc đầu: thiếu thì trình duyệt lấy góc màn mở dừng lại, lượt quay không còn đủ vòng.
    assert set(quay) == {"from", "to"}
    assert quay["from"] == dung, "vòng quay phải bắt đầu ở góc màn mở dừng lại"
    assert quay["to"] - quay["from"] == 360, "mỗi lượt phải quay đúng một vòng, cùng chiều màn mở"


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
