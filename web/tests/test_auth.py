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
