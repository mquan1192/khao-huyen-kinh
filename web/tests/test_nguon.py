"""Trang "Về KHK": nguon.json khớp sổ nguồn, mỗi nguồn ngoài cổ thư có bằng chứng trong repo, trang được nối vào web."""
from __future__ import annotations

import json
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
STATIC = ROOT / "web" / "static"
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "web" / "tools"))
import gen_nguon as G  # noqa: E402


def test_json_up_to_date():
    assert (STATIC / "nguon.json").read_text(encoding="utf-8") == G.dumps(G.build())


def test_every_work_listed_once():
    works = yaml.safe_load(G.WORKS.read_text(encoding="utf-8"))["works"]
    thu_muc = yaml.safe_load(G.THU_MUC.read_text(encoding="utf-8"))["works"]
    doc = json.loads((STATIC / "nguon.json").read_text(encoding="utf-8"))
    assert sorted(s["han"] for s in doc["sach"]) == sorted(w["han"] for w in works + thu_muc)
    assert {s["mon"] for s in doc["sach"]} == {m["key"] for m in doc["mon"]}
    ledger = {w["han"] for w in works}
    for s in doc["sach"]:
        # Chỉ sách trong sổ nguồn mới được mang nhãn "đang trích" hoặc "trong sổ"; thư mục thì không.
        assert (s["lop"] in ("trich", "so")) == (s["han"] in ledger), s["han"]
        if s["lop"] == "thu_muc":
            assert s["url"] and s["noi"] in ("ws", "wp"), s["han"]
        else:
            # Có đường dẫn thì phải là bản đã định vị; chưa tìm được thì không có đường dẫn.
            assert bool(s["url"]) == (s["ban"] in ("co", "mot_phan")), s["han"]
        assert not s["url"] or s["url"].startswith("https://zh.wiki")


def _has(path: str, text: str) -> bool:
    f = ROOT / path
    return f.is_file() and text in f.read_text(encoding="utf-8")


def test_used_works_are_quoted_in_code():
    khac = yaml.safe_load(G.KHAC.read_text(encoding="utf-8"))
    for wid, (path, text) in khac["dang_dung"].items():
        assert _has(path, text), f"{wid}: {path} không nhắc {text}"


def test_other_sources_have_evidence_in_repo():
    khac = yaml.safe_load(G.KHAC.read_text(encoding="utf-8"))
    keys = [g["key"] for g in khac["nhom"]]
    assert len(keys) == len(set(keys))
    for g in khac["nhom"]:
        assert g["muc"], g["key"]
        for m in g["muc"]:
            path, text = m["chung"]
            assert _has(path, text), f"{m['ten']}: {path} không có «{text}»"
            assert not m.get("url") or m["url"].startswith("https://")


def test_page_wired():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert html.index('src="ve-khk.js"') < html.index('src="app.js"')
    assert 'href="ve-khk.css"' in html and 'href="#ve-khk"' in html
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert 'key === "ve-khk"' in app and 'href: "#ve-khk"' in app
    js = (STATIC / "ve-khk.js").read_text(encoding="utf-8")
    assert "function showVeKhk" in js and "nguon.json" in js
    assert "innerHTML" not in js  # chỉ dựng bằng DOM, không chèn HTML


def test_reading_ledger_reaches_page():
    """Sổ sách đã đọc (sources/doc_sach_tong_hop.json) vào nguon.json và trang Về KHK: số tổng khớp sổ, mỗi sách đã đọc có dấu."""
    so = json.loads(G.DOC.read_text(encoding="utf-8"))
    doc = json.loads((STATIC / "nguon.json").read_text(encoding="utf-8"))
    read = [s for s in doc["sach"] if s["doc"]]
    assert doc["doc"]["bo"] == len(read) == so["tong"]["so_bo_da_doc"]
    assert doc["doc"]["toan_bo"] == so["tong"]["so_bo_doc_toan_bo"] and doc["doc"]["phieu"] == so["tong"]["so_phieu"]
    assert doc["doc"]["diem"] == len(yaml.safe_load(G.DOI_CHIEU.read_text(encoding="utf-8"))["items"])
    assert {s["doc"]["cach"] for s in read} == {"toan_bo", "doan"}
    js = (STATIC / "ve-khk.js").read_text(encoding="utf-8")
    assert "d.doc" in js and '"Đã đọc"' in js and "điểm đối chiếu" in js
