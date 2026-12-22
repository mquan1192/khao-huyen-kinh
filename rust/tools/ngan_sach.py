"""Đo ngân sách của giao diện mới (docs/rust/GIAO_DIEN.md § 5) trên máy chủ khk-web chạy thật.

    python3 -I -B rust/tools/ngan_sach.py --khk-web rust/target/release/khk-web
    python3 -I -B rust/tools/ngan_sach.py --url http://127.0.0.1:8787/

Với --khk-web: mở máy chủ trên một cổng trống với KHK_GIAO_DIEN=moi (bản có test-hooks thì đặt giờ thử
cố định), đo xong thì tắt. Mỗi trang (/, /la-so, /chon-ngay, /lich, /van-khan, /phong-thuy, /tu-dien,
/hoi, /hop-tuoi, /nhac-ngay, /mong-diem, /cong-cu, /ve) đo:

- HTML: cỡ gzip (mức 9) của trang;
- JS, CSS tải lúc mở trang: tổng cỡ gzip của mọi <script src> và <link rel=stylesheet> (dữ liệu giải
  nghĩa tải khi chạm nên không tính);
- lớp kính hiện cùng lúc: thanh điều hướng (thanh dưới và thanh trên không bao giờ cùng hiện: tính 1),
  các phần tử lớp `lg` trong <main>, và 1 nếu có bảng nổi (popover) bằng kính (mỗi lúc mở một bảng);
- hiệu ứng lặp vô hạn: số chỗ `infinite` trong CSS của trang, trừ huy hiệu trang chủ (bộ chọn có
  `emblem` hoặc `em-`, ngoại lệ có chủ ý ở GIAO_DIEN.md mục 4).

Vượt ngưỡng thì in dòng VƯỢT và thoát mã 1. Chỉ dùng thư viện chuẩn của Python.
"""
from __future__ import annotations

import argparse
import gzip
import os
import re
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from html.parser import HTMLParser
from urllib.parse import urljoin

sys.dont_write_bytecode = True

MAN = ["", "la-so", "chon-ngay", "lich", "van-khan", "phong-thuy", "tu-dien", "hoi", "hop-tuoi", "nhac-ngay", "mong-diem", "cong-cu", "ve"]
NGOAI_LE_LAP = re.compile(r"emblem|\bem-")
NGUONG = {"html": 60 * 1024, "js": 60 * 1024, "css": 40 * 1024, "kinh": 3, "lap_vo_han": 0}


class DocTrang(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.js: list[str] = []
        self.css: list[str] = []
        self.thanh = 0
        self.kinh_main = 0
        self.bang = 0
        self.noi_tuyen: list[str] = []
        self._main = False

    @property
    def kinh(self) -> int:
        return self.thanh + self.kinh_main + self.bang

    def handle_endtag(self, tag: str) -> None:
        if tag == "main":
            self._main = False

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        a = {k: v or "" for k, v in attrs}
        if tag == "script":
            if a.get("src"):
                self.js.append(a["src"])
            else:
                self.noi_tuyen.append("<script> nội tuyến")
        if tag == "style":
            self.noi_tuyen.append("<style> nội tuyến")
        if tag == "link" and "stylesheet" in a.get("rel", "").split():
            self.css.append(a.get("href", ""))
        if tag == "main":
            self._main = True
        lop = a.get("class", "").split()
        if "lg" in lop:
            if "dock" in lop or "nav-tren" in lop:
                self.thanh = 1
            elif self._main:
                self.kinh_main += 1
            elif "popover" in a:
                self.bang = 1
            else:
                self.kinh_main += 1
        for k in a:
            if k == "style" or k.startswith("on"):
                self.noi_tuyen.append(f"thuộc tính {k}= trên <{tag}>")


def tai(url: str) -> bytes:
    req = urllib.request.Request(url, headers={"Accept-Encoding": "identity"})
    with urllib.request.urlopen(req, timeout=30) as r:  # noqa: S310 (chỉ máy chủ cục bộ hoặc URL người chạy đưa)
        return r.read()


def gz(b: bytes) -> int:
    return len(gzip.compress(b, compresslevel=9, mtime=0))


def cong_trong() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def mo_may_chu(bin_path: str) -> tuple[subprocess.Popen[bytes], str]:
    port = cong_trong()
    env = dict(os.environ)
    env.update({
        "KHK_HOST": "127.0.0.1", "KHK_PORT": str(port), "KHK_GIAO_DIEN": "moi",
        "KHK_DEBUG_CLOCK": "1", "KHK_TEST_NOW": "2026-12-19 08:30",
        "KHK_RATE_PER_MIN": "10000",
    })
    p = subprocess.Popen([bin_path], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    url = f"http://127.0.0.1:{port}/"
    for _ in range(100):
        try:
            tai(url + "api/health")
            return p, url
        except (urllib.error.URLError, ConnectionError):
            time.sleep(0.1)
    p.kill()
    raise SystemExit("khk-web không mở được: " + (p.stderr.read().decode() if p.stderr else ""))


def lap_vo_han(css: str) -> int:
    """Số chỗ `infinite` trong các khối luật, bỏ qua luật của huy hiệu trang chủ."""
    css = re.sub(r"/\*.*?\*/", "", css, flags=re.S)
    n = 0
    for chon, than in re.findall(r"([^{}]+)\{([^{}]*)\}", css):
        if "infinite" in than and not NGOAI_LE_LAP.search(chon):
            n += len(re.findall(r"\binfinite\b", than))
    return n


def kb(n: int) -> str:
    return f"{n / 1024:.1f} KB".replace(".", ",")


def do(goc: str) -> int:
    vuot = 0
    print(f"{'Trang':<12}{'HTML gz':>10}{'JS gz':>10}{'CSS gz':>10}{'Kính':>6}{'Lặp':>5}")
    for man in MAN:
        url = urljoin(goc, man)
        html = tai(url)
        p = DocTrang()
        p.feed(html.decode("utf-8"))
        js = sum(gz(tai(urljoin(url, s))) for s in p.js)
        css_than = [tai(urljoin(url, s)) for s in p.css]
        css = sum(gz(c) for c in css_than)
        lap = sum(lap_vo_han(c.decode("utf-8")) for c in css_than)
        do_duoc = {"html": gz(html), "js": js, "css": css, "kinh": p.kinh, "lap_vo_han": lap}
        print(f"{'/' + man:<12}{kb(do_duoc['html']):>10}{kb(js):>10}{kb(css):>10}{p.kinh:>6}{lap:>5}")
        for k, v in do_duoc.items():
            if v > NGUONG[k]:
                print(f"  VƯỢT {k}: {v} > {NGUONG[k]}")
                vuot += 1
        for x in p.noi_tuyen:
            print(f"  VƯỢT CSP: {x}")
            vuot += 1
    return vuot


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--khk-web", help="tệp chạy khk-web (mở trên cổng trống với KHK_GIAO_DIEN=moi)")
    g.add_argument("--url", help="địa chỉ máy chủ đang chạy KHK_GIAO_DIEN=moi")
    a = ap.parse_args()
    proc = None
    goc = a.url
    if a.khk_web:
        proc, goc = mo_may_chu(a.khk_web)
    try:
        vuot = do(goc.rstrip("/") + "/")
    finally:
        if proc:
            proc.terminate()
            proc.wait(timeout=10)
    if vuot:
        print(f"{vuot} chỗ vượt ngưỡng", file=sys.stderr)
        return 1
    print("Đạt ngân sách.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
