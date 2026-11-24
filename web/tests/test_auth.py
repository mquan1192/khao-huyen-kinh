"""Test mật mã gia đình: chặn dò mã theo IP, không đếm lần chưa gửi mã, tin IP từ proxy khi được bật."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from pathlib import Path

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import server as S  # noqa: E402
from test_server import _start, jreq  # noqa: E402

PIN = "246810"


def _bearer(pin, ip=None):
    h = {"Authorization": f"Bearer {pin}"}
    if ip:
        h["X-Forwarded-For"] = ip
    return h


def test_throttle_unit():
    t = S.Throttle(max_fails=3, lock_s=60)
    t.fail("a", now=0); t.fail("a", now=1)
    assert t.locked_for("a", now=2) == 0
    t.fail("a", now=3)
    assert t.locked_for("a", now=4) > 0 and t.locked_for("b", now=4) == 0
    assert t.locked_for("a", now=64) == 0  # hết khóa
    # Lần sai cũ quá cửa sổ không còn tính.
    t.fail("c", now=0); t.fail("c", now=1); t.fail("c", now=100)
    assert t.locked_for("c", now=101) == 0
    t.fail("d", now=0); t.fail("d", now=1); t.ok("d"); t.fail("d", now=2)
    assert t.locked_for("d", now=3) == 0  # nhập đúng thì xóa đếm


def test_lock_after_wrong_pins():
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_AUTH_MAX_FAILS": "3", "KHK_AUTH_LOCK_S": "600"})
    try:
        for _ in range(5):  # chưa gửi mã thì không bị đếm
            assert jreq(f"{url}/api/mon")[0] == 401
        assert jreq(f"{url}/api/mon", headers=_bearer("000000"))[0] == 401
        assert jreq(f"{url}/api/mon", headers=_bearer("111111"))[0] == 401
        assert jreq(f"{url}/api/mon", headers=_bearer(PIN))[0] == 200  # đúng thì xóa đếm
        for _ in range(2):
            assert jreq(f"{url}/api/mon", headers=_bearer("123456"))[0] == 401
        s, _, d = jreq(f"{url}/api/mon", headers=_bearer("654321"))
        assert s == 401
        s, _, d = jreq(f"{url}/api/mon", headers=_bearer(PIN))
        assert s == 429 and d["error"]["code"] == "AUTH_LOCKED"  # đang khóa thì mã đúng cũng chờ
        assert jreq(f"{url}/api/hom-nay")[0] == 200  # thẻ công khai không bị ảnh hưởng
        assert jreq(f"{url}/api/health")[0] == 200
    finally:
        srv.shutdown()
        srv.server_close()


def test_trust_proxy_separates_clients():
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_AUTH_MAX_FAILS": "2", "KHK_TRUST_PROXY": "1"})
    try:
        for _ in range(2):
            jreq(f"{url}/api/mon", headers=_bearer("000000", "203.0.113.5"))
        assert jreq(f"{url}/api/mon", headers=_bearer(PIN, "203.0.113.5"))[0] == 429
        assert jreq(f"{url}/api/mon", headers=_bearer(PIN, "198.51.100.7"))[0] == 200
    finally:
        srv.shutdown()
        srv.server_close()
    # Không bật KHK_TRUST_PROXY thì bỏ qua header (không cho giả IP để né khóa).
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_AUTH_MAX_FAILS": "2"})
    try:
        jreq(f"{url}/api/mon", headers=_bearer("000000", "203.0.113.5"))
        jreq(f"{url}/api/mon", headers=_bearer("000000", "198.51.100.8"))
        assert jreq(f"{url}/api/mon", headers=_bearer(PIN, "192.0.2.9"))[0] == 429
    finally:
        srv.shutdown()
        srv.server_close()


def test_global_throttle_unit():
    g = S.GlobalThrottle(max_fails=3, lock_s=60, trust_s=1000)
    g.ok("nha", now=0)
    assert not g.fail(now=1) and not g.fail(now=2)
    assert g.fail(now=3)  # lần thứ 3 bật khóa chung
    assert g.locked_for("la", now=4) > 0
    assert g.locked_for("nha", now=4) == 0  # IP đã từng nhập đúng vẫn vào được
    assert g.locked_for("la", now=64) == 0


def test_rate_limit_unit():
    r = S.RateLimit(per_min=3)
    assert all(r.allow("a", now=0) for _ in range(3))
    assert not r.allow("a", now=0) and r.allow("b", now=0)
    assert r.allow("a", now=20.5)  # 3/phút: sau 20 giây hồi 1 lượt


def test_distributed_guessing_global_lock():
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_TRUST_PROXY": "1", "KHK_AUTH_GLOBAL_MAX_FAILS": "4"})
    try:
        assert jreq(f"{url}/api/mon", headers=_bearer(PIN, "198.51.100.1"))[0] == 200  # người nhà vào trước
        for i in range(4):  # mỗi IP sai một lần, không IP nào tự bị khóa
            jreq(f"{url}/api/mon", headers=_bearer("000000", f"203.0.113.{i + 1}"))
        s, _, d = jreq(f"{url}/api/mon", headers=_bearer(PIN, "203.0.113.99"))
        assert s == 429 and d["error"]["code"] == "AUTH_LOCKED"  # IP lạ: chờ, dù đúng mã
        assert jreq(f"{url}/api/mon", headers=_bearer(PIN, "198.51.100.1"))[0] == 200
    finally:
        srv.shutdown()
        srv.server_close()


def test_forwarded_for_first_entry_cannot_dodge_lock():
    """Người gửi tự ghi mục đầu của X-Forwarded-For; proxy thêm IP thật ở cuối. Đổi mục đầu không né được khóa."""
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_AUTH_MAX_FAILS": "2", "KHK_TRUST_PROXY": "1"})
    try:
        for i in range(2):
            jreq(f"{url}/api/mon", headers={"Authorization": "Bearer 000000",
                                            "X-Forwarded-For": f"10.0.0.{i}, 203.0.113.5"})
        s = jreq(f"{url}/api/mon", headers={"Authorization": f"Bearer {PIN}",
                                            "X-Forwarded-For": "10.9.9.9, 203.0.113.5"})[0]
        assert s == 429
    finally:
        srv.shutdown()
        srv.server_close()


def test_rate_limit_and_headers():
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_RATE_PER_MIN": "5"})
    try:
        codes = [jreq(f"{url}/api/health")[0] for _ in range(7)]
        assert codes[:5] == [200] * 5 and codes[-1] == 429
    finally:
        srv.shutdown()
        srv.server_close()
    srv, url = _start({"KHK_TOKEN": PIN, "KHK_COMPUTE_PER_MIN": "1"})
    try:
        body = {"question": "thử", "method": "time", "datetime": "2026-11-24 09:00"}
        jreq(f"{url}/api/mai-hoa", body, headers=_bearer(PIN))
        s, h, d = jreq(f"{url}/api/mai-hoa", body, headers=_bearer(PIN))
        assert s == 429 and d["error"]["code"] == "RATE_LIMIT"
        assert "noindex" in h["X-Robots-Tag"] and "object-src 'none'" in h["Content-Security-Policy"]
        assert h["Cross-Origin-Opener-Policy"] == "same-origin" and "camera=()" in h["Permissions-Policy"]
    finally:
        srv.shutdown()
        srv.server_close()


def test_idle_connection_is_dropped():
    import socket
    import time
    srv, url = _start({"KHK_IO_TIMEOUT_S": "1"})
    try:
        port = srv.server_address[1]
        c = socket.create_connection(("127.0.0.1", port))
        c.sendall(b"GET / HTTP/1.1\r\n")  # không gửi hết header (kiểu slowloris)
        c.settimeout(5)
        t = time.monotonic()
        assert c.recv(100) == b""  # máy chủ tự đóng
        assert time.monotonic() - t < 4
        c.close()
    finally:
        srv.shutdown()
        srv.server_close()
