"""So máy chủ Rust `khk-web` với `web/server.py` qua HTTP: cùng danh sách yêu cầu, cùng biến môi trường.

    python3 -I -B rust/tools/golden_web.py --khk-web rust/target/release/khk-web [--profile ten] [--so-ca 30]
    python3 -I -B rust/tools/golden_web.py --khk-web rust/target/release/khk-web --do    # đo độ trễ

Mỗi hồ sơ (profile) chạy hai máy chủ trên hai cổng loopback trống với cùng biến KHK_*, gửi cùng các yêu
cầu theo cùng thứ tự rồi so: mã trạng thái, thân (JSON so theo giá trị, như golden.py), và các header
bảo mật, bộ đệm, CORS. Đường dẫn mà bản Rust chưa có (API ghép, Trạch Nhật, Sổ vận mệnh, format
text / md, /api/hom-nay...) được tính riêng là "chờ port": Rust phải trả như đường dẫn lạ.
Khác biệt có chủ ý ghi ở docs/rust/KHAC_BIET.md, mục "Máy chủ web".

Mã thoát: 0 khớp hết, 1 có khác biệt, 2 không chạy được.
"""
from __future__ import annotations

import argparse
import json
import os
import socket
import statistics
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

sys.dont_write_bytecode = True
os.environ.setdefault("PYTHONDONTWRITEBYTECODE", "1")
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
STATIC = REPO / "web" / "static"
sys.path.insert(0, str(HERE))
from ca_mau import CA_MAU  # noqa: E402
from golden import so_sanh  # noqa: E402

MA = "ma-thu-123"
MON_DA_PORT = ["tu-vi", "bat-tu", "lich", "luc-hao", "mai-hoa", "tam-thuc"]
MON_CHO_PORT = ["trach-nhat", "van-menh", "xem-ngay", "lich-thang", "bat-trach", "xuat-md", "van-khan",
                "phong-thuy"]
VI_DU = {
    "tu-vi": {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026},
    "bat-tu": {"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026},
    "lich": {"action": "pillars", "birth_time": "1990-05-15 14:30", "utc_offset": 7},
    "luc-hao": {"question": "Hỏi việc", "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8],
                "useful": "妻財"},
    "mai-hoa": {"question": "Hỏi việc", "method": "time", "cast_time": "2026-11-22 09:30"},
    "tam-thuc": {"system": "qimen", "time": "2026-11-22 09:30"},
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
               "KHK_AUTH_GLOBAL_MAX_FAILS": "8", "KHK_COMPUTE_PER_MIN": "1000", "KHK_COMPUTE_GLOBAL_PER_MIN": "1000"},
    # Giới hạn nhỏ để thấy 429 / 503 theo đúng thứ tự.
    "gioi-han": {"KHK_TRUST_PROXY": "1", "KHK_RATE_PER_MIN": "6", "KHK_COMPUTE_PER_MIN": "3",
                 "KHK_COMPUTE_GLOBAL_PER_MIN": "5"},
    # Nhiều ca của bộ ca mẫu qua API (giới hạn nới rộng).
    "nhieu-ca": {"KHK_RATE_PER_MIN": "100000", "KHK_COMPUTE_PER_MIN": "100000",
                 "KHK_COMPUTE_GLOBAL_PER_MIN": "100000"},
    # Trần kết nối và thời gian chờ socket.
    "ket-noi": {"KHK_MAX_CONNECTIONS": "2", "KHK_IO_TIMEOUT_S": "1"},
}


@dataclass
class YeuCau:
    nhan: str
    method: str
    path: str
    headers: dict[str, str] = field(default_factory=dict)
    body: bytes | None = None
    cho_port: bool = False  # Rust chưa có: phải trả như đường dẫn lạ
    chi_status: bool = False  # khác biệt đã biết: chỉ so mã trạng thái (KHAC_BIET.md, Máy chủ web)
    api_mon: bool = False  # kết quả của một môn: so như golden.py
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
        e.update(env)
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


def _la_duong_dan_la(tl: TraLoi) -> bool:
    """Câu trả lời cho đường dẫn / môn chưa có ở Rust: 404 NOT_FOUND hoặc MON_NOT_FOUND."""
    j = _json(tl.body)
    return tl.status == 404 and isinstance(j, dict) and j.get("error", {}).get("code") in ("NOT_FOUND",
                                                                                         "MON_NOT_FOUND")


def so(yc: YeuCau, py: TraLoi, rs: TraLoi) -> tuple[str, list[str]]:
    """Trả (loại, khác biệt): loại là "khop", "da-biet", "cho-port" hoặc "khac"."""
    if yc.cho_port:
        return ("cho-port", []) if _la_duong_dan_la(rs) else ("khac", [f"chờ port nhưng Rust trả {rs.status}"])
    khac: list[str] = []
    pj, rj = _json(py.body), _json(rs.body)
    if yc.api_mon and py.status == 500 and isinstance(pj, dict) and pj.get("error", {}).get("code") == "CLI_FAILED":
        # CLI Python sập trên ca này; Rust phải trả INPUT_INVALID (KHAC_BIET.md, Máy chủ web).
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
    for p in ("/api/hom-nay", "/api/lich-ngay", "/api/trach-nhat/actions", "/api/xem-ngay/roles"):
        ds.append(YeuCau(f"GET {p} (chờ port)", "GET", pre + p, dict(h), cho_port=True))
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
    for m in MON_CHO_PORT:
        ds.append(_post(f"POST {m} (chờ port)", pre + f"/api/{m}", {}, h, cho_port=True))
    for m in ("luc-hao", "mai-hoa"):
        ds.append(_post(f"POST {m} text (chờ port)", pre + f"/api/{m}?format=text", VI_DU[m], h, cho_port=True))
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
    for m in MON_DA_PORT:
        ds.append(_post(f"POST {m} ví dụ", f"/api/{m}", VI_DU[m], api_mon=True))
        ds.append(_post(f"POST {m} ví dụ (bộ đệm)", f"/api/{m}", VI_DU[m], api_mon=True))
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
    for m in MON_DA_PORT:
        ds.append(_post(f"POST {m}", f"/khk/api/{m}", VI_DU[m], {**dung, "Origin": "https://a.example"}, api_mon=True))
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


