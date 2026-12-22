"""So máy chủ Rust `khk-web` với `web/server.py` qua HTTP: cùng danh sách yêu cầu, cùng biến môi trường.

    cargo build --release -p khk-web --features test-hooks   # trong rust/: cần đồng hồ thử
    python3 -I -B rust/tools/golden_web.py --khk-web rust/target/release/khk-web [--profile ten] [--so-ca 30]
    python3 -I -B rust/tools/golden_web.py --khk-web rust/target/release/khk-web --nhanh  # bộ ca nhỏ
    python3 -I -B rust/tools/golden_web.py --khk-web rust/target/release/khk-web --do     # đo độ trễ
    python3 -I -B rust/tools/golden_web.py --khk-web rust/target/release/khk-web --chup   # ghi bộ mẫu

Mỗi hồ sơ (profile) chạy hai máy chủ trên hai cổng loopback trống với cùng biến KHK_*, gửi cùng các yêu
cầu theo cùng thứ tự rồi so: mã trạng thái, thân (JSON so theo giá trị, như golden.py), và các header
bảo mật, bộ đệm, CORS. Bản Python chạy qua rust/tools/may_chu_gio_thu.py, bản Rust (build với tính năng
`test-hooks`; bản phát hành không có đồng hồ thử) với KHK_DEBUG_CLOCK=1:
cả hai lấy "bây giờ" từ header X-KHK-Test-Now rồi từ KHK_TEST_NOW, nên các đường dẫn theo giờ
(/api/hom-nay, /api/lich-ngay, Văn khấn không kèm ngày) so được. Các API ghép (xem-ngay, lich-thang,
bat-trach, xuat-md, van-khan, phong-thuy) dùng ca sinh sẵn (seed cố định) và bộ ca mẫu của ca_mau.py.
Khác biệt có chủ ý ghi ở docs/rust/KHAC_BIET.md, mục "Máy chủ web".

Mã thoát: 0 khớp hết, 1 có khác biệt, 2 không chạy được.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import random
import tempfile
import socket
import statistics
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Callable

sys.dont_write_bytecode = True
os.environ.setdefault("PYTHONDONTWRITEBYTECODE", "1")
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
STATIC = REPO / "web" / "static"
sys.path.insert(0, str(HERE))
from ca_mau import CA_MAU  # noqa: E402
from golden import _json_chuan, ghi_gz, so_sanh  # noqa: E402

MA = "ma-thu-123"
MON = ["tu-vi", "bat-tu", "lich", "luc-hao", "mai-hoa", "tam-thuc", "trach-nhat", "van-menh"]
GHEP = ["xem-ngay", "lich-thang", "bat-trach", "xuat-md", "van-khan", "phong-thuy"]
# Bản chữ của các môn: (môn, format, khóa bộ ca mẫu).
BAN_CHU = [("luc-hao", "text", "luc-hao-text"), ("mai-hoa", "text", "mai-hoa-text"),
           ("trach-nhat", "text", "trach-nhat-text"), ("van-menh", "md", "van-menh-md")]
GIO_THU = "2026-12-19 10:30"  # "bây giờ" mặc định của cả hai máy chủ (giờ Việt Nam)
LENH_PY = [sys.executable, "-B", str(HERE / "may_chu_gio_thu.py")]
VI_DU = {
    "tu-vi": {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026},
    "bat-tu": {"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026},
    "lich": {"action": "pillars", "birth_time": "1990-05-15 14:30", "utc_offset": 7},
    "luc-hao": {"question": "Hỏi việc", "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8],
                "useful": "妻財"},
    "mai-hoa": {"question": "Hỏi việc", "method": "time", "cast_time": "2026-11-22 09:30"},
    "tam-thuc": {"system": "qimen", "time": "2026-11-22 09:30"},
    "trach-nhat": {"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-31", "top_n": 5},
    "van-menh": {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026},
    "xem-ngay": {"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2027-01-15",
                 "people": [{"name": "Lan", "birth_date": "1996-03-10", "role": "co_dau"},
                            {"name": "Minh", "birth_date": "1994-07-01", "role": "chu_re"}]},
    "lich-thang": {"year": 2026, "month": 12},
    "bat-trach": {"year": 1990, "gender": "nam"},
    "xuat-md": {"kind": "la-so", "input": {"calendar_type": "solar", "birth_time": "1990-05-15 14:30",
                                           "gender": "nam", "query_year": 2026}},
    "van-khan": {"bai": "giao_thua"},
    "phong-thuy": {"action": "toa_huong", "huong": 0},
}
HEADER_SO = ["content-type", "cache-control", "etag", "location", "connection", "vary",
             "access-control-allow-origin", "access-control-allow-methods", "access-control-allow-headers",
             "access-control-max-age", "x-content-type-options", "referrer-policy", "content-security-policy",
             "permissions-policy", "cross-origin-opener-policy", "cross-origin-resource-policy", "x-robots-tag",
             "strict-transport-security"]

HO_SO: dict[str, dict[str, str]] = {
    # Cấu hình mặc định; số yêu cầu giữ dưới giới hạn mặc định (240 / phút, 30 phép tính / phút).
    "mac-dinh": {},
    # Mã truy cập, đường dẫn con, CORS, sau proxy (mỗi nhóm yêu cầu một IP riêng qua X-Real-IP).
    "bao-ve": {"KHK_TOKEN": MA, "KHK_BASE_PATH": "/khk/", "KHK_CORS_ORIGINS": "https://a.example, https://b.example/",
               "KHK_TRUST_PROXY": "1", "KHK_CLIENT_IP_HEADER": "CF-Connecting-IP",
               "KHK_FRAME_ANCESTORS": "'self' https://a.example", "KHK_AUTH_MAX_FAILS": "3",
               "KHK_AUTH_GLOBAL_MAX_FAILS": "8", "KHK_COMPUTE_PER_MIN": "1000", "KHK_COMPUTE_GLOBAL_PER_MIN": "1000",
               # Rust đọc trang tĩnh từ đĩa thay cho bản nhúng (Python không dùng biến này).
               "KHK_STATIC_DIR": str(STATIC)},
    # Giới hạn nhỏ để thấy 429 / 503 theo đúng thứ tự.
    "gioi-han": {"KHK_TRUST_PROXY": "1", "KHK_RATE_PER_MIN": "6", "KHK_COMPUTE_PER_MIN": "3",
                 "KHK_COMPUTE_GLOBAL_PER_MIN": "5"},
    # Nhiều ca của bộ ca mẫu qua API (giới hạn nới rộng).
    "nhieu-ca": {"KHK_RATE_PER_MIN": "100000", "KHK_COMPUTE_PER_MIN": "100000",
                 "KHK_COMPUTE_GLOBAL_PER_MIN": "100000"},
    # Trần kết nối và thời gian chờ socket.
    "ket-noi": {"KHK_MAX_CONNECTIONS": "2", "KHK_IO_TIMEOUT_S": "1"},
    # API ghép, thẻ Hôm nay, lịch ngày với nhiều ca sinh sẵn (giới hạn nới rộng).
    "ghep": {"KHK_RATE_PER_MIN": "100000", "KHK_COMPUTE_PER_MIN": "100000", "KHK_COMPUTE_GLOBAL_PER_MIN": "100000"},
    # Thẻ Hôm nay đọc từ tệp tính sẵn (KHK_HOM_NAY_FILE; tệp tạm, golden_web ghi trước mỗi yêu cầu).
    "hom-nay-tep": {"KHK_HOM_NAY_FILE": "<tep>"},
}


@dataclass
class YeuCau:
    nhan: str
    method: str
    path: str
    headers: dict[str, str] = field(default_factory=dict)
    body: bytes | None = None
    truoc: Callable[[], None] | None = None  # chạy trước khi gửi (ví dụ ghi tệp KHK_HOM_NAY_FILE)
    chi_status: bool = False  # khác biệt đã biết: chỉ so mã trạng thái (KHAC_BIET.md, Máy chủ web)
    api_mon: bool = False  # kết quả của một môn: so như golden.py
    tep: str | bytes | None = None  # nội dung `truoc` ghi vào KHK_HOM_NAY_FILE (None: xóa tệp), cho --chup
    json_ngoai_chuan: bool = False  # Python đọc được, Rust trả JSON_INVALID (KHAC_BIET.md, Máy chủ web)


@dataclass
class TraLoi:
    status: int
    headers: dict[str, str]
    body: bytes


def cong_trong() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def gui(port: int, yc: YeuCau, timeout: float = 60) -> TraLoi:
    """Gửi một yêu cầu HTTP/1.1 thô (không thêm `Connection: close` để không đổi cách máy chủ trả lời)."""
    h = {"Host": f"127.0.0.1:{port}", **yc.headers}
    if yc.body is not None and not any(k.lower() in ("content-length", "transfer-encoding") for k in h):
        h["Content-Length"] = str(len(yc.body))
    dau = f"{yc.method} {yc.path} HTTP/1.1\r\n" + "".join(f"{k}: {v}\r\n" for k, v in h.items()) + "\r\n"
    with socket.create_connection(("127.0.0.1", port), timeout=timeout) as s:
        s.sendall(dau.encode("latin-1") + (yc.body or b""))
        buf = b""
        while b"\r\n\r\n" not in buf:
            phan = s.recv(65536)
            if not phan:
                raise ConnectionError(f"{yc.nhan}: máy chủ đóng kết nối trước khi trả lời")
            buf += phan
        dau_tl, _, than = buf.partition(b"\r\n\r\n")
        dong = dau_tl.decode("latin-1").split("\r\n")
        status = int(dong[0].split()[1])
        headers: dict[str, str] = {}
        for d in dong[1:]:
            k, _, v = d.partition(":")
            headers.setdefault(k.strip().lower(), v.strip())
        if yc.method == "HEAD" or status in (204, 304):
            return TraLoi(status, headers, b"")
        if "content-length" in headers:
            n = int(headers["content-length"])
            while len(than) < n:
                phan = s.recv(65536)
                if not phan:
                    break
                than += phan
            return TraLoi(status, headers, than[:n])
        while True:
            phan = s.recv(65536)
            if not phan:
                return TraLoi(status, headers, than)
            than += phan


class MayChu:
    def __init__(self, ten: str, lenh: list[str], env: dict[str, str]):
        self.ten, self.port = ten, cong_trong()
        e = {k: v for k, v in os.environ.items() if not k.startswith("KHK_")}
        e["KHK_TEST_NOW"] = GIO_THU
        if ten == "rust":
            e["KHK_DEBUG_CLOCK"] = "1"
        e.update(env)
        # So với web/server.py, nên máy chủ Rust chạy giao diện cũ (mặc định của khk-web là giao diện mới).
        e.setdefault("KHK_GIAO_DIEN", "cu")
        e.update({"KHK_PORT": str(self.port), "KHK_HOST": "127.0.0.1", "PYTHONDONTWRITEBYTECODE": "1"})
        self.proc = subprocess.Popen(lenh, cwd=REPO, env=e, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        han = time.monotonic() + 20
        while time.monotonic() < han:
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=1):
                    return
            except OSError:
                if self.proc.poll() is not None:
                    raise RuntimeError(f"{ten} dừng: {self.proc.stderr.read().decode()[:500]}")
                time.sleep(0.05)
        raise RuntimeError(f"{ten} không mở cổng {self.port}")

    def dung(self) -> str:
        self.proc.terminate()
        try:
            _, err = self.proc.communicate(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            _, err = self.proc.communicate()
        return err.decode("utf-8", "replace")


def _json(b: bytes):
    try:
        return json.loads(b.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        return None


def so(yc: YeuCau, py: TraLoi, rs: TraLoi) -> tuple[str, list[str]]:
    """Trả (loại, khác biệt): loại là "khop", "da-biet" hoặc "khac"."""
    khac: list[str] = []
    pj, rj = _json(py.body), _json(rs.body)
    if py.status == 500 and isinstance(pj, dict) and pj.get("error", {}).get("code") == "CLI_FAILED":
        # CLI Python sập trên ca này (gọi thẳng hoặc qua API ghép); Rust phải trả INPUT_INVALID
        # (KHAC_BIET.md, Máy chủ web).
        ok = rs.status == 422 and isinstance(rj, dict) and rj.get("error", {}).get("code") == "INPUT_INVALID"
        return ("da-biet", []) if ok else ("khac", [f"Python sập (CLI_FAILED), Rust trả {rs.status}"])
    if yc.json_ngoai_chuan:
        ok = rs.status == 400 and isinstance(rj, dict) and rj.get("error", {}).get("code") == "JSON_INVALID"
        return ("da-biet", []) if ok else ("khac", [f"Rust phải trả JSON_INVALID, trả {rs.status}"])
    if py.status != rs.status:
        khac.append(f"status {py.status} ≠ {rs.status}")
    if yc.chi_status:
        return ("da-biet", []) if not khac else ("khac", khac)
    if "json" in py.headers.get("content-type", "") and pj is not None:
        khac += so_sanh(pj, rj) if yc.api_mon else ([] if pj == rj else [f"thân JSON khác: {str(pj)[:150]} ≠ {str(rj)[:150]}"])
    elif py.body != rs.body:
        khac.append(f"thân khác ({len(py.body)} ≠ {len(rs.body)} byte)")
    elif py.status not in (204, 304):
        # Thân không phải JSON giống nhau: Content-Length cũng phải giống (kể cả HEAD). 204 và 304 không
        # có thân; Content-Length của chúng khác nhau có chủ ý (KHAC_BIET.md, Máy chủ web).
        if py.headers.get("content-length") != rs.headers.get("content-length"):
            khac.append(f"content-length {py.headers.get('content-length')} ≠ {rs.headers.get('content-length')}")
    for h in HEADER_SO:
        if py.headers.get(h) != rs.headers.get(h):
            khac.append(f"header {h}: {py.headers.get(h)!r} ≠ {rs.headers.get(h)!r}")
    return ("khac" if khac else "khop"), khac


# ---------------------------------------------------------------- danh sách yêu cầu

def _tep_tinh() -> list[str]:
    return sorted("/" + p.relative_to(STATIC).as_posix() for p in STATIC.rglob("*") if p.is_file())


def _post(nhan: str, path: str, payload, headers: dict[str, str] | None = None, **kw) -> YeuCau:
    body = payload if isinstance(payload, bytes) else (
        payload.encode("utf-8") if isinstance(payload, str) else json.dumps(payload, ensure_ascii=False).encode())
    h = {"Content-Type": "application/json", **(headers or {})}
    return YeuCau(nhan, "POST", path, h, body, **kw)


def _get_loi(pre: str = "", h: dict[str, str] | None = None) -> list[YeuCau]:
    """Đường dẫn lạ, phương thức lạ (không tốn lượt tính)."""
    h = h or {}
    ds = [YeuCau(f"GET {p}", "GET", pre + p, dict(h)) for p in
          ["/", "/index.html", "/khong-co", "/../server.py", "/%2e%2e/server.py", "/assets/../index.html",
           "/api", "/api/", "/api/khong-co", "/api/bat-tu", "/api/bat-tu/", "/api/trach-nhat", "/api/van-menh",
           "/fonts", "/app.js?v=1#x", "/APP.JS", "/app%2Ejs", "/index.html/", "/khong-co/../app.js",
           "/./fonts/./OFL-Lexend.txt", "/fonts//OFL-Lexend.txt"]]
    ds += [YeuCau("GET //api/health", "GET", "//api/health", dict(h)),
           YeuCau("GET //app.js", "GET", "//app.js", dict(h)),
           YeuCau("GET có thân", "GET", pre + "/api/health", {**h, "Content-Length": "3"}, b"abc"),
           YeuCau("PUT", "PUT", pre + "/api/bat-tu", dict(h), b"{}"),
           YeuCau("DELETE", "DELETE", pre + "/", dict(h))]
    for p in ("/api/hom-nay", "/api/lich-ngay", "/api/trach-nhat/actions", "/api/xem-ngay/roles",
              "/api/hom-nay/", "/api/lich-ngay?x=1", "/api/xem-ngay", "/api/xem-ngay/roles/"):
        ds.append(YeuCau(f"GET {p}", "GET", pre + p, dict(h)))
    ds.append(YeuCau("HEAD /api/hom-nay", "HEAD", pre + "/api/hom-nay", dict(h)))
    return ds


def _loi_chung(pre: str = "", h: dict[str, str] | None = None) -> list[YeuCau]:
    """Đường dẫn lạ, sai định dạng, sai thân yêu cầu."""
    h = h or {}
    ds = _get_loi(pre, h)
    ds += [_post("POST /khong-api", pre + "/index.html", {}, h),
           _post("POST môn lạ", pre + "/api/khong-co", {}, h),
           _post("POST /api/health", pre + "/api/health", {}, h),
           _post("POST thiếu Content-Type", pre + "/api/bat-tu", {}, {**h, "Content-Type": ""}),
           _post("POST text/plain", pre + "/api/bat-tu", {}, {**h, "Content-Type": "text/plain"}),
           _post("POST JSON hoa", pre + "/api/lich/", VI_DU["lich"], {**h, "Content-Type": " APPLICATION/JSON ; charset=utf-8"}),
           _post("POST thân rỗng", pre + "/api/bat-tu", b"", h),
           _post("POST JSON hỏng", pre + "/api/bat-tu", b"{", h),
           _post("POST không UTF-8", pre + "/api/bat-tu", b"\xff\xfe", h),
           _post("POST mảng", pre + "/api/bat-tu", [], h),
           _post("POST null", pre + "/api/bat-tu", b"null", h),
           _post("POST quá 64 KB", pre + "/api/bat-tu", b" " * (64 * 1024 + 1), h),
           _post("POST vừa 64 KB", pre + "/api/lich", b"{}" + b" " * (64 * 1024 - 2), h, api_mon=True),
           _post("POST dumps quá 64 KB", pre + "/api/lich", {"x": list(range(14000))}, h),
           _post("POST format xml", pre + "/api/bat-tu?format=xml", VI_DU["bat-tu"], h),
           _post("POST format rỗng", pre + "/api/bat-tu?format=", VI_DU["bat-tu"], h, api_mon=True),
           _post("POST format json,text", pre + "/api/luc-hao?format=json&format=text", VI_DU["luc-hao"], h, api_mon=True),
           _post("POST query_year 1899", pre + "/api/tu-vi", {**VI_DU["tu-vi"], "query_year": 1899}, h),
           _post("POST query_year 2100.5", pre + "/api/bat-tu", {**VI_DU["bat-tu"], "query_year": 2100.5}, h),
           _post("POST query_year true", pre + "/api/bat-tu", {**VI_DU["bat-tu"], "query_year": True}, h, api_mon=True),
           _post("POST Content-Length chữ", pre + "/api/bat-tu", b"{}", {**h, "Content-Length": "abc"}, chi_status=True),
           _post("POST Content-Length âm", pre + "/api/bat-tu", b"", {**h, "Content-Length": "-1"}, chi_status=True),
           _post("POST chunked", pre + "/api/bat-tu", b"2\r\n{}\r\n0\r\n\r\n", {**h, "Transfer-Encoding": "chunked"}),
           _post("POST NaN", pre + "/api/bat-tu", b'{"query_year": NaN}', h, json_ngoai_chuan=True),
           _post("POST số quá lớn", pre + "/api/bat-tu", b'{"query_year": 1e400}', h, json_ngoai_chuan=True),
           _post("POST surrogate lẻ", pre + "/api/lich", b'{"action": "pillars", "x": "\\ud800"}', h,
                 json_ngoai_chuan=True),
           _post("POST lồng 200 tầng", pre + "/api/lich", b'{"x": ' + b"[" * 200 + b"]" * 200 + b"}", h,
                 json_ngoai_chuan=True),
           ]
    for m in GHEP:
        ds.append(_post(f"POST {m} {{}}", pre + f"/api/{m}", {}, h))
        ds.append(_post(f"POST {m} mảng", pre + f"/api/{m}/", [1], h))
        ds.append(_post(f"POST {m} ví dụ ?format=text", pre + f"/api/{m}?format=text", VI_DU[m], h))
    for m, fmt, _ in BAN_CHU:
        ds.append(_post(f"POST {m} {fmt}", pre + f"/api/{m}?format={fmt}", VI_DU[m], h, api_mon=True))
        ds.append(_post(f"POST {m} {fmt} {{}}", pre + f"/api/{m}?format={fmt}", {}, h, api_mon=True))
    for m, fmt in [("bat-tu", "text"), ("van-menh", "text"), ("trach-nhat", "md"), ("luc-hao", "md"),
                   ("tu-vi", "md"), ("lich", "text")]:
        ds.append(_post(f"POST {m} {fmt} (không có)", pre + f"/api/{m}?format={fmt}", VI_DU[m], h, api_mon=True))
    return ds


def ds_mac_dinh(py_port: int) -> list[YeuCau]:
    ds = [YeuCau("GET /api/health", "GET", "/api/health"), YeuCau("HEAD /api/health", "HEAD", "/api/health"),
          YeuCau("GET /api/mon", "GET", "/api/mon")]
    for p in _tep_tinh():
        ds.append(YeuCau(f"GET {p}", "GET", p))
    for p in ["/", "/app.js", "/assets/brand/" + next(iter(sorted(os.listdir(STATIC / "assets/brand"))))]:
        ds.append(YeuCau(f"HEAD {p}", "HEAD", p))
        etag = gui(py_port, YeuCau("etag", "GET", p)).headers["etag"]
        for nhan, inm in [("khớp", etag), ("W/", "W/" + etag), ("*", "*"), ("danh sách", f'"x", {etag}'),
                          ("không khớp", '"khac"')]:
            ds.append(YeuCau(f"GET {p} If-None-Match {nhan}", "GET", p, {"If-None-Match": inm}))
        ds.append(YeuCau(f"HEAD {p} If-None-Match", "HEAD", p, {"If-None-Match": etag}))
    for m in MON + GHEP:
        ds.append(_post(f"POST {m} ví dụ", f"/api/{m}", VI_DU[m], api_mon=m in MON))
        ds.append(_post(f"POST {m} ví dụ (bộ đệm)", f"/api/{m}", VI_DU[m], api_mon=m in MON))
    ds += [YeuCau("OPTIONS không Origin", "OPTIONS", "/api/bat-tu"),
           YeuCau("OPTIONS Origin lạ", "OPTIONS", "/api/bat-tu", {"Origin": "https://la.example"}),
           YeuCau("GET Origin lạ", "GET", "/api/health", {"Origin": "https://la.example"})]
    ds += _get_loi()
    return ds


def ds_bao_ve(py_port: int) -> list[YeuCau]:
    dung = {"Authorization": f"Bearer {MA}", "X-Real-IP": "10.0.0.1"}
    ds = [YeuCau("GET /khk", "GET", "/khk"), YeuCau("GET /khk?a=1&b", "GET", "/khk?a=1&b"),
          YeuCau("HEAD /khk", "HEAD", "/khk"), YeuCau("GET /khk/", "GET", "/khk/"),
          YeuCau("GET /khkx", "GET", "/khkx"), YeuCau("POST /khk", "POST", "/khk", {"Content-Type": "application/json"}, b"{}"),
          YeuCau("GET /khk/api/health", "GET", "/khk/api/health"), YeuCau("GET /api/health", "GET", "/api/health"),
          YeuCau("GET /khk/api/mon thiếu mã", "GET", "/khk/api/mon", {"X-Real-IP": "10.0.0.2"}),
          YeuCau("GET /khk/api/mon Bearer", "GET", "/khk/api/mon", dung),
          YeuCau("GET /khk/api/mon bearer thường", "GET", "/khk/api/mon",
                 {"authorization": f"bearer   {MA}  ", "X-Real-IP": "10.0.0.1"}),
          YeuCau("GET /khk/api/mon ?token", "GET", f"/khk/api/mon?token={MA}", {"X-Real-IP": "10.0.0.1"}),
          YeuCau("GET /khk/api/mon ?token mã hóa", "GET", "/khk/api/mon?token=ma%2Dthu-123&x", {"X-Real-IP": "10.0.0.1"}),
          YeuCau("GET /khk/api/mon Bearer rỗng + ?token", "GET", f"/khk/api/mon?token={MA}",
                 {"Authorization": "Basic abc", "X-Real-IP": "10.0.0.1"}),
          YeuCau("GET Bearer rỗng + ?token", "GET", f"/khk/api/mon?token={MA}",
                 {"Authorization": "Bearer ", "X-Real-IP": "10.0.0.1"}),
          YeuCau("GET /khk/app.js", "GET", "/khk/app.js", {"Origin": "https://a.example"}),
          YeuCau("GET /khk/assets/ Origin", "GET", "/khk/assets/brand/" + sorted(os.listdir(STATIC / "assets/brand"))[0],
                 {"Origin": "https://a.example"}),
          YeuCau("GET health Origin được phép", "GET", "/khk/api/health", {"Origin": "https://a.example"}),
          YeuCau("GET health Origin có /", "GET", "/khk/api/health", {"Origin": "https://b.example//"}),
          YeuCau("GET health Origin lạ", "GET", "/khk/api/health", {"Origin": "https://c.example"}),
          YeuCau("OPTIONS được phép", "OPTIONS", "/khk/api/bat-tu", {"Origin": "https://a.example"}),
          YeuCau("OPTIONS có thân", "OPTIONS", "/khk/api/bat-tu", {"Origin": "https://b.example", "Content-Length": "2"}, b"{}"),
          YeuCau("OPTIONS lạ", "OPTIONS", "/khk/api/bat-tu", {"Origin": "https://c.example"}),
          YeuCau("HSTS https", "GET", "/khk/api/health", {"X-Forwarded-Proto": "HTTPS"}),
          YeuCau("HSTS http", "GET", "/khk/api/health", {"X-Forwarded-Proto": "http"}),
          ]
    for m in MON + GHEP:
        ds.append(_post(f"POST {m}", f"/khk/api/{m}", VI_DU[m], {**dung, "Origin": "https://a.example"},
                        api_mon=m in MON))
    for p in ("/khk/api/hom-nay", "/khk/api/lich-ngay", "/khk/api/trach-nhat/actions", "/khk/api/xem-ngay/roles"):
        ds.append(YeuCau(f"GET {p} không mã", "GET", p, {"X-Real-IP": "10.0.5.1"}))
        ds.append(YeuCau(f"GET {p} có mã", "GET", p, dung))
    ds += _loi_chung("/khk", dung)
    # Khóa theo IP: 3 lần sai thì khóa, mã đúng cũng bị từ chối; IP khác vẫn vào được.
    for i in range(4):
        ds.append(YeuCau(f"sai mã lần {i + 1}", "GET", "/khk/api/mon",
                         {"Authorization": "Bearer sai", "X-Real-IP": "10.0.1.1"}))
    ds.append(YeuCau("mã đúng khi bị khóa", "GET", "/khk/api/mon", {"Authorization": f"Bearer {MA}", "X-Real-IP": "10.0.1.1"}))
    ds.append(YeuCau("POST khi bị khóa", "POST", "/khk/api/bat-tu",
                     {"Authorization": f"Bearer {MA}", "X-Real-IP": "10.0.1.1", "Content-Type": "application/json"}, b"{}"))
    ds.append(YeuCau("IPv6 cùng /64 sai mã", "GET", "/khk/api/mon", {"Authorization": "Bearer sai", "CF-Connecting-IP": "2001:db8::1"}))
    ds.append(YeuCau("IP khác vẫn vào", "GET", "/khk/api/mon", {"Authorization": f"Bearer {MA}", "X-Real-IP": "10.0.2.1"}))
    # Khóa chung: tổng số lần sai của nhiều IP; IP đã nhập đúng (10.0.0.1) vẫn vào.
    for i in range(6):
        ds.append(YeuCau(f"sai mã IP {i}", "GET", f"/khk/api/mon?token=sai{i}",
                         {"X-Forwarded-For": f"1.1.1.1, 10.0.3.{i}"}))
    ds += [YeuCau("khóa chung: IP mới", "GET", "/khk/api/mon", {"Authorization": f"Bearer {MA}", "X-Real-IP": "10.0.4.1"}),
           YeuCau("khóa chung: IP quen", "GET", "/khk/api/mon", dung),
           YeuCau("khóa chung: health", "GET", "/khk/api/health", {"X-Real-IP": "10.0.4.1"})]
    return ds


def ds_gioi_han(py_port: int) -> list[YeuCau]:
    ds = []
    # 6 yêu cầu / phút mỗi IP: lần 7 bị chặn (cả tệp tĩnh).
    for i in range(8):
        ds.append(YeuCau(f"GET lần {i + 1}", "GET", "/app.js", {"X-Real-IP": "10.1.0.1"}))
    # IPv6 gom theo /64: hai địa chỉ chung một thùng.
    for i in range(4):
        ds.append(YeuCau(f"IPv6 ::{i}", "GET", "/api/health", {"X-Real-IP": f"2001:db8:0:1::{i}"}))
        ds.append(YeuCau(f"IPv6 ::{i}b", "GET", "/api/health", {"X-Real-IP": f"2001:db8:0:1::{i + 100}"}))
    ds.append(YeuCau("IPv4 trong IPv6", "GET", "/api/health", {"X-Real-IP": "::ffff:10.1.0.1"}))
    for i in range(7):
        ds.append(YeuCau(f"IPv6 có vùng {i}", "GET", "/api/health", {"X-Real-IP": f"fe80::{i + 1}%eth{i}"}))
    # POST tính 2 lần giới hạn chung + 1 lần giới hạn tính; 3 phép tính / phút mỗi IP.
    for i in range(4):
        ds.append(_post(f"POST tính lần {i + 1}", "/api/lich", {**VI_DU["lich"], "utc_offset": 7 + i},
                        {"X-Real-IP": f"10.1.1.{i // 2}"}, api_mon=True))
    # Trần chung 5 phép tính / phút: đã dùng 4; bộ đệm không tính vào trần chung.
    for i in range(4):
        ds.append(_post(f"POST trần chung {i + 1}", "/api/bat-tu", VI_DU["bat-tu"] if i % 2 else
                        {**VI_DU["bat-tu"], "query_year": 2000 + i}, {"X-Real-IP": f"10.1.2.{i}"}, api_mon=True))
    ds.append(_post("POST bộ đệm khi đầy trần", "/api/lich", VI_DU["lich"] | {"utc_offset": 7},
                    {"X-Real-IP": "10.1.3.1"}, api_mon=True))
    return ds


def _chon(ca: list, so_ca: int) -> list[tuple[int, object]]:
    buoc = max(1, len(ca) // so_ca)
    return [(i * buoc, c) for i, c in enumerate(ca[::buoc][:so_ca])]


def _post_ca(nhan: str, path: str, c, **kw) -> YeuCau:
    """Một ca của bộ ca mẫu; ca là chuỗi JSON ngoài chuẩn (NaN, Infinity) thì Rust trả JSON_INVALID."""
    ngoai = isinstance(c, str) and not _json_chuan(c) and _json_doc_duoc(c)
    return _post(nhan, path, c, json_ngoai_chuan=ngoai, **kw)


def _json_doc_duoc(s: str) -> bool:
    try:
        json.loads(s)
    except ValueError:
        return False
    return True


def ds_nhieu_ca(py_port: int, so_ca: int) -> list[YeuCau]:
    ds = _loi_chung()
    for m in MON:
        for i, c in _chon(CA_MAU[m](), so_ca):
            ds.append(_post_ca(f"{m} ca {i}", f"/api/{m}", c, api_mon=True))
    for m, fmt, khoa in BAN_CHU:
        ca = CA_MAU[khoa]()
        if khoa == "trach-nhat-text":
            ca = [c["stdin"] for c in ca if c["argv"] == ["--input", "-", "--format", "text"]]
        for i, c in _chon(ca, so_ca):
            ds.append(_post_ca(f"{khoa} ca {i}", f"/api/{m}?format={fmt}", c, api_mon=True))
    return ds


# ---------------------------------------------------------------- API ghép, Hôm nay, lịch ngày

CHI = "子丑寅卯辰巳午未申酉戌亥"
CAN = "甲乙丙丁戊己庚辛壬癸"


def _gio(t: str) -> dict[str, str]:
    """Header đặt "bây giờ" (giờ Việt Nam) cho cả hai máy chủ."""
    return {"X-KHK-Test-Now": t}


def _can_chi(y: int) -> str:
    return CAN[(y - 4) % 10] + CHI[(y - 4) % 12]


def _ngay_ngau(rng: random.Random, lo: int, hi: int) -> str:
    from datetime import date, timedelta
    dau = date(lo, 1, 1)
    return (dau + timedelta(days=rng.randrange((date(hi, 12, 31) - dau).days + 1))).isoformat()


def _ca_xem_ngay(rng: random.Random, actions: list[str], roles: dict, n: int) -> list[object]:
    """Mọi việc của Trạch Nhật (người, vai, khoảng ngày, tọa hướng ngẫu nhiên), mọi vai của ROLES, đầu vào sai."""
    from datetime import date, timedelta
    ca: list[object] = []

    def nguoi(vai: list[dict], k: int) -> list[dict]:
        out = []
        for _ in range(k):
            r = rng.choice(vai + [{"key": ""}, {"key": None}])
            p = {"name": rng.choice(["Lan", "Minh", "", None, "  Hà  ", "Lan", "x" * 50]),
                 "birth_date": _ngay_ngau(rng, 1900, 2030), "role": r["key"]}
            if rng.random() < 0.1:
                del p["name"]
            out.append(p)
        return out

    def khoang() -> tuple[str, str]:
        dau = date(rng.randint(1901, 2099), rng.randint(1, 12), rng.randint(1, 28))
        return dau.isoformat(), (dau + timedelta(days=rng.choice([0, 3, 14, 30, 45]))).isoformat()

    for act in actions[: max(n, 1)] if n < len(actions) else actions:
        vai = roles["roles"].get(act, roles["default"])
        s, e = khoang()
        pl: dict = {"action": act, "start_date": s, "end_date": e, "people": nguoi(vai, rng.choice([0, 1, 2, 3]))}
        if rng.random() < 0.3:
            pl["site"] = {"sitting_branch": rng.choice(CHI)}
            if rng.random() < 0.5:
                pl["site"]["facing_branch"] = rng.choice(CHI)
        ca.append(pl)
    # Mọi vai của từng việc trong ROLES, cùng lúc (tên trùng, người mượn tuổi cùng chủ nhà).
    for act, vai in roles["roles"].items():
        s, e = khoang()
        ca.append({"action": act, "start_date": s, "end_date": e,
                   "people": [{"name": "Lan", "birth_date": _ngay_ngau(rng, 1940, 2010), "role": r["key"]} for r in vai]})
        ca.append({"action": act, "start_date": s, "end_date": e,
                   "people": [{"birth_date": _ngay_ngau(rng, 1901, 1967), "role": r["key"]} for r in vai[:2]]})
    ca += [
        {"action": "嫁娶", "start_date": "1901-01-01", "end_date": "1901-02-15", "people": []},
        {"action": "嫁娶", "start_date": "2100-11-20", "end_date": "2100-12-31", "people": None},
        {"action": "嫁娶", "start_date": "2025-12-31", "end_date": "2026-02-20",
         "people": [{"name": "A", "birth_date": "1985-02-19", "role": "co_dau"}]},
        {"action": "嫁娶", "start_date": "2026-01-01"},
        {"action": "嫁娶", "start_date": "2026-13-01", "end_date": "2026-12-01"},
        {"action": "嫁娶", "start_date": "2026-02-01", "end_date": "2026-01-01"},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2027-02-05"},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2027-02-04"},
        {"action": "嫁娶", "start_date": 20260101, "end_date": "2026W031", "people": []},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": "x"},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": {"a": 1}},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05",
         "people": [{"birth_date": "1990-01-01"}] * 7},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [1]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"role": []}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"role": {"a": 1}}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"role": "khong_co"}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"role": 5}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"birth_date": "x"}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"birth_date": "1800-01-01"}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"birth_date": "2101-06-01"}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05",
         "people": [{"birth_date": 19900101, "name": 123}, {"birth_date": "1990-W01-1", "name": True}]},
        {"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2026-01-05",
         "people": [{"birth_date": "1961-08-20", "role": "co_dau"}, {"birth_date": "1901-02-18", "role": "chu_re"}]},
        {"action": "khong co", "start_date": "2026-01-01", "end_date": "2026-01-05"},
        {"action": None, "start_date": "2026-01-01", "end_date": "2026-01-05"},
        {"action": 123, "start_date": "2026-01-01", "end_date": "2026-01-05", "people": [{"birth_date": "1990-01-01"}]},
        {"action": "興造動土", "start_date": "2026-03-01", "end_date": "2026-03-20", "site": {"sitting_branch": "子丑"}},
        {"action": "興造動土", "start_date": "2026-03-01", "end_date": "2026-03-20", "site": {"sitting_branch": ""}},
        {"action": "興造動土", "start_date": "2026-03-01", "end_date": "2026-03-20", "site": {"sitting_branch": 5}},
        {"action": "興造動土", "start_date": "2026-03-01", "end_date": "2026-03-20",
         "site": {"sitting_branch": "午", "facing_branch": ""}},
        {"action": "興造動土", "start_date": "2026-03-01", "end_date": "2026-03-20", "site": "x"},
        {"action": "安牀", "start_date": "2026-03-01", "end_date": "2026-03-20", "site": {"sitting_branch": "x"}},
        {"action": "移徙", "start_date": "2026-03-01", "end_date": "2026-03-20",
         "site": {"sitting_branch": "卯", "facing_branch": "酉"}},
    ]
    return ca


def _ca_lich_thang(rng: random.Random, n: int) -> list[object]:
    """Tháng ở hai đầu 1901–2100, tháng có tháng nhuận âm lịch, tháng ngẫu nhiên, đầu vào sai."""
    thang = [(1901, 1), (1901, 2), (2100, 11), (2100, 12), (1967, 12), (1968, 1), (1968, 2), (2020, 5), (2020, 6),
             (2023, 3), (2023, 4), (2025, 7), (2025, 8), (2033, 12), (2034, 1), (1984, 11), (2026, 2), (2026, 12)]
    thang += [(rng.randint(1901, 2100), rng.randint(1, 12)) for _ in range(n)]
    ca: list[object] = [{"year": y, "month": m} for y, m in thang]
    ca += [{"year": 2026, "month": 12}, {"year": 1900, "month": 12}, {"year": 2101, "month": 1},
           {"year": 2026, "month": 0}, {"year": 2026, "month": 13}, {"year": True, "month": 1},
           {"year": 2026.0, "month": 1}, {"year": "2026", "month": 1}, {"year": 2026, "month": 1.5},
           {"year": 2026}, {"month": 3}, {"year": None, "month": None}, {"year": 2026, "month": False}]
    return ca


def _ca_bat_trach(rng: random.Random, buoc: int) -> list[object]:
    """Mọi năm 1864–2100 (hoặc cách `buoc` năm) × hai giới, năm Lập Xuân lệch, giới và năm sai."""
    ca: list[object] = []
    for y in range(1864, 2101, buoc):
        ca.append({"year": y, "gender": "nam"})
        ca.append({"year": y, "gender": "nữ"})
    for y in [1864, 1865, 2099, 2100] + [rng.randint(1864, 2100) for _ in range(20)]:
        g = rng.choice(["nam", "nu"])
        ca.append({"year": y, "gender": g, "year_ganzhi_lichun": _can_chi(y - 1)})
        ca.append({"year": y, "gender": g, "year_ganzhi_lichun": _can_chi(y + 1)})
    ca += [{"year": 1990, "gender": "nam", "year_ganzhi_lichun": _can_chi(1990)},
           {"year": 1990, "gender": "nam", "year_ganzhi_lichun": "甲子"},
           {"year": 1990, "gender": "nam", "year_ganzhi_lichun": 5}]
    for g in [" Nam ", "NỮ", "Nu", "male", "FEMALE", "m", "f", "F ", "x", "", None, 0, 1, [], ["nam"], True]:
        ca.append({"year": 1990, "gender": g})
    ca += [{"year": 1863, "gender": "nam"}, {"year": 2101, "gender": "nam"}, {"year": True, "gender": "nam"},
           {"year": 1990.0, "gender": "nam"}, {"year": "1990", "gender": "nam"}, {"gender": "nam"}, {"year": 1990}]
    return ca


def _ca_xuat_md(rng: random.Random, n: int) -> list[object]:
    """Lá số (từ bộ ca Tử Vi) và quẻ Mai Hoa (từ bộ ca Mai Hoa), có và không Mermaid, đầu vào sai."""
    ca: list[object] = []
    for i, c in _chon([c for c in CA_MAU["tu-vi"]() if isinstance(c, dict)], n):
        inp = dict(c)
        if i % 3 == 0:
            inp["label"] = rng.choice(["Lá số của An", "A|B *x*", "x" * 80, ""])
        ca.append({"kind": "la-so", "input": inp, **({"mermaid": False} if i % 2 else {})})
    for i, c in _chon([c for c in CA_MAU["mai-hoa"]() if isinstance(c, dict)], n):
        ca.append({"kind": "mai-hoa", "input": c, **({"mermaid": False} if i % 2 else {})})
    ca += [{"kind": "la-so", "input": {}}, {"kind": "mai-hoa", "input": {}}, {"kind": "x", "input": {}},
           {"input": {}}, {"kind": "la-so"}, {"kind": "la-so", "input": [1]}, {"kind": ["la-so"], "input": {}},
           {"kind": "mai-hoa", "input": {"question": "Hỏi", "method": "time", "cast_time": "2026-11-22 09:30"},
            "mermaid": "false"},
           {"kind": "mai-hoa", "input": {"question": "Hỏi", "method": "numbers", "numbers": [3, 8],
                                          "cast_time": "2026-11-22 09:30"}, "mermaid": 0},
           {"kind": "la-so", "input": {"calendar_type": "lunar", "birth_time": "1990-04-21 23:30", "gender": "nữ",
                                        "is_leap_month": False, "query_year": 2026, "utc_offset": 7,
                                        "late_zi_rule": "same_day"}},
           # Giờ Tý muộn, "tính sang ngày hôm sau": Bát Tự phải nhận ngày sinh thật, không phải ngày đã cộng.
           {"kind": "la-so", "input": {"calendar_type": "solar", "birth_time": "2000-02-29 23:59", "gender": "nữ",
                                        "query_year": 2026, "utc_offset": 7, "late_zi_rule": "next_day"}},
           {"kind": "la-so", "input": {"calendar_type": "lunar", "birth_time": "1995-08-15 23:15", "gender": "nam",
                                        "is_leap_month": False, "query_year": 2026, "utc_offset": 7,
                                        "late_zi_rule": "next_day"}}]
    return ca


def ds_ghep(py_port: int, so_ca: int, nhanh: bool = False) -> list[YeuCau]:
    rng = random.Random(20261219)
    ds = [YeuCau("GET actions", "GET", "/api/trach-nhat/actions"), YeuCau("GET roles", "GET", "/api/xem-ngay/roles"),
          YeuCau("GET actions (lần 2)", "GET", "/api/trach-nhat/actions")]
    actions = list(_json(gui(py_port, YeuCau("actions", "GET", "/api/trach-nhat/actions")).body)["actions"])
    roles = _json(gui(py_port, YeuCau("roles", "GET", "/api/xem-ngay/roles")).body)
    for i, c in enumerate(_ca_xem_ngay(rng, actions, roles, so_ca if nhanh else len(actions))):
        ds.append(_post(f"xem-ngay ca {i}", "/api/xem-ngay", c))
    for i, c in enumerate(_ca_lich_thang(rng, so_ca // 2)):
        ds.append(_post(f"lich-thang ca {i}", "/api/lich-thang", c))
    for i, c in enumerate(_ca_bat_trach(rng, 7 if nhanh else 1)):
        ds.append(_post(f"bat-trach ca {i}", "/api/bat-trach", c))
    for i, c in enumerate(_ca_xuat_md(rng, max(2, so_ca // 4))):
        ds.append(_post(f"xuat-md ca {i}", "/api/xuat-md", c))
    for m in ("van-khan", "phong-thuy"):
        for i, c in _chon(CA_MAU[m](), so_ca * 4):
            h = {}
            if isinstance(c, dict) and "_today" in c:
                c = dict(c)
                h = _gio(c.pop("_today") + " 12:00")
            ds.append(_post_ca(f"{m} ca {i}", f"/api/{m}", c, headers=h))
    # Văn khấn không kèm ngày: ngày gợi ý theo "bây giờ" (giờ Việt Nam), kể cả lúc 23 giờ.
    for t in ["2026-12-19 06:00", "2027-02-05 23:30", "2027-02-06 00:10", "2030-04-04 23:59"]:
        for b in ("giao_thua", "thanh_minh", "ram_thang_gieng"):
            ds.append(_post(f"van-khan {b} lúc {t}", "/api/van-khan", {"bai": b, "phat": t < "2027"}, _gio(t)))
    # Thẻ Hôm nay: canh giờ (23 giờ sang ngày sau), quanh Tết và Lập Xuân, hai đầu khoảng tính.
    for t in [None, GIO_THU, "2026-12-19 11:59", "2026-12-19 23:10", "2026-12-20 00:59", "2026-12-20 01:00",
              "2024-02-04 16:27", "2025-01-28 23:30", "1968-01-30 12:00", "1901-02-19 05:00",
              "2100-12-30 21:00", "2100-12-31 23:30"][: 5 if nhanh else None]:
        ds.append(YeuCau(f"GET /api/hom-nay lúc {t}", "GET", "/api/hom-nay", _gio(t) if t else {}))
    # Lịch ngày: ETag và If-None-Match, Cache-Control gần nửa đêm, ngày ngoài khoảng.
    etag = gui(py_port, YeuCau("etag", "GET", "/api/lich-ngay")).headers.get("etag", '"x"')
    ds += [YeuCau("GET /api/lich-ngay", "GET", "/api/lich-ngay"),
           YeuCau("GET /api/lich-ngay If-None-Match", "GET", "/api/lich-ngay", {"If-None-Match": etag}),
           YeuCau("GET /api/lich-ngay If-None-Match W/", "GET", "/api/lich-ngay", {"If-None-Match": "W/" + etag}),
           YeuCau("GET /api/lich-ngay If-None-Match lạ", "GET", "/api/lich-ngay", {"If-None-Match": '"khac"'}),
           YeuCau("HEAD /api/lich-ngay", "HEAD", "/api/lich-ngay")]
    for t in ["2026-12-19 23:57", "2026-12-19 23:59:59", "2026-12-20 00:00", "2026-12-31 16:59",
              "1901-01-01 00:00", "2100-12-30 12:00", "2100-12-31 00:00", "1900-12-31 23:59",
              "2023-03-22 08:00"][: 4 if nhanh else None]:
        ds.append(YeuCau(f"GET /api/lich-ngay lúc {t}", "GET", "/api/lich-ngay", _gio(t)))
    return ds


def ds_hom_nay_tep(tep: Path) -> list[YeuCau]:
    """KHK_HOM_NAY_FILE: tệp khớp canh giờ thì trả nguyên tệp, không khớp hoặc hỏng thì tự tính."""
    def ghi(noi_dung: str | None) -> Callable[[], None]:
        def f() -> None:
            if noi_dung is None:
                tep.unlink(missing_ok=True)
            else:
                tep.write_text(noi_dung, encoding="utf-8")
        return f

    def tep_json(slot, ok=True, **kw) -> str:
        return json.dumps({"ok": ok, "slot": slot, "nguon": "tep", **kw}, ensure_ascii=False)

    ca = [("không có tệp", "2026-12-19 10:30", None),
          ("tệp khớp", "2026-12-18 10:30", tep_json({"date": "2026-12-18", "index": 5})),
          ("cùng canh (bộ nhớ)", "2026-12-18 09:00", tep_json({"date": "2026-12-18", "index": 0})),
          ("tệp lệch canh", "2026-12-18 12:30", tep_json({"date": "2026-12-18", "index": 5})),
          ("index 7.0", "2026-12-18 14:00", tep_json({"date": "2026-12-18", "index": 7.0})),
          ("index true", "2026-12-17 01:30", tep_json({"date": "2026-12-17", "index": True})),
          ("23 giờ sang ngày sau", "2026-12-16 23:30", tep_json({"date": "2026-12-17", "index": 0})),
          ("ok false", "2026-12-16 03:00", tep_json({"date": "2026-12-16", "index": 2}, ok=False)),
          ("ok 1", "2026-12-16 05:00", tep_json({"date": "2026-12-16", "index": 3}, ok=1)),
          ("JSON hỏng", "2026-12-16 07:00", "{"),
          ("mảng", "2026-12-15 07:00", "[1, 2]"),
          ("slot chuỗi", "2026-12-15 09:00", tep_json("x")),
          ("slot null", "2026-12-15 11:00", tep_json(None)),
          ("slot rỗng", "2026-12-14 11:00", tep_json({})),
          ("ngày lệch", "2026-12-13 11:00", tep_json({"date": "2026-12-14", "index": 6})),
          ("không UTF-8", "2026-12-12 11:00", "\udcff")]
    ds = []
    for nhan, t, nd in ca:
        f = ghi(nd) if nd != "\udcff" else (lambda: tep.write_bytes(b'{"ok": true, "\xff": 1}'))
        ds.append(YeuCau(f"hom-nay tệp: {nhan}", "GET", "/api/hom-nay", _gio(t), truoc=f,
                         tep=nd if nd != "\udcff" else b'{"ok": true, "\xff": 1}'))
    return ds


def kiem_ket_noi(py: MayChu, rs: MayChu) -> list[str]:
    """Trần kết nối và thời gian chờ socket: hai bên phải cùng hành vi."""
    def thu(port: int) -> tuple[str, str]:
        giu = [socket.create_connection(("127.0.0.1", port), timeout=5) for _ in range(2)]
        time.sleep(0.3)
        ba = socket.create_connection(("127.0.0.1", port), timeout=5)
        try:
            ba.sendall(b"GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n")
            vuot = "đóng" if ba.recv(100) == b"" else "trả lời"
        except OSError:
            vuot = "đóng"
        ba.close()
        dau = time.monotonic()
        try:
            cho = "đóng" if giu[0].recv(100) == b"" else "trả lời"
        except OSError:
            cho = "đóng"
        cho += " sau ~1 giây" if 0.4 < time.monotonic() - dau + 0.3 < 3 else f" sau {time.monotonic() - dau:.1f} giây"
        for s in giu:
            s.close()
        time.sleep(0.3)
        return vuot, cho
    def than_cham(port: int) -> str:
        """Thân yêu cầu gửi thiếu rồi dừng: hết giờ chờ đọc thì trả 500 INTERNAL và đóng."""
        with socket.create_connection(("127.0.0.1", port), timeout=5) as s:
            s.sendall(b"POST /api/lich HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n"
                      b"Content-Length: 10\r\n\r\n{}")
            dau, nhan = time.monotonic(), b""
            while phan := s.recv(65536):
                nhan += phan
        dong = nhan.split(b"\r\n", 1)[0].decode("latin-1")
        ma = (_json(nhan.partition(b"\r\n\r\n")[2]) or {}).get("error", {}).get("code")
        return f"{dong.split(' ')[1] if dong else 'đóng'} {ma} sau {'~1' if time.monotonic() - dau < 3 else '>3'} giây"

    p, r = thu(py.port) + (than_cham(py.port),), thu(rs.port) + (than_cham(rs.port),)
    print(f"  kết nối thứ 3 khi trần là 2: Python {p[0]}, Rust {r[0]}; kết nối im lặng: Python {p[1]}, Rust {r[1]}; "
          f"thân gửi thiếu: Python {p[2]}, Rust {r[2]}")
    return [] if p == r else [f"trần kết nối / chờ socket khác: {p} ≠ {r}"]


def co_dong_ho_thu(khk_web: str) -> bool:
    """Bản khk-web có đồng hồ thử (build với `--features test-hooks`): header X-KHK-Test-Now có tác dụng."""
    mc = MayChu("rust", [khk_web], {})
    try:
        tl = gui(mc.port, YeuCau("hom-nay", "GET", "/api/hom-nay", {"X-KHK-Test-Now": "2001-02-03 10:30"}))
    finally:
        mc.dung()
    j = _json(tl.body)
    return isinstance(j, dict) and isinstance(j.get("slot"), dict) and j["slot"].get("date") == "2001-02-03"


# ---------------------------------------------------------------- chụp bộ mẫu cho test Rust

MAU = REPO / "rust/crates/khk-web/tests/mau"
PHIEN_BAN = (REPO / "skills/khao-huyen-kinh/VERSION").read_text(encoding="utf-8").strip()


class Chup:
    """Đóng băng câu trả lời của khk-web cho các đường dẫn API, để `crates/khk-web/tests/doi_chieu_mau.rs`
    gửi lại và so mà không cần Python.

    Câu trả lời lấy từ một máy chủ chạy giao diện mới (cấu hình đang dùng thật), và chỉ ghi khi giống câu
    trả lời của máy chủ giao diện cũ vừa so khớp với Python. Trang và tệp tĩnh không ghi: giao diện mới có
    test riêng. Hồ sơ gioi-han vẫn giữ các lần tải tệp tĩnh vì chúng tính vào giới hạn, nhưng chỉ so mã."""

    def __init__(self, ten: str, khk_web: str, env: dict[str, str]):
        self.ten, self.goc = ten, env.get("KHK_BASE_PATH", "").rstrip("/")
        # KHK_STATIC_DIR chỉ đổi nơi đọc tệp tĩnh, mà mẫu không ghi tệp tĩnh.
        self.env = {k: v for k, v in env.items() if k != "KHK_STATIC_DIR"}
        self.mc = MayChu("rust", [khk_web], {**self.env, "KHK_GIAO_DIEN": "moi"})
        self.dong: list[dict] = [{"env": {**self.env, "KHK_TEST_NOW": GIO_THU, "KHK_DEBUG_CLOCK": "1"}
                                  | ({"KHK_HOM_NAY_FILE": "<tep>"} if "KHK_HOM_NAY_FILE" in env else {})}]
        self.loi: list[str] = []
        self.bo = 0

    @staticmethod
    def _bam(tl: TraLoi) -> str:
        # Số phiên bản nằm trong thân của health, xuat-md; thay bằng chữ cố định để tăng bản không làm lệch mẫu.
        return hashlib.sha256(tl.body.replace(PHIEN_BAN.encode(), b"<phien-ban>")).hexdigest()[:16]

    def them(self, yc: YeuCau, cu: TraLoi) -> None:
        moi = gui(self.mc.port, yc)
        duong = "/" + yc.path.lstrip("/")
        api = duong.startswith((self.goc + "/api/", "/api/"))
        if not api and self.ten != "gioi-han":
            self.bo += 1
            return
        dau = {h: moi.headers[h] for h in HEADER_SO if h in moi.headers}
        if moi.status != cu.status or (api and (moi.body, dau) != (
                cu.body, {h: cu.headers[h] for h in HEADER_SO if h in cu.headers})):
            self.loi.append(f"{yc.nhan}: giao diện mới trả {moi.status}, giao diện cũ trả {cu.status}, hoặc thân / header khác")
            return
        d: dict = {"nhan": yc.nhan, "pt": yc.method, "dd": yc.path, "h": list(yc.headers.items())}
        for khoa, nd in (("than", yc.body), ("tep", yc.tep)):
            if nd is None:
                continue
            nd = nd if isinstance(nd, bytes) else nd.encode("utf-8")
            try:
                d[khoa] = nd.decode("utf-8")
            except UnicodeDecodeError:
                d[khoa + "_hex"] = nd.hex()
        d["ma"] = moi.status
        if api:
            d |= {"dau": dau, "bam": self._bam(moi)}
        self.dong.append(d)

    def xong(self) -> None:
        ghi_gz(MAU / f"{self.ten}.jsonl.gz", self.dong)
        print(f"  mẫu {self.ten}: {len(self.dong) - 1} yêu cầu, bỏ {self.bo} trang và tệp tĩnh")


def chay_ho_so(ten: str, khk_web: str, so_ca: int, nhanh: bool, bao_cao: list[str], ghi_mau: bool = False) -> bool:
    env = dict(HO_SO[ten])
    tam = tempfile.TemporaryDirectory(prefix="golden-web-")
    tep = Path(tam.name) / "hom_nay.json"
    if env.get("KHK_HOM_NAY_FILE") == "<tep>":
        env["KHK_HOM_NAY_FILE"] = str(tep)
    py = MayChu("python", LENH_PY, env)
    try:
        rs = MayChu("rust", [khk_web], env)
    except BaseException:
        py.dung()
        tam.cleanup()
        raise
    bat_dau = time.monotonic()
    mau: Chup | None = None
    try:
        if ghi_mau and ten != "ket-noi":
            mau = Chup(ten, khk_web, env)
        if ten == "ket-noi":
            khac = kiem_ket_noi(py, rs)
            bao_cao += [f"[{ten}] {k}" for k in khac]
            print(f"golden_web {ten}: {'khớp' if not khac else 'KHÁC'}")
            return not khac
        ds = {"mac-dinh": ds_mac_dinh, "bao-ve": ds_bao_ve, "gioi-han": ds_gioi_han}.get(ten)
        if ds:
            yeu_cau = ds(py.port)
        elif ten == "ghep":
            yeu_cau = ds_ghep(py.port, so_ca, nhanh)
        elif ten == "hom-nay-tep":
            yeu_cau = ds_hom_nay_tep(tep)
        else:
            yeu_cau = ds_nhieu_ca(py.port, so_ca)
        dem = {"khop": 0, "da-biet": 0, "khac": 0}
        for yc in yeu_cau:
            if yc.truoc:
                yc.truoc()
            tl_py, tl_rs = gui(py.port, yc), gui(rs.port, yc)
            gui_cu = (tl_py.status, tl_rs.status)
            loai, khac = so(yc, tl_py, tl_rs)
            dem[loai] += 1
            if mau and not khac:
                mau.them(yc, tl_rs)
            if loai == "da-biet":
                bao_cao.append(f"[{ten}] (đã biết) {yc.nhan}: Python {gui_cu[0]}, Rust {gui_cu[1]}")
            if khac:
                bao_cao.append(f"[{ten}] {yc.nhan}: " + "; ".join(khac[:6]))
        print(f"golden_web {ten}: {dem['khop']}/{len(yeu_cau)} khớp, {dem['da-biet']} khác biệt đã biết, "
              f"{dem['khac']} khác ({time.monotonic() - bat_dau:.0f} giây)")
        if mau and mau.loi:
            bao_cao += [f"[{ten}] {x}" for x in mau.loi]
            return False
        if mau and dem["khac"] == 0:
            mau.xong()
        return dem["khac"] == 0
    finally:
        if mau:
            mau.mc.dung()
        py.dung()
        rs.dung()
        tam.cleanup()


def _phan_vi(xs: list[float], p: float) -> float:
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(round(p * (len(xs) - 1))))]


def do(khk_web: str, n: int) -> None:
    """Độ trễ phía người gọi (yêu cầu tuần tự, KHK_RESULT_CACHE=0): health và bat-tu (giữ kết nối và mỗi yêu
    cầu một kết nối mới), xem-ngay, lich-thang (cùng một tháng: bộ nhớ tháng của lich_thang dùng lại; mỗi yêu
    cầu một tháng khác: tính mới)."""
    import http.client
    env = {**HO_SO["nhieu-ca"], "KHK_RESULT_CACHE": "0"}
    thang = [json.dumps({"year": 1901 + (i * 37) % 200, "month": 1 + (i * 5) % 12}).encode() for i in range(n)]
    phep = [("GET /api/health", "GET", "/api/health", lambda i: None, (True, False)),
            ("POST /api/bat-tu", "POST", "/api/bat-tu", lambda i: json.dumps(VI_DU["bat-tu"]).encode(), (True, False)),
            ("POST /api/xem-ngay", "POST", "/api/xem-ngay",
             lambda i: json.dumps(VI_DU["xem-ngay"], ensure_ascii=False).encode(), (True,)),
            ("POST /api/lich-thang", "POST", "/api/lich-thang", lambda i: json.dumps(VI_DU["lich-thang"]).encode(),
             (True,)),
            ("POST /api/lich-thang (tháng mới)", "POST", "/api/lich-thang", lambda i: thang[i], (True,))]
    for ten, lenh in [("python", [sys.executable, "-B", "web/server.py"]), ("rust", [khk_web])]:
        mc = MayChu(ten, lenh, env)
        try:
            for nhan, method, path, than, kieu_giu in phep:
                for giu in kieu_giu:
                    c = http.client.HTTPConnection("127.0.0.1", mc.port, timeout=120)
                    t = []
                    for i in range(n):
                        dau = time.perf_counter()
                        c.request(method, path, body=than(i), headers={"Content-Type": "application/json"})
                        r = c.getresponse()
                        r.read()
                        t.append((time.perf_counter() - dau) * 1000)
                        assert r.status == 200, (nhan, r.status)
                        if not giu:
                            c.close()
                            c = http.client.HTTPConnection("127.0.0.1", mc.port, timeout=120)
                    c.close()
                    kieu = "giữ kết nối" if giu else "kết nối mới"
                    print(f"{ten:6} {nhan:34} {kieu:12} p50 {statistics.median(t):9.2f} ms   "
                          f"p95 {_phan_vi(t, 0.95):9.2f} ms   ({n} yêu cầu tuần tự)", flush=True)
        finally:
            mc.dung()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--khk-web", default=str(REPO / "rust/target/release/khk-web"))
    ap.add_argument("--profile", action="append", choices=sorted(HO_SO), help="mặc định: tất cả")
    ap.add_argument("--so-ca", type=int, help="số ca mỗi môn ở hồ sơ nhieu-ca, ghep (mặc định 40; --nhanh: 8)")
    ap.add_argument("--nhanh", action="store_true", help="bộ ca nhỏ (vài chục giây), để thử nhanh khi sửa")
    ap.add_argument("--report", help="ghi toàn bộ khác biệt vào tệp này")
    ap.add_argument("--do", action="store_true", help="đo độ trễ p50 / p95 thay vì so")
    ap.add_argument("--so-lan", type=int, default=200)
    ap.add_argument("--chup", action="store_true",
                    help="khi khớp hết: ghi bộ mẫu cho test Rust (crates/khk-web/tests/mau)")
    a = ap.parse_args()
    if not Path(a.khk_web).is_file():
        print(f"không thấy {a.khk_web}; chạy `cargo build --release -p khk-web --features test-hooks` trong rust/",
              file=sys.stderr)
        return 2
    if a.do:
        do(a.khk_web, a.so_lan)
        return 0
    if not co_dong_ho_thu(a.khk_web):
        print(f"{a.khk_web} không có đồng hồ thử; build lại với `--features test-hooks`", file=sys.stderr)
        return 2
    bao_cao: list[str] = []
    dat = True
    so_ca = a.so_ca or (8 if a.nhanh else 40)
    for ten in a.profile or list(HO_SO):
        dat = chay_ho_so(ten, a.khk_web, so_ca, a.nhanh, bao_cao, a.chup) and dat
    for b in [b for b in bao_cao if "(đã biết)" not in b][:20]:
        print(b)
    if a.report:
        Path(a.report).write_text("\n".join(bao_cao) + "\n", encoding="utf-8")
    return 0 if dat else 1


if __name__ == "__main__":
    sys.exit(main())
