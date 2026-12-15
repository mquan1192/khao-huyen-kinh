"""Audit Q Kit 15/12/2026: trần tính toán chung, bộ đệm kết quả, khóa IPv6 theo /64, lỗi 500 không lộ tên lớp."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from pathlib import Path

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import khk_api as A  # noqa: E402
import server as S  # noqa: E402
from test_server import _start, jreq, req  # noqa: E402


def test_ip_key_groups_ipv6_by_64():
    assert S.ip_key("203.0.113.7") == "203.0.113.7"
    assert S.ip_key("2001:db8:1:2:aaaa::1") == S.ip_key("2001:db8:1:2:ffff::9") == "2001:db8:1:2::/64"
    assert S.ip_key("2001:db8:1:3::1") != S.ip_key("2001:db8:1:2::1")
    assert S.ip_key("::ffff:198.51.100.4") == "198.51.100.4"
    assert S.ip_key("khong-phai-ip") == "khong-phai-ip"


def test_result_cache_lru_and_ttl():
    c = S.ResultCache(2, 10)
    k1, k2, k3 = (S.ResultCache.key("tu-vi", "json", b) for b in (b"1", b"2", b"3"))
    c.put(k1, 200, b"a", now=0)
    c.put(k2, 200, b"b", now=0)
    assert c.get(k1, now=1) == (200, b"a")  # k1 mới dùng, k2 cũ nhất
    c.put(k3, 422, b"c", now=1)
    assert c.get(k2, now=1) is None and c.get(k3, now=1) == (422, b"c")
    assert c.get(k1, now=11) is None  # quá hạn
    off = S.ResultCache(0, 10)
    off.put(k1, 200, b"a")
    assert off.get(k1) is None


def test_cache_hit_skips_global_limit_and_compute():
    srv, url = _start({"KHK_COMPUTE_GLOBAL_PER_MIN": "1"})
    try:
        body = A.MON["bat-tu"].vi_du
        s1, _, d1 = jreq(f"{url}/api/bat-tu", body)
        s2, _, d2 = jreq(f"{url}/api/bat-tu", body)  # lấy từ bộ đệm, không tốn suất tính
        assert s1 == s2 == 200 and d1 == d2
        other = dict(body, query_year=2030)
        s3, _, d3 = jreq(f"{url}/api/bat-tu", other)  # phép tính thứ hai trong phút: vượt trần chung
        assert s3 == 503 and d3["error"]["code"] == "BUSY"
    finally:
        srv.shutdown()
        srv.server_close()


def test_journal_not_cached():
    assert "van-menh" in S.ResultCache.SKIP


def test_json_is_compact():
    srv, url = _start({})
    try:
        _, _, raw = req(f"{url}/api/health")
        assert b"\n" not in raw.strip()
    finally:
        srv.shutdown()
        srv.server_close()


def test_internal_error_hides_class_name(monkeypatch):
    srv, url = _start({})
    def boom(*a, **k):
        raise KeyError("bi-mat")
    monkeypatch.setitem(S.COMPOSITE, "bat-trach", boom)
    try:
        s, _, d = jreq(f"{url}/api/bat-trach", {"x": 1})
        assert s == 500 and d["error"]["code"] == "INTERNAL"
        assert "KeyError" not in d["error"]["message"] and "bi-mat" not in str(d)
    finally:
        srv.shutdown()
        srv.server_close()


def test_static_cache_follows_file_change(tmp_path):
    f = tmp_path / "a.txt"
    f.write_text("mot")
    c = S.StaticCache()
    b1, e1 = c.get(f)
    f.write_text("hai-khac")
    b2, e2 = c.get(f)
    assert b1 == b"mot" and b2 == b"hai-khac" and e1 != e2