def ds_nhieu_ca(py_port: int, so_ca: int) -> list[YeuCau]:
    ds = _loi_chung()
    for m in MON_DA_PORT:
        ca = CA_MAU[m]()
        buoc = max(1, len(ca) // so_ca)
        for i, c in enumerate(ca[::buoc][:so_ca]):
            ds.append(_post(f"{m} ca {i * buoc}", f"/api/{m}", c, api_mon=True))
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


def chay_ho_so(ten: str, khk_web: str, so_ca: int, bao_cao: list[str]) -> bool:
    env = HO_SO[ten]
    py = MayChu("python", [sys.executable, "-B", "web/server.py"], env)
    rs = MayChu("rust", [khk_web], env)
    try:
        if ten == "ket-noi":
            khac = kiem_ket_noi(py, rs)
            bao_cao += [f"[{ten}] {k}" for k in khac]
            print(f"golden_web {ten}: {'khớp' if not khac else 'KHÁC'}")
            return not khac
        ds = {"mac-dinh": ds_mac_dinh, "bao-ve": ds_bao_ve, "gioi-han": ds_gioi_han}.get(ten)
        yeu_cau = ds(py.port) if ds else ds_nhieu_ca(py.port, so_ca)
        dem = {"khop": 0, "da-biet": 0, "cho-port": 0, "khac": 0}
        for yc in yeu_cau:
            tl_py, tl_rs = gui(py.port, yc), gui(rs.port, yc)
            gui_cu = (tl_py.status, tl_rs.status)
            loai, khac = so(yc, tl_py, tl_rs)
            dem[loai] += 1
            if loai == "da-biet":
                bao_cao.append(f"[{ten}] (đã biết) {yc.nhan}: Python {gui_cu[0]}, Rust {gui_cu[1]}")
            if khac:
                bao_cao.append(f"[{ten}] {yc.nhan}: " + "; ".join(khac[:6]))
        print(f"golden_web {ten}: {dem['khop']}/{len(yeu_cau)} khớp, {dem['da-biet']} khác biệt đã biết, "
              f"{dem['cho-port']} chờ port, {dem['khac']} khác")
        return dem["khac"] == 0
    finally:
        py.dung()
        rs.dung()


def _phan_vi(xs: list[float], p: float) -> float:
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(round(p * (len(xs) - 1))))]


def do(khk_web: str, n: int) -> None:
    """Độ trễ phía người gọi: giữ kết nối (keep-alive) và mỗi yêu cầu một kết nối mới."""
    import http.client
    env = {**HO_SO["nhieu-ca"], "KHK_RESULT_CACHE": "0"}
    body = json.dumps(VI_DU["bat-tu"]).encode()
    for ten, lenh in [("python", [sys.executable, "-B", "web/server.py"]), ("rust", [khk_web])]:
        mc = MayChu(ten, lenh, env)
        try:
            for nhan, method, path, b in [("GET /api/health", "GET", "/api/health", None),
                                          ("POST /api/bat-tu", "POST", "/api/bat-tu", body)]:
                for giu in (True, False):
                    c = http.client.HTTPConnection("127.0.0.1", mc.port, timeout=60)
                    t = []
                    for _ in range(n):
                        dau = time.perf_counter()
                        c.request(method, path, body=b, headers={"Content-Type": "application/json"})
                        r = c.getresponse()
                        r.read()
                        t.append((time.perf_counter() - dau) * 1000)
                        assert r.status == 200, r.status
                        if not giu:
                            c.close()
                            c = http.client.HTTPConnection("127.0.0.1", mc.port, timeout=60)
                    c.close()
                    kieu = "giữ kết nối" if giu else "kết nối mới"
                    print(f"{ten:6} {nhan:17} {kieu:12} p50 {statistics.median(t):8.2f} ms   "
                          f"p95 {_phan_vi(t, 0.95):8.2f} ms   ({n} yêu cầu tuần tự)")
        finally:
            mc.dung()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--khk-web", default=str(REPO / "rust/target/release/khk-web"))
    ap.add_argument("--profile", action="append", choices=sorted(HO_SO), help="mặc định: tất cả")
    ap.add_argument("--so-ca", type=int, default=40, help="số ca mỗi môn ở hồ sơ nhieu-ca")
    ap.add_argument("--report", help="ghi toàn bộ khác biệt vào tệp này")
    ap.add_argument("--do", action="store_true", help="đo độ trễ p50 / p95 thay vì so")
    ap.add_argument("--so-lan", type=int, default=200)
    a = ap.parse_args()
    if not Path(a.khk_web).is_file():
        print(f"không thấy {a.khk_web}; chạy `cargo build --release -p khk-web` trong rust/", file=sys.stderr)
        return 2
    if a.do:
        do(a.khk_web, a.so_lan)
        return 0
    bao_cao: list[str] = []
    dat = True
    for ten in a.profile or list(HO_SO):
        dat = chay_ho_so(ten, a.khk_web, a.so_ca, bao_cao) and dat
    for b in [b for b in bao_cao if "(đã biết)" not in b][:20]:
        print(b)
    if a.report:
        Path(a.report).write_text("\n".join(bao_cao) + "\n", encoding="utf-8")
    return 0 if dat else 1


if __name__ == "__main__":
    sys.exit(main())
