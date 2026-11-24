#!/usr/bin/env python3
"""Máy chủ web + API nhúng của KHK. Chỉ dùng thư viện chuẩn Python (3.10+), không cần cài thêm gì.

    python web/server.py                       # http://127.0.0.1:8787
    KHK_TOKEN=bi-mat python web/server.py      # bắt buộc mã truy cập cho /api/*

Biến môi trường (đều không bắt buộc):
  KHK_HOST              địa chỉ lắng nghe, mặc định 127.0.0.1 (chỉ máy này)
  KHK_PORT              cổng, mặc định 8787
  KHK_TOKEN             mã truy cập; khi đặt, mọi /api/* (trừ /api/health) cần header
                        `Authorization: Bearer <mã>` hoặc tham số `?token=<mã>`
  KHK_ALLOW_NO_TOKEN=1  cho phép mở ra mạng (KHK_HOST khác loopback) mà không có mã (không khuyến nghị)
  KHK_CORS_ORIGINS      danh sách origin được gọi API từ trình duyệt, phân tách dấu phẩy (vd https://nha.vn)
  KHK_FRAME_ANCESTORS   trang nào được nhúng web bằng iframe, mặc định 'self' (vd "https://nha.vn")
  KHK_MAX_CONCURRENCY   số phép tính chạy cùng lúc, mặc định 4
  KHK_TIMEOUT_S         giới hạn thời gian mỗi phép tính, mặc định 30
  KHK_HOM_NAY_FILE      file JSON tính sẵn của thẻ "Hôm nay" (web/hom_nay.py --output), nếu có
  KHK_AUTH_MAX_FAILS    số lần nhập sai mã tối đa trong một cửa sổ trước khi khóa, mặc định 5
  KHK_AUTH_LOCK_S       thời gian khóa (giây) sau khi sai quá số lần, cũng là độ dài cửa sổ đếm, mặc định 900
  KHK_TRUST_PROXY=1     lấy IP người dùng từ X-Forwarded-For/X-Real-IP (chỉ bật khi chạy sau reverse proxy
                        của mình, ví dụ Nginx Proxy Manager; nếu không, mọi người sẽ chung IP của proxy)
  KHK_BASE_PATH         khi chạy sau reverse proxy dưới một đường dẫn con (vd /khk); máy chủ nhận cả
                        đường dẫn còn tiền tố lẫn đã bị proxy cắt tiền tố

Máy chủ không lưu và không log nội dung yêu cầu (ngày sinh, câu hỏi, nhật ký); log chỉ có
phương thức, đường dẫn, mã trạng thái và thời gian xử lý.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import hmac
import ipaddress
import json
import mimetypes
import os
import threading
import time
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import hom_nay as H
import xem_ngay as X  # noqa: E402
import khk_api as A  # noqa: E402

mimetypes.add_type("font/woff2", ".woff2")

STATIC = HERE / "static"
API_VERSION = "1"
# API ghép nhiều môn (không phải một CLI): tên → hàm build(payload, run).
COMPOSITE = {"xem-ngay": X.build}


class Config:
    def __init__(self, env: dict[str, str] | None = None):
        env = dict(os.environ if env is None else env)
        self.host = env.get("KHK_HOST", "127.0.0.1")
        self.port = int(env.get("KHK_PORT", "8787"))
        self.token = env.get("KHK_TOKEN", "") or None
        self.allow_no_token = env.get("KHK_ALLOW_NO_TOKEN") == "1"
        self.cors = [o.strip().rstrip("/") for o in env.get("KHK_CORS_ORIGINS", "").split(",") if o.strip()]
        self.frame_ancestors = env.get("KHK_FRAME_ANCESTORS", "'self'").strip() or "'self'"
        self.max_concurrency = max(1, int(env.get("KHK_MAX_CONCURRENCY", "4")))
        self.timeout = float(env.get("KHK_TIMEOUT_S", str(A.DEFAULT_TIMEOUT_S)))
        base = "/" + env.get("KHK_BASE_PATH", "").strip().strip("/")
        self.base_path = "" if base == "/" else base
        self.hom_nay_file = env.get("KHK_HOM_NAY_FILE") or None
        self.auth_max_fails = max(1, int(env.get("KHK_AUTH_MAX_FAILS", "5")))
        self.auth_lock_s = max(1.0, float(env.get("KHK_AUTH_LOCK_S", "900")))
        self.trust_proxy = env.get("KHK_TRUST_PROXY") == "1"

    def check(self) -> None:
        if not _is_loopback(self.host) and not self.token and not self.allow_no_token:
            raise SystemExit("Từ chối khởi động: KHK_HOST mở ra mạng nhưng chưa đặt KHK_TOKEN. "
                             "Đặt KHK_TOKEN, hoặc KHK_ALLOW_NO_TOKEN=1 nếu đã có lớp bảo vệ khác phía trước.")


class Throttle:
    """Chặn dò mã: mỗi IP sai quá `max_fails` lần trong `lock_s` giây thì bị khóa `lock_s` giây.

    Cần thiết khi mã chỉ là 6 chữ số (1 triệu tổ hợp): 5 lần mỗi 15 phút thì dò hết mất hàng chục năm.
    Chỉ đếm lần gửi mã sai, không đếm lần chưa gửi mã. Trong lúc khóa, cả mã đúng cũng bị từ chối.
    """

    def __init__(self, max_fails: int, lock_s: float):
        self.max_fails, self.lock_s = max_fails, lock_s
        self.lock = threading.Lock()
        self.fails: dict[str, list[float]] = {}
        self.until: dict[str, float] = {}

    def locked_for(self, ip: str, now: float | None = None) -> float:
        now = time.monotonic() if now is None else now
        with self.lock:
            left = self.until.get(ip, 0.0) - now
            if left <= 0:
                self.until.pop(ip, None)
                return 0.0
            return left

    def fail(self, ip: str, now: float | None = None) -> None:
        now = time.monotonic() if now is None else now
        with self.lock:
            recent = [t for t in self.fails.get(ip, []) if now - t < self.lock_s] + [now]
            if len(recent) >= self.max_fails:
                self.until[ip] = now + self.lock_s
                recent = []
            self.fails[ip] = recent
            if len(self.fails) > 10000:  # chống phình bộ nhớ khi bị quét từ nhiều IP
                self.fails = {k: v for k, v in self.fails.items() if v and now - v[-1] < self.lock_s}

    def ok(self, ip: str) -> None:
        with self.lock:
            self.fails.pop(ip, None)


def _is_loopback(host: str) -> bool:
    if host in ("localhost", ""):
        return host == "localhost"
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False


class Handler(BaseHTTPRequestHandler):
    server_version = "KHK"
    sys_version = ""
    protocol_version = "HTTP/1.1"
    cfg: Config
    gate: threading.BoundedSemaphore
    hom_nay: "H.Cache"
    throttle: Throttle

    # ---------- tiện ích ----------
    def _origin_allowed(self) -> str | None:
        origin = (self.headers.get("Origin") or "").rstrip("/")
        if origin and ("*" in self.cfg.cors or origin in self.cfg.cors):
            return origin
        return None

    def _common_headers(self) -> None:
        origin = self._origin_allowed()
        if origin:
            self.send_header("Access-Control-Allow-Origin", origin)
            self.send_header("Vary", "Origin")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Security-Policy",
                         "default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; "
                         f"connect-src 'self'; frame-ancestors {self.cfg.frame_ancestors}")

    def _send(self, status: int, body: bytes, ctype: str, extra: dict[str, str] | None = None) -> None:
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        for k, v in (extra or {}).items():
            self.send_header(k, v)
        self._common_headers()
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def _json(self, status: int, data: Any) -> None:
        body = json.dumps(data, ensure_ascii=False, indent=1).encode("utf-8")
        self._send(status, body, "application/json; charset=utf-8", {"Cache-Control": "no-store"})

    def _client_ip(self) -> str:
        if self.cfg.trust_proxy:
            fwd = (self.headers.get("X-Forwarded-For") or "").split(",")[0].strip()
            real = (self.headers.get("X-Real-IP") or "").strip()
            if fwd or real:
                return fwd or real
        return self.client_address[0]

    def _authorized(self, query: dict[str, list[str]]) -> bool:
        if not self.cfg.token:
            return True
        ip = self._client_ip()
        left = self.throttle.locked_for(ip)
        if left > 0:
            raise A.ApiError(429, "AUTH_LOCKED", f"nhập sai mã nhiều lần, thử lại sau {int(left // 60) + 1} phút")
        auth = self.headers.get("Authorization", "")
        given = auth[7:].strip() if auth.lower().startswith("bearer ") else (query.get("token") or [""])[0]
        if hmac.compare_digest(given.encode("utf-8"), self.cfg.token.encode("utf-8")):
            self.throttle.ok(ip)
            return True
        if given:
            self.throttle.fail(ip)
        return False

    def log_message(self, fmt: str, *args: Any) -> None:  # không ghi query string (có thể chứa token)
        pass

    def _log(self, status: int, started: float) -> None:
        path = urlsplit(self.path).path
        sys.stderr.write(f"{self.log_date_time_string()} {self.command} {path} {status} "
                         f"{(time.monotonic() - started) * 1000:.0f}ms\n")

    def _route_path(self, path: str) -> str | None:
        """Bỏ tiền tố KHK_BASE_PATH nếu có. Trả None khi cần chuyển hướng /khk -> /khk/."""
        base = self.cfg.base_path
        if base:
            if path == base:
                return None
            if path.startswith(base + "/"):
                return path[len(base):]
        return path

    # ---------- định tuyến ----------
    def do_OPTIONS(self) -> None:  # CORS preflight
        started = time.monotonic()
        self.send_response(HTTPStatus.NO_CONTENT)
        if self._origin_allowed():
            self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
            self.send_header("Access-Control-Allow-Headers", "Content-Type, Authorization")
            self.send_header("Access-Control-Max-Age", "600")
        self.send_header("Content-Length", "0")
        self._common_headers()
        self.end_headers()
        self._log(204, started)

    def do_HEAD(self) -> None:
        self.do_GET()

    def do_GET(self) -> None:
        started = time.monotonic()
        url = urlsplit(self.path)
        query = parse_qs(url.query)
        status = 200
        path = self._route_path(url.path)
        if path is None:  # /khk -> /khk/ để đường dẫn tương đối của trang đúng
            status = 301
            loc = self.cfg.base_path + "/" + (f"?{url.query}" if url.query else "")
            self._send(status, b"", "text/plain; charset=utf-8", {"Location": loc})
            self._log(status, started)
            return
        try:
            if path.startswith("/api/"):
                status = self._api_get(path, query)
            else:
                status = self._static(path)
        except A.ApiError as e:
            status = e.status
            self._json(status, e.body())
        self._log(status, started)

    def do_POST(self) -> None:
        started = time.monotonic()
        url = urlsplit(self.path)
        query = parse_qs(url.query)
        try:
            status = self._api_post(self._route_path(url.path) or "", query)
        except A.ApiError as e:
            status = e.status
            self._json(status, e.body())
        except Exception as e:  # không để lộ dữ liệu người dùng trong log
            status = 500
            self._json(status, {"ok": False, "error": {"code": "INTERNAL", "message": type(e).__name__},
                                "ask_user": []})
        self._log(status, started)

    def _api_get(self, path: str, query: dict[str, list[str]]) -> int:
        if path == "/api/health":
            self._json(200, {"ok": True, "api_version": API_VERSION, "release": A.release(),
                             "auth_required": bool(self.cfg.token)})
            return 200
        if path == "/api/hom-nay":  # thông tin chung của canh giờ, không có dữ liệu cá nhân: không cần mã
            self._json(200, self.hom_nay.get())
            return 200
        if not self._authorized(query):
            raise A.ApiError(401, "UNAUTHORIZED", "thiếu hoặc sai mã truy cập (KHK_TOKEN)")
        if path == "/api/mon":
            self._json(200, {"ok": True, "mon": [m.public() for m in A.MON.values()]})
            return 200
        if path == "/api/trach-nhat/actions":
            self._json(200, {"ok": True, "actions": A.trach_nhat_actions(self.cfg.timeout)})
            return 200
        if path.removeprefix("/api/") in A.MON:
            raise A.ApiError(405, "METHOD_NOT_ALLOWED", "dùng POST với thân JSON")
        raise A.ApiError(404, "NOT_FOUND", "không có đường dẫn này; xem GET /api/mon")

    def _api_post(self, path: str, query: dict[str, list[str]]) -> int:
        if not path.startswith("/api/"):
            raise A.ApiError(404, "NOT_FOUND", "không có đường dẫn này")
        if not self._authorized(query):
            raise A.ApiError(401, "UNAUTHORIZED", "thiếu hoặc sai mã truy cập (KHK_TOKEN)")
        key = path.removeprefix("/api/").strip("/")
        if key not in A.MON and key not in COMPOSITE:
            raise A.ApiError(404, "MON_NOT_FOUND", f"không có môn '{key}'; xem GET /api/mon")
        ctype = (self.headers.get("Content-Type") or "").split(";")[0].strip().lower()
        if ctype != "application/json":
            raise A.ApiError(415, "CONTENT_TYPE", "Content-Type phải là application/json")
        try:
            length = int(self.headers.get("Content-Length") or "0")
        except ValueError:
            raise A.ApiError(400, "BAD_LENGTH", "Content-Length không hợp lệ")
        if length > A.MAX_INPUT_BYTES:
            raise A.ApiError(413, "INPUT_TOO_LARGE", f"dữ liệu vượt {A.MAX_INPUT_BYTES // 1024} KB")
        raw = self.rfile.read(length) if length else b""
        try:
            payload = json.loads(raw.decode("utf-8") or "null")
        except (UnicodeDecodeError, json.JSONDecodeError):
            raise A.ApiError(400, "JSON_INVALID", "thân yêu cầu không phải JSON hợp lệ")
        fmt = (query.get("format") or ["json"])[0]
        if not self.gate.acquire(timeout=self.cfg.timeout):
            raise A.ApiError(503, "BUSY", "máy chủ đang bận, thử lại sau")
        try:
            if key in COMPOSITE:
                result = COMPOSITE[key](payload, lambda k, pl: A.run_mon(k, pl, "json", self.cfg.timeout))
            else:
                result = A.run_mon(key, payload, fmt, self.cfg.timeout)
        finally:
            self.gate.release()
        status = 200 if result.get("ok") else 422
        self._json(status, result)
        return status

    def _static(self, path: str) -> int:
        if path in ("", "/"):
            path = "/index.html"
        target = (STATIC / path.lstrip("/")).resolve()
        if STATIC.resolve() not in target.parents or not target.is_file():
            raise A.ApiError(404, "NOT_FOUND", "không có trang này")
        ctype = mimetypes.guess_type(target.name)[0] or "application/octet-stream"
        if ctype.startswith("text/") or ctype in ("application/javascript", "text/javascript"):
            ctype += "; charset=utf-8"
        self._send(200, target.read_bytes(), ctype, {"Cache-Control": "no-cache"})
        return 200


def make_server(cfg: Config) -> ThreadingHTTPServer:
    cfg.check()
    handler = type("KHKHandler", (Handler,), {"cfg": cfg, "gate": threading.BoundedSemaphore(cfg.max_concurrency),
                                              "hom_nay": H.Cache(cfg.hom_nay_file),
                                              "throttle": Throttle(cfg.auth_max_fails, cfg.auth_lock_s)})
    srv = ThreadingHTTPServer((cfg.host, cfg.port), handler)
    srv.daemon_threads = True
    return srv


def main() -> int:
    cfg = Config()
    srv = make_server(cfg)
    host, port = srv.server_address[:2]
    print(f"KHK web/API đang chạy: http://{host}:{port}  (Ctrl+C để dừng)"
          + ("  [cần KHK_TOKEN]" if cfg.token else ""), file=sys.stderr)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        srv.server_close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
