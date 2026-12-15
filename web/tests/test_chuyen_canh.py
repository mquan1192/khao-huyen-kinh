"""Chuyển cảnh: màn mở kho sau khi nhập đúng mật mã, đổi trang và đổi thẻ êm (chuyen-canh.js, chuyen-canh.css).
Phần chạy thật trên trình duyệt nằm ở browser_layout.cjs (checkMotion, checkUnlock)."""
import re
from pathlib import Path
from _js import app_text, gloss_text  # noqa: E402

STATIC = Path(__file__).resolve().parents[1] / "static"


def read(name):
    return (STATIC / name).read_text(encoding="utf-8")


def test_nap_dung_cho():
    html = read("index.html")
    assert html.index('href="chuyen-canh.css"') < html.index('href="wide.css"')
    # Nạp trước app.js để app.js thấy window.khkChuyen; cả hai đều defer nên giữ thứ tự.
    assert html.index('src="chuyen-canh.js" defer') < html.index('src="app.js" defer')
    assert " style=" not in html and "<style" not in html


def test_chi_transform_opacity_khong_thu_vien():
    css, js = read("chuyen-canh.css"), read("chuyen-canh.js")
    assert "http" not in css and "import" not in js and "fetch(" not in js
    assert "blur(" not in css
    for name, body in re.findall(r"@keyframes ([\w-]+) \{(.*?)\n?\}\n", css, re.S):
        props = set(re.findall(r"([a-z-]+):", body))
        assert props <= {"opacity", "transform"}, (name, props)
    # CSP style-src 'self': biến CSS đặt qua CSSOM, không qua thuộc tính style.
    assert "setAttribute(\"style\"" not in js and ".style.setProperty(" in js


def test_giam_chuyen_dong_va_bo_qua():
    js = read("chuyen-canh.js")
    assert "prefers-reduced-motion: reduce" in js
    assert re.search(r"function moKho\(emblem, open\) \{.*?if \(reduced\(\)\) \{ doOpen\(\); return; \}", js, re.S)
    assert '"Escape"' in js and "pointerdown" in js
    # Bước bắt buộc chạy bằng bộ hẹn giờ, không chờ animationend.
    code = re.sub(r"/\*.*?\*/|//[^\n]*", "", js, flags=re.S)
    assert "animationend" not in code and "transitionend" not in code
    assert "startViewTransition" in js and "t.ready.catch" in js
    # View Transitions chỉ áp khi chính file này đặt lớp vt-trang.
    css = read("chuyen-canh.css")
    assert all(line.startswith("html.vt-trang::view-transition") for line in css.splitlines() if "::view-transition" in line)


def test_mat_ma_giu_cach_cu_khi_can():
    app = app_text()
    pin = re.search(r"function setupPin\(\) \{(.*?)\n\}\n", app, re.S).group(1)
    # Lần mở đầu: mở kho, dựng trang tại chỗ. Mã đổi giữa chừng hoặc thiếu chuyen-canh.js: tải lại như cũ.
    assert "khkChuyen.moKho(" in pin and "startApp(list.mon)" in pin
    assert "!MON.length" in pin and "location.reload()" in pin
    # Sai mật mã: không đổi (rung ô, báo "Sai mật mã.").
    assert '"Sai mật mã."' in pin and 'classList.add("shake")' in pin
    assert "function startApp(mon)" in app
