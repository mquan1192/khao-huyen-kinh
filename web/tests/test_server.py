"""Test web/API KHK: chạy máy chủ thật trên cổng ngẫu nhiên, gọi qua HTTP như trình duyệt."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import json
import threading
import urllib.error
import urllib.request
from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import khk_api as A  # noqa: E402
import server as S  # noqa: E402


def _start(env: dict[str, str]):
    cfg = S.Config({"KHK_PORT": "0", **env})
    srv = S.make_server(cfg)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, f"http://127.0.0.1:{srv.server_address[1]}"


@pytest.fixture(scope="module")
def base():
    srv, url = _start({"KHK_CORS_ORIGINS": "https://nha.example", "KHK_FRAME_ANCESTORS": "https://nha.example"})
    yield url
    srv.shutdown()
    srv.server_close()


@pytest.fixture(scope="module")
def secured():
    srv, url = _start({"KHK_TOKEN": "bi-mat"})
    yield url
    srv.shutdown()
    srv.server_close()


def req(url, body=None, headers=None, method=None, raw=None):
    data = raw if raw is not None else (json.dumps(body, ensure_ascii=False).encode() if body is not None else None)
    h = {"Content-Type": "application/json"} if data is not None else {}
    h.update(headers or {})
    r = urllib.request.Request(url, data=data, headers=h, method=method)
    try:
        with urllib.request.urlopen(r, timeout=60) as resp:
            return resp.status, dict(resp.headers), resp.read()
    except urllib.error.HTTPError as e:
        return e.code, dict(e.headers), e.read()


def jreq(*a, **k):
    status, headers, body = req(*a, **k)
    return status, headers, json.loads(body)


def test_health_and_catalog(base):
    s, _, d = jreq(f"{base}/api/health")
    assert s == 200 and d["ok"] and d["auth_required"] is False
    s, _, d = jreq(f"{base}/api/mon")
    assert s == 200 and {m["key"] for m in d["mon"]} == set(A.MON)


@pytest.mark.parametrize("key", list(A.MON))
def test_every_mon_runs_its_example(base, key):
    """Mỗi môn chạy được ví dụ khai trong catalog và trả đúng schema CLI của môn đó."""
    s, _, d = jreq(f"{base}/api/{key}", A.MON[key].vi_du)
    assert s == 200, d
    assert d["ok"] is True
    assert d.get("schema", d.get("profile", "")).startswith("KHK_")


def test_api_matches_cli_output(base):
    """API không biến đổi kết quả: trùng khớp với chạy CLI trực tiếp."""
    import subprocess
    payload = A.MON["tu-vi"].vi_du
    cli = subprocess.run([sys.executable, str(A.MON["tu-vi"].path), "--input", "-"], input=json.dumps(payload),
                         capture_output=True, text=True, env=A._env(), cwd=str(A.REPO), check=True)
    _, _, d = jreq(f"{base}/api/tu-vi", payload)
    assert d == json.loads(cli.stdout)


def test_la_so_shows_khoi_viet_hoa_linh_as_variant(base):
    """Trang Xem lá số bật an Khôi Việt, Hỏa Linh; sao an theo profile thứ cấp phải mang nhãn để giao diện gắn dấu °."""
    body = {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026}
    _, _, off = jreq(f"{base}/api/tu-vi", body)
    _, _, on = jreq(f"{base}/api/tu-vi", {**body, "secondary_aux_profiles": True})
    marked = lambda d: {s["vi"]: p["branch"] for p in d["chart"]["palaces"] for s in p["aux_stars"] if s.get("profile")}
    assert marked(off) == {}
    # Canh Ngọ, giờ Mùi: Khôi Sửu, Việt Mùi (甲戊庚牛羊); Hỏa từ Sửu, Linh từ Mão đếm thuận 7 cung.
    assert marked(on) == {"Thiên Khôi": "丑", "Thiên Việt": "未", "Hỏa Tinh": "申", "Linh Tinh": "戌"}
    assert any("SECONDARY_AUX_PROFILE_ENABLED" in w for w in on["warnings"])
    app = (A.REPO / "web" / "static" / "app.js").read_text(encoding="utf-8")
    assert "secondary_aux_profiles: true" in app and "s.profile ?" in app and '"° dị bản"' in app
    gloss = (A.REPO / "web" / "static" / "glossary.js").read_text(encoding="utf-8")
    assert '"° dị bản"' in gloss


def test_la_so_has_minor_stars_and_full_mode(base):
    """API trả tạp diệu kèm lớp nguồn; giao diện có nút Gọn / Đủ sao, nhãn Tuần Triệt và chú giải cho từng sao."""
    _, _, d = jreq(f"{base}/api/tu-vi", {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam"})
    minor = {m["vi"]: (p["branch"], m["tier"]) for p in d["chart"]["palaces"] for m in p["minor_stars"]}
    assert len(minor) == 19 and minor["Bác Sĩ"] == ("申", "TOAN_THU") and minor["Thiên Khốc"] == ("子", "TOAN_THU")
    assert d["chart"]["tuan_triet"]["triet_vi"] == ["Ngọ", "Mùi"] and d["chart"]["menh_chu"]["vi"] == "Lộc Tồn"
    _, _, v = jreq(f"{base}/api/tu-vi", {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "vn_stars": True})
    vn = {m["vi"]: p["branch"] for p in v["chart"]["palaces"] for m in p["minor_stars"] if m["tier"] == "SACH_VIET"}
    assert len(vn) == 38 and vn["Đào Hoa"] == "卯" and vn["Thái Tuế"] == "午"
    minor |= dict.fromkeys(vn)
    app = (A.REPO / "web" / "static" / "app.js").read_text(encoding="utf-8")
    assert "p.minor_stars" in app and '"Đủ sao"' in app and "p.triet" in app and "c.menh_chu" in app
    assert "vn_stars: true" in app and '"ᵛ sách Việt"' in app and 'tier === "SACH_VIET"' in app
    gloss = (A.REPO / "web" / "static" / "glossary.js").read_text(encoding="utf-8")
    for name in list(minor) + ["Tuần", "Triệt", "Mệnh chủ", "Thân chủ", "ᵛ sách Việt"]:
        assert f'"{name}"' in gloss or f'"{name} (sao)"' in gloss, name


def test_glass_layer_and_palace_pick():
    """Lớp kính: fx.js giữ giao diện khkFx, tôn trọng "giảm chuyển động"; lá số gắn chỉ số địa chi để sáng tam phương tứ chính."""
    static = A.REPO / "web" / "static"
    fx = (static / "fx.js").read_text(encoding="utf-8")
    css = (static / "fx.css").read_text(encoding="utf-8")
    app = (static / "app.js").read_text(encoding="utf-8")
    assert "window.khkFx" in fx and "burst(" in fx and "refresh(" in fx
    assert "prefers-reduced-motion" in fx and "document.hidden" in fx
    assert "(i + 4) % 12" in fx and "(i + 8) % 12" in fx and "(i + 6) % 12" in fx
    assert '"data-chi"' in app and "子丑寅卯辰巳午未申酉戌亥" in app
    assert "backdrop-filter" in css and "@supports not" in css and "forced-colors" in css
    assert "http" not in css.replace("http://www.w3.org", "") and "import" not in fx


@pytest.mark.parametrize("key,fmt", [("luc-hao", "text"), ("mai-hoa", "text"), ("trach-nhat", "text"), ("van-menh", "md")])
def test_text_formats(base, key, fmt):
    s, _, d = jreq(f"{base}/api/{key}?format={fmt}", A.MON[key].vi_du)
    assert s == 200 and d["ok"] and d["format"] == fmt and len(d["text"]) > 50


def test_domain_error_keeps_ask_user(base):
    s, _, d = jreq(f"{base}/api/tu-vi", {"calendar_type": "solar", "birth_time": "1990-05-15 23:30", "gender": "nam"})
    assert s == 422 and d["ok"] is False
    assert d["error"]["code"] == "LATE_ZI_RULE_REQUIRED" and d["ask_user"]
    s, _, d = jreq(f"{base}/api/luc-hao?format=text", {"question": "x", "cast_time": "2026-11-22 09:30"})
    assert s == 422 and d["error"]["code"] == "LINES_REQUIRED"


def test_tu_vi_bad_date_or_utc_is_422_not_500():
    """KA-01: Tử Vi chặn ngày dương không có thật và múi giờ ngoài -12…14 như Bát Tự (422, câu tiếng Việt).

    Máy chủ riêng: các test khác dùng chung giới hạn 30 phép tính mỗi phút của fixture `base`."""
    srv, url = _start({"KHK_COMPUTE_PER_MIN": "1000"})
    try:
        for extra in ({"birth_time": "1990-02-30 14:30"}, {"utc_offset": 30}, {"utc_offset": 24}):
            body = {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam"} | extra
            s, _, d = jreq(f"{url}/api/tu-vi", body)
            assert s == 422 and d["ok"] is False and d["ask_user"], d
            assert d["error"]["code"] in {"INVALID_BIRTH_TIME", "UTC_OFFSET_INVALID"}
            assert "quản trị" not in d["error"]["message"]
            s, _, d = jreq(f"{url}/api/xuat-md", {"kind": "la-so", "input": body})
            assert s == 422 and d["ok"] is False, d
    finally:
        srv.shutdown()
        srv.server_close()


def test_bad_requests(base):
    assert jreq(f"{base}/api/khong-co", {})[0] == 404
    assert jreq(f"{base}/api/tu-vi", raw=b"{not json")[0] == 400
    assert jreq(f"{base}/api/tu-vi", [1, 2])[0] == 400
    assert jreq(f"{base}/api/tu-vi?format=md", {})[0] == 400
    assert jreq(f"{base}/api/tu-vi", raw=b"{}", headers={"Content-Type": "text/plain"})[0] == 415
    assert jreq(f"{base}/api/tu-vi", {"x": "a" * (A.MAX_INPUT_BYTES + 10)})[0] == 413
    assert jreq(f"{base}/api/tu-vi")[0] == 405


def test_trach_nhat_actions(base):
    s, _, d = jreq(f"{base}/api/trach-nhat/actions")
    assert s == 200 and d["actions"]["嫁娶"]
    # Danh sách gọn "Việc khác…" của web (CN_COMMON trong chon-ngay.js) chỉ được dùng việc engine có,
    # không trùng nhau và không trùng 9 ô việc chính.
    import re
    from pathlib import Path
    js = (Path(__file__).resolve().parents[1] / "static" / "chon-ngay.js").read_text(encoding="utf-8")
    block = js[js.index("const CN_COMMON = ["):js.index("const CN_ALL")]
    common = re.findall(r'"([\u3400-\u9fff]+)"', block)
    main = re.findall(r'\["([\u3400-\u9fff]+)", "', js[js.index("const CN_ACTIONS = ["):js.index("const CN_COMMON")])
    assert 15 <= len(common) <= 30 and len(set(common)) == len(common)
    assert not set(common) - set(d["actions"]) and not set(common) & set(main) and len(main) == 9


def test_static_and_security_headers(base):
    s, h, body = req(f"{base}/")
    assert s == 200 and b"app.js" in body
    assert "frame-ancestors https://nha.example" in h["Content-Security-Policy"]
    assert h["X-Content-Type-Options"] == "nosniff"
    for f in ("app.js", "style.css", "embed.js"):
        assert req(f"{base}/{f}")[0] == 200
    assert req(f"{base}/../server.py")[0] == 404
    assert req(f"{base}/%2e%2e/server.py")[0] == 404


def test_static_etag_304(base):
    """KA-08: tệp tĩnh có ETag theo nội dung; hỏi lại bằng If-None-Match thì nhận 304 không thân."""
    import hashlib
    s, h, body = req(f"{base}/app.js")
    etag = h["ETag"]
    assert s == 200 and h["Cache-Control"] == "no-cache"
    assert etag == '"' + hashlib.sha256(body).hexdigest()[:32] + '"'
    for inm in (etag, f"W/{etag}", f'"khac", {etag}', "*"):
        s2, h2, b2 = req(f"{base}/app.js", headers={"If-None-Match": inm})
        assert s2 == 304 and b2 == b"" and h2["ETag"] == etag, inm
        assert h2["X-Content-Type-Options"] == "nosniff" and "Content-Security-Policy" in h2
    s3, _, b3 = req(f"{base}/app.js", headers={"If-None-Match": '"khac"'})
    assert s3 == 200 and b3 == body
    # Tệp khác có ETag khác; trang chủ cũng có ETag.
    assert req(f"{base}/style.css")[1]["ETag"] != etag and "ETag" in req(f"{base}/")[1]


@pytest.mark.parametrize("header, ok", [(None, False), ("", False), ('"a"', True), ('W/"a"', True), ('"b", "a"', True),
                                        ("*", True), ('"b"', False), ('"a', False)])
def test_etag_matches(header, ok):
    assert S.etag_matches(header, '"a"') is ok


def test_cors(base):
    s, h, _ = req(f"{base}/api/mon", headers={"Origin": "https://nha.example"})
    assert h.get("Access-Control-Allow-Origin") == "https://nha.example"
    s, h, _ = req(f"{base}/api/mon", headers={"Origin": "https://la.example"})
    assert "Access-Control-Allow-Origin" not in h
    s, h, _ = req(f"{base}/api/tu-vi", method="OPTIONS", headers={"Origin": "https://nha.example"})
    assert s == 204 and "POST" in h["Access-Control-Allow-Methods"]


def test_token(secured):
    assert jreq(f"{secured}/api/health")[2]["auth_required"] is True
    assert jreq(f"{secured}/api/mon")[0] == 401
    assert jreq(f"{secured}/api/mon", headers={"Authorization": "Bearer sai"})[0] == 401
    assert jreq(f"{secured}/api/mon", headers={"Authorization": "Bearer bi-mat"})[0] == 200
    assert jreq(f"{secured}/api/mon?token=bi-mat")[0] == 200
    assert jreq(f"{secured}/api/tu-vi", A.MON["tu-vi"].vi_du)[0] == 401
    assert req(f"{secured}/")[0] == 200  # trang tĩnh không chứa dữ liệu


def test_refuse_public_bind_without_token():
    with pytest.raises(SystemExit):
        S.Config({"KHK_HOST": "0.0.0.0"}).check()
    S.Config({"KHK_HOST": "0.0.0.0", "KHK_TOKEN": "x"}).check()
    S.Config({"KHK_HOST": "0.0.0.0", "KHK_ALLOW_NO_TOKEN": "1"}).check()
    S.Config({"KHK_HOST": "127.0.0.1"}).check()
    S.Config({"KHK_HOST": "localhost"}).check()


def test_base_path_behind_proxy():
    """Sau reverse proxy ở /khk: nhận cả đường dẫn còn tiền tố và đã bị cắt; /khk chuyển về /khk/."""
    srv, url = _start({"KHK_BASE_PATH": "/khk/"})
    try:
        assert jreq(f"{url}/khk/api/health")[2]["ok"] is True
        assert jreq(f"{url}/api/health")[2]["ok"] is True
        s, _, d = jreq(f"{url}/khk/api/tu-vi", A.MON["tu-vi"].vi_du)
        assert s == 200 and d["ok"]
        s, _, body = req(f"{url}/khk/")
        assert s == 200 and b"app.js" in body
        assert req(f"{url}/khk/app.js")[0] == 200

        class NoRedirect(urllib.request.HTTPRedirectHandler):
            def redirect_request(self, *a, **k):
                return None
        opener = urllib.request.build_opener(NoRedirect)
        try:
            opener.open(f"{url}/khk?embed=1", timeout=10)
            raise AssertionError("cần chuyển hướng")
        except urllib.error.HTTPError as e:
            assert e.code == 301 and e.headers["Location"] == "/khk/?embed=1"
    finally:
        srv.shutdown()
        srv.server_close()


def test_bat_tu_additions_reach_api_and_page(base):
    """API Bát Tự trả nạp âm, trường sinh, tuần không, hợp xung, thần sát; trang hiện và có chú giải cho từng tên."""
    _, _, d = jreq(f"{base}/api/bat-tu", {"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026})
    assert d["pillars"]["hour"]["nap_am"]["vi"] == "Dương Liễu Mộc" and d["pillars"]["month"]["truong_sinh"]["vi"] == "Trường Sinh"
    assert d["tuan_khong"]["day"]["void_vi"] == ["Thân", "Dậu"] and d["relations"][0]["text_vi"] == "Ngọ hợp Mùi"
    hit = {t["vi"] for t in d["than_sat"] if t["at"]}
    assert {"Thiên Ất Quý Nhân", "Vong Thần", "Kiếp Sát", "Quả Tú", "Nguyệt Đức"} <= hit
    static = A.REPO / "web" / "static"
    app = (static / "app.js").read_text(encoding="utf-8")
    assert "p.nap_am" in app and "r.than_sat" in app and '"Hợp xung"' in app and "ln.than_sat_hits" in app
    gloss = (static / "glossary.js").read_text(encoding="utf-8")
    assert "el.dataset.gloss" in gloss
    names = {t["vi"] for t in d["than_sat"]} - {"Hàm Trì (Đào Hoa)", "Không Vong"} | {"Hàm Trì", "Nạp âm", "Can hợp", "Lục xung", "Tam hình", "Lục hại"}
    for name in names:
        assert f'"{name}"' in gloss or f'"{name} (Bát Tự)"' in gloss, name


def test_am_nhan_reference_reaches_api_and_page(base):
    """Nhận can âm: API trả ở than_sat_tham_khao (không có trong than_sat); trang hiện nhóm "Tham khảo" riêng, có chú giải."""
    _, _, d = jreq(f"{base}/api/bat-tu", {"birth_time": "1990-01-22 10:00", "sex": "nam", "query_year": 2026})
    rows = d["than_sat_tham_khao"]
    assert rows and all(r["scored"] is False and r["variant"] for r in rows)
    assert not [t for t in d["than_sat"] if t["id"] == "duong_nhan_am"]
    P = d["pillars"]
    assert any(P[k]["branch"] in r["targets"] for r in rows for k in ("year", "month", "day", "hour"))
    static = A.REPO / "web" / "static"
    app = (static / "app.js").read_text(encoding="utf-8")
    assert "r.than_sat_tham_khao" in app and '"Tham khảo"' in app and "không tính điểm" in app
    gloss = (static / "glossary.js").read_text(encoding="utf-8")
    assert '"Nhận can âm"' in gloss


def _pipelined(url: str, first: bytes) -> bytes:
    """Gửi một POST bị từ chối rồi GET /api/health trên cùng một kết nối; trả về mọi byte nhận được."""
    import socket
    from urllib.parse import urlsplit
    u = urlsplit(url)
    second = b"GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n"
    with socket.create_connection((u.hostname, u.port), timeout=5) as s:
        s.sendall(first + second)
        out = b""
        try:
            while chunk := s.recv(65536):
                out += chunk
                if out.count(b"HTTP/1.1 ") >= 2 and out.rstrip().endswith(b"}"):
                    break
        except socket.timeout:
            pass
    return out


def _post(path: str, body: bytes, token: str | None = None) -> bytes:
    auth = f"Authorization: Bearer {token}\r\n".encode() if token else b""
    return (f"POST {path} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n"
            f"Content-Length: {len(body)}\r\n").encode() + auth + b"\r\n" + body


@pytest.mark.parametrize("case", ["unauthorized", "rate_limited", "not_found", "content_type"])
def test_rejected_post_body_does_not_poison_keep_alive(case):
    """Từ chối POST trước khi đọc thân (401, 429, 404, 415) không được để thân JSON còn trên kết nối
    keep-alive: trước đây thân bị đọc thành dòng yêu cầu kế tiếp và trả 400 'Bad request syntax' hoặc
    501 'Unsupported method' (khi thân JSON viết liền không dấu cách)."""
    srv, url = _start({"KHK_TOKEN": "bi-mat", "KHK_COMPUTE_PER_MIN": "1"})
    try:
        body = json.dumps(A.MON["tu-vi"].vi_du).encode()
        if case == "unauthorized":
            first = _post("/api/tu-vi", body)
        elif case == "rate_limited":
            assert jreq(f"{url}/api/tu-vi", A.MON["tu-vi"].vi_du,
                        headers={"Authorization": "Bearer bi-mat"})[0] == 200
            first = _post("/api/tu-vi", body, "bi-mat")
        elif case == "not_found":
            first = _post("/api/khong-co", body, "bi-mat")
        else:
            first = _post("/api/tu-vi", body, "bi-mat").replace(b"application/json", b"text/plain")
        out = _pipelined(url, first)
        expect = {"unauthorized": b"401", "rate_limited": b"429", "not_found": b"404", "content_type": b"415"}[case]
        assert out.startswith(b"HTTP/1.1 " + expect), out[:200]
        assert b"Bad request syntax" not in out and b"Unsupported method" not in out, out
        # Hoặc máy chủ đóng kết nối sau câu từ chối, hoặc đọc bỏ thân rồi trả đúng /api/health.
        assert out.count(b"HTTP/1.1 ") == 1 and b"Connection: close" in out \
            or out.count(b"HTTP/1.1 200") == 1 and b'"api_version"' in out, out
    finally:
        srv.shutdown()
        srv.server_close()


def test_cli_failure_hides_traceback(capsys):
    """K-05: trình duyệt chỉ nhận câu cố định; traceback chỉ vào log máy chủ."""
    import khk_api
    msg = khk_api._tail('Traceback (most recent call last):\n  File "/opt/khk/x.py", line 3\nValueError: boom')
    assert msg == khk_api.CLI_FAILED_MESSAGE
    assert "Traceback" not in msg and "/opt/khk" not in msg
    assert "ValueError: boom" in capsys.readouterr().err


def test_form_time_defaults_read_when_form_opens():
    """K-01: giờ và năm mặc định là hàm, field() gọi lúc dựng form."""
    src = (Path(__file__).resolve().parents[1] / "static" / "app.js").read_text(encoding="utf-8")
    assert "value: nowStr()" not in src and src.count("value: nowStr }") == 3
    assert "const thisYear = () =>" in src
    assert 'typeof f.value === "function" ? f.value() : f.value' in src


@pytest.mark.parametrize("key", ["tu-vi", "bat-tu", "van-menh"])
@pytest.mark.parametrize("year", [99999, 1899, 2101, -5, 2100.5])
def test_query_year_range(key, year):
    """K-06: Năm xem ngoài 1900–2100 bị chặn trước khi gọi CLI (CLI báo nửa tiếng Anh), câu báo tiếng Việt."""
    with pytest.raises(A.ApiError) as e:
        A.run_mon(key, {**A.MON[key].vi_du, "query_year": year})
    assert (e.value.status, e.value.code, e.value.message) == (422, "QUERY_YEAR_OUT_OF_RANGE", "năm xem phải từ 1900 đến 2100")


def test_query_year_range_over_http(base):
    """Qua HTTP: ngoài khoảng ra 422 kèm câu tiếng Việt; hai đầu khoảng vẫn tính được (Bát Tự không vướng năm sinh)."""
    s, _, d = jreq(f"{base}/api/tu-vi", {**A.MON["tu-vi"].vi_du, "query_year": 99999})
    assert s == 422 and d == {"ok": False, "error": {"code": "QUERY_YEAR_OUT_OF_RANGE", "message": "năm xem phải từ 1900 đến 2100"}, "ask_user": []}
    for year in (1900, 2100):
        s, _, d = jreq(f"{base}/api/bat-tu", {**A.MON["bat-tu"].vi_du, "query_year": year})
        assert s == 200 and d["ok"], d


def test_query_year_range_in_form():
    """K-06: ô Năm xem (ba form môn và trang Xem lá số) có min/max và câu báo tiếng Việt."""
    src = (Path(__file__).resolve().parents[1] / "static" / "app.js").read_text(encoding="utf-8")
    assert "const YEAR_MIN = 1900, YEAR_MAX = 2100;" in src
    assert (A.QUERY_YEAR_MIN, A.QUERY_YEAR_MAX) == (1900, 2100)
    assert src.count('label: "Năm xem", type: "number", value: thisYear, year: true }') == 3
    assert 'limitYear(h("input", { name: "qy"' in src
    assert "`Năm xem phải từ ${YEAR_MIN} đến ${YEAR_MAX}.`" in src


def test_beginner_wording():
    """K-07..K-10: chân trang ẩn ở màn mật mã; hướng dẫn tả đúng nút cỡ chữ; nút Chọn ngày khác ô "Xem lịch";
    trang Mai Hoa không hiện chữ kỹ thuật; mã lỗi không in ra."""
    static = Path(__file__).resolve().parents[1] / "static"
    app = (static / "app.js").read_text(encoding="utf-8")
    html = (static / "index.html").read_text(encoding="utf-8")
    cn = (static / "chon-ngay.js").read_text(encoding="utf-8")
    guide = (static / "huong-dan.js").read_text(encoding="utf-8")
    assert '$("foot").hidden = true;' in app and '$("foot").hidden = false;' in app
    assert "<b>Aa</b>" not in html and "bấm chữ <b>A</b> lớn hơn ở góc trên" in html
    assert 'aria-label="Chữ to"' in html
    assert '"Tìm ngày hợp")' in cn and '"Xem lịch")' not in cn
    assert "bấm Tìm ngày hợp" in guide and "bấm Xem lịch" not in guide
    assert 'const BEGINNER = new Set(["mai-hoa"]);' in app
    assert 'BEGINNER.has(mon.key) ? null : h("label", { class: "row" }, h("span", {}, "Thêm trường JSON")' in app
    assert 'BEGINNER.has(mon.key) ? "" : rawJson(r, false)' in app
    assert "h(\"small\", {}, e.code" not in app
