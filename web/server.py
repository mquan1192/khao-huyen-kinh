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
  KHK_AUTH_GLOBAL_MAX_FAILS  tổng số lần sai mã (mọi IP cộng lại) trong một cửa sổ trước khi khóa chung,
                        mặc định 30; khi khóa chung, chỉ IP đã từng nhập đúng mới vào được
  KHK_TRUST_PROXY=1     lấy IP người dùng từ X-Real-IP, hoặc mục cuối của X-Forwarded-For (mục do proxy của
                        mình thêm; mục đầu do người gửi tự ghi được nên không tin). Chỉ bật khi chạy sau reverse
                        proxy của mình, ví dụ Nginx Proxy Manager; nếu không, mọi người sẽ chung IP của proxy
  KHK_CLIENT_IP_HEADER  header chứa IP thật do proxy đặt (vd CF-Connecting-IP khi qua Cloudflare); cần KHK_TRUST_PROXY=1
  KHK_RATE_PER_MIN      số yêu cầu tối đa mỗi IP mỗi phút (mọi đường dẫn), mặc định 240
  KHK_COMPUTE_PER_MIN   số phép tính (POST /api/*) tối đa mỗi IP mỗi phút, mặc định 30
  KHK_COMPUTE_GLOBAL_PER_MIN  số phép tính tối đa mỗi phút của cả máy (mọi IP cộng lại), mặc định 120;
                        chặn kiểu dội từ nhiều IP khi trang mở công khai. Kết quả lấy từ bộ đệm không tính
  KHK_RESULT_CACHE      số kết quả giữ trong bộ nhớ đệm (RAM, không ghi đĩa), mặc định 256; 0 = tắt
  KHK_RESULT_CACHE_S    thời gian giữ mỗi kết quả, mặc định 600 giây
  KHK_MAX_CONNECTIONS   số kết nối mở cùng lúc tối đa, mặc định 64; quá thì đóng ngay kết nối mới
  KHK_IO_TIMEOUT_S      thời gian chờ đọc/ghi socket, mặc định 15 (chống giữ kết nối kiểu slowloris)
  KHK_BASE_PATH         khi chạy sau reverse proxy dưới một đường dẫn con (vd /khk); máy chủ nhận cả
                        đường dẫn còn tiền tố lẫn đã bị proxy cắt tiền tố

Máy chủ không lưu và không log nội dung yêu cầu (ngày sinh, câu hỏi, nhật ký); log chỉ có
phương thức, đường dẫn, mã trạng thái và thời gian xử lý. Dòng `SECURITY ...` ghi IP khi nhập sai mã,
bị khóa hoặc vượt giới hạn tần suất (để fail2ban/CrowdSec đọc nếu muốn), không bao giờ ghi mã.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import hashlib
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
from collections import OrderedDict
from typing import Any
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import hom_nay as H
import lich_ngay as LN  # noqa: E402
import xem_ngay as X  # noqa: E402
import lich_thang as L  # noqa: E402
import bat_trach as B  # noqa: E402
import xuat_md as M  # noqa: E402
import van_khan_api as VKA  # noqa: E402
import phong_thuy_api as PTA  # noqa: E402
import khk_api as A  # noqa: E402

mimetypes.add_type("font/woff2", ".woff2")
mimetypes.add_type("image/svg+xml", ".svg")
mimetypes.add_type("application/manifest+json", ".webmanifest")

STATIC = HERE / "static"
# Tệp dùng chung với dashboard QHome (font Inter, logo QN, icon thẻ), chuyển từ dịch vụ almanac-widget sang.
# URL có tham số phiên bản (?v=…) nên trình duyệt được giữ một năm; trang khác origin (dashboard mở qua IP LAN)
# cũng nạp được font nên có CORS "*". Chỉ là tệp tĩnh công khai, không có dữ liệu riêng.
ASSETS_PREFIX = "/assets/"
ASSET_CACHE = "public, max-age=31536000, immutable"
API_VERSION = "1"
# API ghép nhiều môn (không phải một CLI): tên → hàm build(payload, run).
COMPOSITE = {"xem-ngay": X.build, "lich-thang": L.build, "bat-trach": B.build, "xuat-md": M.build, "van-khan": VKA.build, "phong-thuy": PTA.build}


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
        self.auth_global_max_fails = max(1, int(env.get("KHK_AUTH_GLOBAL_MAX_FAILS", "30")))
        self.trust_proxy = env.get("KHK_TRUST_PROXY") == "1"
        self.client_ip_header = env.get("KHK_CLIENT_IP_HEADER", "").strip()
        self.rate_per_min = max(1, int(env.get("KHK_RATE_PER_MIN", "240")))
        self.compute_per_min = max(1, int(env.get("KHK_COMPUTE_PER_MIN", "30")))
        self.compute_global_per_min = max(1, int(env.get("KHK_COMPUTE_GLOBAL_PER_MIN", "120")))
        self.result_cache = max(0, int(env.get("KHK_RESULT_CACHE", "256")))
        self.result_cache_s = max(1.0, float(env.get("KHK_RESULT_CACHE_S", "600")))
        self.max_connections = max(1, int(env.get("KHK_MAX_CONNECTIONS", "64")))
        self.io_timeout = max(1.0, float(env.get("KHK_IO_TIMEOUT_S", "15")))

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


class GlobalThrottle:
    """Chặn dò mã phân tán (nhiều IP, mỗi IP thử ít lần để né khóa theo IP).

    Tổng số lần sai của mọi IP vượt `max_fails` trong `lock_s` giây thì khóa chung `lock_s` giây. Trong lúc
    khóa chung, IP đã nhập đúng mã trong `trust_s` giây gần đây vẫn vào được, nên người nhà ít bị ảnh hưởng.
    """

    def __init__(self, max_fails: int, lock_s: float, trust_s: float = 30 * 86400):
        self.max_fails, self.lock_s, self.trust_s = max_fails, lock_s, trust_s
        self.lock = threading.Lock()
        self.fails: list[float] = []
        self.until = 0.0
        self.good: dict[str, float] = {}

    def locked_for(self, ip: str, now: float | None = None) -> float:
        now = time.monotonic() if now is None else now
        with self.lock:
            left = self.until - now
            if left <= 0 or now - self.good.get(ip, -1e18) < self.trust_s:
                return 0.0
            return left

    def fail(self, now: float | None = None) -> bool:
        """Ghi một lần sai; trả True nếu lần này làm bật khóa chung."""
        now = time.monotonic() if now is None else now
        with self.lock:
            self.fails = [t for t in self.fails if now - t < self.lock_s] + [now]
            if len(self.fails) >= self.max_fails and self.until <= now:
                self.until = now + self.lock_s
                self.fails = []
                return True
            return False

    def ok(self, ip: str, now: float | None = None) -> None:
        now = time.monotonic() if now is None else now
        with self.lock:
            self.good[ip] = now
            if len(self.good) > 1000:
                self.good = dict(sorted(self.good.items(), key=lambda kv: kv[1])[-500:])


class RateLimit:
    """Giới hạn tần suất theo IP kiểu thùng token: `per_min` yêu cầu mỗi phút, cho phép dồn tối đa `per_min`."""

    def __init__(self, per_min: int):
        self.rate, self.cap = per_min / 60.0, float(per_min)
        self.lock = threading.Lock()
        self.buckets: dict[str, tuple[float, float]] = {}

    def allow(self, ip: str, now: float | None = None) -> bool:
        now = time.monotonic() if now is None else now
        with self.lock:
            tokens, last = self.buckets.get(ip, (self.cap, now))
            tokens = min(self.cap, tokens + (now - last) * self.rate)
            ok = tokens >= 1.0
            self.buckets[ip] = (tokens - 1.0 if ok else tokens, now)
            if len(self.buckets) > 10000:  # bỏ thùng đã đầy lại (IP lâu không gửi)
                full = self.cap / self.rate
                self.buckets = {k: v for k, v in self.buckets.items() if now - v[1] < full}
            return ok


class ResultCache:
    """Bộ đệm kết quả tính trong RAM (LRU, có hạn giờ). Các môn đều tất định: cùng thân yêu cầu cho cùng kết quả,
    nên một yêu cầu lặp lại không phải chạy lại CLI. Khóa là mã băm SHA-256 của (môn, format, thân yêu cầu);
    không ghi đĩa, không log. Sổ vận mệnh (có nhật ký riêng) không đi qua bộ đệm."""

    SKIP = frozenset({"van-menh", "xuat-md"})
    MAX_ENTRY_BYTES = 2 * 1024 * 1024

    def __init__(self, size: int, ttl_s: float):
        self.size, self.ttl = size, ttl_s
        self.lock = threading.Lock()
        self.items: "OrderedDict[str, tuple[float, int, bytes]]" = OrderedDict()

    @staticmethod
    def key(mon: str, fmt: str, raw: bytes) -> str:
        return hashlib.sha256(mon.encode() + b"\0" + fmt.encode() + b"\0" + raw).hexdigest()

    def get(self, key: str, now: float | None = None) -> tuple[int, bytes] | None:
        if not self.size:
            return None
        now = time.monotonic() if now is None else now
        with self.lock:
            hit = self.items.get(key)
            if not hit:
                return None
            if hit[0] < now:
                del self.items[key]
                return None
            self.items.move_to_end(key)
            return hit[1], hit[2]

    def put(self, key: str, status: int, body: bytes, now: float | None = None) -> None:
        if not self.size or len(body) > self.MAX_ENTRY_BYTES:
            return
        now = time.monotonic() if now is None else now
        with self.lock:
            self.items[key] = (now + self.ttl, status, body)
            self.items.move_to_end(key)
            while len(self.items) > self.size:
                self.items.popitem(last=False)


class StaticCache:
    """Giữ nội dung và ETag của tệp tĩnh trong RAM, đọc lại khi tệp đổi (mtime hoặc cỡ khác)."""

    def __init__(self):
        self.lock = threading.Lock()
        self.items: dict[Path, tuple[int, int, bytes, str]] = {}

    def get(self, target: Path) -> tuple[bytes, str]:
        st = target.stat()
        with self.lock:
            hit = self.items.get(target)
            if hit and hit[0] == st.st_mtime_ns and hit[1] == st.st_size:
                return hit[2], hit[3]
        body = target.read_bytes()
        etag = '"' + hashlib.sha256(body).hexdigest()[:32] + '"'
        with self.lock:
            self.items[target] = (st.st_mtime_ns, st.st_size, body, etag)
        return body, etag


def ip_key(ip: str) -> str:
    """Khóa đếm giới hạn theo IP. IPv6 gom theo dải /64: một máy thường có cả dải nên đổi địa chỉ không né được."""
    try:
        addr = ipaddress.ip_address(ip)
    except ValueError:
        return ip
    if addr.version == 4:
        return str(addr)
    if addr.ipv4_mapped is not None:
        return str(addr.ipv4_mapped)
    return str(ipaddress.ip_network(f"{addr}/64", strict=False))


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
    lich_ngay: "LN.Cache"
    throttle: Throttle
    global_throttle: GlobalThrottle
    rate: RateLimit
    compute_rate: RateLimit
    compute_global: RateLimit
    results: ResultCache
    statics: StaticCache

    # ---------- tiện ích ----------
    def _origin_allowed(self) -> str | None:
        origin = (self.headers.get("Origin") or "").rstrip("/")
        if origin and ("*" in self.cfg.cors or origin in self.cfg.cors):
            return origin
        return None

    def _common_headers(self, cors: bool = True) -> None:
        origin = self._origin_allowed() if cors else None
        if origin:
            self.send_header("Access-Control-Allow-Origin", origin)
            self.send_header("Vary", "Origin")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Security-Policy",
                         "default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; "
                         "connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; "
                         f"frame-ancestors {self.cfg.frame_ancestors}")
        self.send_header("Permissions-Policy", "camera=(), microphone=(), geolocation=(), payment=(), usb=(), "
                                               "interest-cohort=()")
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("X-Robots-Tag", "noindex, nofollow")  # trang gia đình, không cho máy tìm kiếm lập chỉ mục
        if self.cfg.trust_proxy and (self.headers.get("X-Forwarded-Proto") or "").lower() == "https":
            self.send_header("Strict-Transport-Security", "max-age=31536000")

    def _body_unread(self) -> bool:
        """Thân yêu cầu còn nằm trên socket. Khi trả lời mà chưa đọc thân (401, 404, 413, 415, 429...), phải
        đóng kết nối; nếu giữ keep-alive, thân sẽ bị đọc thành dòng yêu cầu kế tiếp (400/501 cho yêu cầu sau).
        Đóng thay vì đọc bỏ để không phải nhận cả thân của yêu cầu đã bị từ chối."""
        if getattr(self, "_body_read", False):
            return False
        if self.headers.get("Transfer-Encoding"):
            return True
        try:
            return int(self.headers.get("Content-Length") or "0") != 0
        except ValueError:
            return True

    def _close_if_body_unread(self) -> None:
        if self._body_unread():
            self.send_header("Connection", "close")  # BaseHTTPRequestHandler đặt close_connection = True

    def _send(self, status: int, body: bytes, ctype: str, extra: dict[str, str] | None = None) -> None:
        self.send_response(status)
        self._close_if_body_unread()
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        for k, v in (extra or {}).items():
            self.send_header(k, v)
        self._common_headers(cors="Access-Control-Allow-Origin" not in (extra or {}))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def _json(self, status: int, data: Any) -> None:
        self._send_json_bytes(status, json.dumps(data, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))

    def _send_json_bytes(self, status: int, body: bytes) -> None:
        self._send(status, body, "application/json; charset=utf-8", {"Cache-Control": "no-store"})

    def _client_ip(self) -> str:
        if self.cfg.trust_proxy:
            # Mục đầu của X-Forwarded-For do người gửi tự ghi được (giả IP để né khóa), nên chỉ tin header
            # do proxy của mình đặt: header riêng (vd CF-Connecting-IP), X-Real-IP, hoặc mục cuối của XFF.
            for v in ((self.headers.get(self.cfg.client_ip_header) if self.cfg.client_ip_header else ""),
                      self.headers.get("X-Real-IP"),
                      (self.headers.get("X-Forwarded-For") or "").split(",")[-1]):
                v = (v or "").strip()
                if v:
                    return v[:64]
        return self.client_address[0]

    def _internal(self, e: Exception) -> None:
        sys.stderr.write(f"{self.log_date_time_string()} ERROR {self.command} {urlsplit(self.path).path} {type(e).__name__}\n")
        self._json(500, {"ok": False, "error": {"code": "INTERNAL", "message": "máy chủ gặp lỗi, thử lại sau"},
                         "ask_user": []})

    def _security(self, event: str, ip: str) -> None:
        sys.stderr.write(f"{self.log_date_time_string()} SECURITY {event} ip={ip}\n")

    def _authorized(self, query: dict[str, list[str]]) -> bool:
        if not self.cfg.token:
            return True
        ip = ip_key(self._client_ip())
        left = max(self.throttle.locked_for(ip), self.global_throttle.locked_for(ip))
        if left > 0:
            raise A.ApiError(429, "AUTH_LOCKED", f"nhập sai mật mã nhiều lần, thử lại sau {int(left // 60) + 1} phút")
        auth = self.headers.get("Authorization", "")
        given = auth[7:].strip() if auth.lower().startswith("bearer ") else (query.get("token") or [""])[0]
        if hmac.compare_digest(given.encode("utf-8"), self.cfg.token.encode("utf-8")):
            self.throttle.ok(ip)
            self.global_throttle.ok(ip)
            return True
        if given:
            self.throttle.fail(ip)
            self._security("AUTH_FAIL", ip)
            if self.throttle.locked_for(ip) > 0:
                self._security("AUTH_LOCK", ip)
            if self.global_throttle.fail():
                self._security("AUTH_GLOBAL_LOCK", ip)
        return False

    def _rate_ok(self, compute: bool = False) -> None:
        ip = self._client_ip()
        k = ip_key(ip)
        if not self.rate.allow(k) or (compute and not self.compute_rate.allow(k)):
            self._security("RATE_LIMIT", ip)
            raise A.ApiError(429, "RATE_LIMIT", "gửi quá nhiều yêu cầu, chờ một chút rồi thử lại")

    def _compute_global_ok(self) -> None:
        if not self.compute_global.allow("*"):
            self._security("RATE_LIMIT_GLOBAL", self._client_ip())
            raise A.ApiError(503, "BUSY", "máy chủ đang bận, thử lại sau ít phút")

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
        self._body_read = False
        started = time.monotonic()
        self.send_response(HTTPStatus.NO_CONTENT)
        if self._origin_allowed():
            self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
            self.send_header("Access-Control-Allow-Headers", "Content-Type, Authorization")
            self.send_header("Access-Control-Max-Age", "600")
        self.send_header("Content-Length", "0")
        self._close_if_body_unread()
        self._common_headers()
        self.end_headers()
        self._log(204, started)

    def do_HEAD(self) -> None:
        self.do_GET()

    def do_GET(self) -> None:
        self._body_read = False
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
            self._rate_ok()
            if path.startswith("/api/"):
                status = self._api_get(path, query)
            else:
                status = self._static(path)
        except A.ApiError as e:
            status = e.status
            self._json(status, e.body())
        except Exception as e:  # không để lộ chi tiết lỗi: tên lớp lỗi chỉ ghi vào log
            status = 500
            self._internal(e)
        self._log(status, started)

    def do_POST(self) -> None:
        self._body_read = False
        started = time.monotonic()
        url = urlsplit(self.path)
        query = parse_qs(url.query)
        try:
            self._rate_ok()
            status = self._api_post(self._route_path(url.path) or "", query)
        except A.ApiError as e:
            status = e.status
            self._json(status, e.body())
        except Exception as e:  # không để lộ dữ liệu người dùng trong log
            status = 500
            self._internal(e)
        self._log(status, started)

    def _api_get(self, path: str, query: dict[str, list[str]]) -> int:
        if path == "/api/health":
            self._json(200, {"ok": True, "api_version": API_VERSION, "release": A.release(),
                             "auth_required": bool(self.cfg.token)})
            return 200
        if path == "/api/hom-nay":  # thông tin chung của canh giờ, không có dữ liệu cá nhân: không cần mã
            self._json(200, self.hom_nay.get())
            return 200
        if path == "/api/lich-ngay":  # lịch của hôm nay cho thẻ Lịch của dashboard, không có dữ liệu cá nhân
            return self._lich_ngay()
        if not self._authorized(query):
            raise A.ApiError(401, "UNAUTHORIZED", "thiếu hoặc sai mã truy cập (KHK_TOKEN)")
        if path == "/api/mon":
            self._json(200, {"ok": True, "mon": [m.public() for m in A.MON.values()]})
            return 200
        if path == "/api/trach-nhat/actions":
            self._json(200, {"ok": True, "actions": A.trach_nhat_actions(self.cfg.timeout)})
            return 200
        if path == "/api/xem-ngay/roles":  # vai người theo từng việc, cho form Chọn ngày
            self._json(200, {"ok": True, "roles": X.ROLES, "default": X.ROLES_DEFAULT, "max_people": X.MAX_PEOPLE})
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
        self._rate_ok(compute=True)
        ctype = (self.headers.get("Content-Type") or "").split(";")[0].strip().lower()
        if ctype != "application/json":
            raise A.ApiError(415, "CONTENT_TYPE", "Content-Type phải là application/json")
        try:
            length = int(self.headers.get("Content-Length") or "0")
        except ValueError:
            raise A.ApiError(400, "BAD_LENGTH", "Content-Length không hợp lệ")
        if length < 0:
            raise A.ApiError(400, "BAD_LENGTH", "Content-Length không hợp lệ")
        if length > A.MAX_INPUT_BYTES:
            raise A.ApiError(413, "INPUT_TOO_LARGE", f"dữ liệu vượt {A.MAX_INPUT_BYTES // 1024} KB")
        raw = self.rfile.read(length) if length else b""
        self._body_read = True
        try:
            payload = json.loads(raw.decode("utf-8") or "null")
        except (UnicodeDecodeError, json.JSONDecodeError):
            raise A.ApiError(400, "JSON_INVALID", "thân yêu cầu không phải JSON hợp lệ")
        fmt = (query.get("format") or ["json"])[0]
        ckey = None if key in ResultCache.SKIP else ResultCache.key(key, fmt, raw)
        hit = self.results.get(ckey) if ckey else None
        if hit:
            self._send_json_bytes(*hit)
            return hit[0]
        self._compute_global_ok()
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
        body = json.dumps(result, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        if ckey:
            self.results.put(ckey, status, body)
        self._send_json_bytes(status, body)
        return status

    def _lich_ngay(self) -> int:
        """Lịch hôm nay (giờ Việt Nam). Cho trình duyệt giữ tối đa 5 phút nhưng không quá nửa đêm; có ETag."""
        body = json.dumps(self.lich_ngay.get(), ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        etag = '"' + hashlib.sha256(body).hexdigest()[:32] + '"'
        extra = {"Cache-Control": f"public, max-age={min(300, LN.seconds_to_midnight())}", "ETag": etag}
        if etag_matches(self.headers.get("If-None-Match"), etag):
            self._not_modified(extra)
            return 304
        self._send(200, body, "application/json; charset=utf-8", extra)
        return 200

    def _not_modified(self, extra: dict[str, str]) -> None:
        self.send_response(304)
        self._close_if_body_unread()
        for k, v in extra.items():
            self.send_header(k, v)
        self._common_headers(cors="Access-Control-Allow-Origin" not in extra)
        self.end_headers()

    def _static(self, path: str) -> int:
        if path in ("", "/"):
            path = "/index.html"
        target = (STATIC / path.lstrip("/")).resolve()
        if STATIC.resolve() not in target.parents or not target.is_file():
            raise A.ApiError(404, "NOT_FOUND", "không có trang này")
        ctype = mimetypes.guess_type(target.name)[0] or "application/octet-stream"
        if ctype.startswith("text/") or ctype in ("application/javascript", "text/javascript"):
            ctype += "; charset=utf-8"
        # KA-08: ETag theo mã băm nội dung; trình duyệt hỏi lại bằng If-None-Match thì trả 304 không kèm thân.
        body, etag = self.statics.get(target)
        extra = {"ETag": etag, "Cache-Control": "no-cache"}
        if path.startswith(ASSETS_PREFIX):
            extra.update({"Cache-Control": ASSET_CACHE, "Access-Control-Allow-Origin": "*",
                          "Cross-Origin-Resource-Policy": "cross-origin"})
        if etag_matches(self.headers.get("If-None-Match"), etag):
            self._not_modified(extra)
            return 304
        self._send(200, body, ctype, extra)
        return 200


def etag_matches(header: str | None, etag: str) -> bool:
    """If-None-Match khớp ETag (so sánh yếu theo RFC 9110: bỏ tiền tố W/; "*" khớp mọi bản)."""
    if not header:
        return False
    tags = [t.strip() for t in header.split(",")]
    return "*" in tags or etag in (t[2:] if t.startswith("W/") else t for t in tags)


class Server(ThreadingHTTPServer):
    """ThreadingHTTPServer có trần số kết nối mở cùng lúc: quá trần thì đóng ngay, không sinh thêm luồng."""

    daemon_threads = True
    request_queue_size = 64

    def __init__(self, addr, handler, max_connections: int):
        self.slots = threading.BoundedSemaphore(max_connections)
        super().__init__(addr, handler)

    def process_request(self, request, client_address):
        if not self.slots.acquire(blocking=False):
            self.shutdown_request(request)
            return
        try:
            super().process_request(request, client_address)
        except BaseException:
            self.slots.release()
            raise

    def process_request_thread(self, request, client_address):
        try:
            super().process_request_thread(request, client_address)
        finally:
            self.slots.release()


def make_server(cfg: Config) -> ThreadingHTTPServer:
    cfg.check()
    handler = type("KHKHandler", (Handler,), {"cfg": cfg, "gate": threading.BoundedSemaphore(cfg.max_concurrency),
                                              "hom_nay": H.Cache(cfg.hom_nay_file),
                                              "lich_ngay": LN.Cache(),
                                              "throttle": Throttle(cfg.auth_max_fails, cfg.auth_lock_s),
                                              "global_throttle": GlobalThrottle(cfg.auth_global_max_fails,
                                                                                cfg.auth_lock_s),
                                              "rate": RateLimit(cfg.rate_per_min),
                                              "compute_rate": RateLimit(cfg.compute_per_min),
                                              "compute_global": RateLimit(cfg.compute_global_per_min),
                                              "results": ResultCache(cfg.result_cache, cfg.result_cache_s),
                                              "statics": StaticCache(),
                                              "timeout": cfg.io_timeout})
    srv = Server((cfg.host, cfg.port), handler, cfg.max_connections)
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
