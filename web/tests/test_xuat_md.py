"""Xuất Markdown (web/xuat_md.py): đủ phần, bảng không vỡ, Mermaid tắt được và luôn có bảng thay thế."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import re
from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import khk_api as A  # noqa: E402
import xuat_md as M  # noqa: E402
from test_server import _start, jreq  # noqa: E402
from _js import app_text, gloss_text  # noqa: E402

LA_SO = {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026,
         "utc_offset": 7, "secondary_aux_profiles": True, "vn_stars": True}
MAI_HOA = {"question": "Hỏi việc | có dấu gạch", "method": "time", "cast_time": "2026-11-22 09:30"}
RUN = lambda k, pl: A.run_mon(k, pl, "json")  # noqa: E731


@pytest.fixture(scope="module")
def la_so():
    return M.build({"kind": "la-so", "input": LA_SO}, RUN)


@pytest.fixture(scope="module")
def mai_hoa():
    return M.build({"kind": "mai-hoa", "input": MAI_HOA}, RUN)


def tables(md: str) -> list[list[str]]:
    """Các bảng trong file, bỏ qua khối mã."""
    out, cur, code = [], [], False
    for line in md.split("\n"):
        if line.startswith("```"):
            code = not code
        if not code and line.startswith("|"):
            cur.append(line)
        elif cur:
            out.append(cur)
            cur = []
    return out + ([cur] if cur else [])


def assert_tables_ok(md: str) -> None:
    ts = tables(md)
    assert ts
    for t in ts:
        assert len(t) >= 3, t
        assert re.fullmatch(r"\|(:?-{3,}:?\|)+", t[1]), t[1]
        widths = {len(re.findall(r"(?<!\\)\|", row)) for row in t}
        assert len(widths) == 1, t  # mọi dòng cùng số cột


def test_la_so_has_all_parts_and_valid_tables(la_so):
    md = la_so["text"]
    assert la_so["ok"] and la_so["schema"] == M.SCHEMA
    assert la_so["filename"] == "khk-la-so-1990-05-15-nam.md"
    for head in ("# Lá số", "## Lá số Tử Vi", "### Tam phương tứ chính của cung Mệnh", "## Bát Tự (bốn trụ)",
                 "### Đại vận (vận 10 năm)", "## Hướng nhà (Bát Trạch)", "# Sổ vận mệnh (phần chữ chi tiết)",
                 "## 5. Lời sách"):
        assert f"\n{head}\n" in "\n" + md, head
    assert "không phải lời đoán" in md
    assert_tables_ok(md)
    assert "null" not in md and "None" not in md and "undefined" not in md


def test_tu_vi_grid_is_4x4_with_all_twelve_palaces(la_so):
    grid = tables(la_so["text"])[1]  # bảng 0 là thông tin chung
    assert len(grid) == 6  # dòng đầu để trống (không cho ô nào thành tiêu đề in đậm), dòng gạch, 4 dòng ô
    assert not grid[0].replace("|", "").strip()
    cells = [c for row in grid[2:] for c in row.strip("|").split("|")]
    assert len(cells) == 16
    tv = A.run_mon("tu-vi", LA_SO)
    for p in tv["chart"]["palaces"]:
        assert sum(f"**{p['name_vi']}**" in c for c in cells) == 1, p["name_vi"]
        mine = next(c for c in cells if f"**{p['name_vi']}**" in c)
        assert p["can_chi_vi"] in mine
        for s in p["main_stars"]:
            assert s["vi"] in mine
    # Tỵ ở góc trên trái, Hợi ở góc dưới phải, như lưới trên web
    by = {p["branch"]: p["name_vi"] for p in tv["chart"]["palaces"]}
    assert f"**{by['巳']}**" in cells[0] and f"**{by['亥']}**" in cells[15]


def test_mermaid_is_optional_and_every_figure_has_a_table_fallback(la_so):
    with_fig = la_so["text"]
    plain = M.build({"kind": "la-so", "input": LA_SO, "mermaid": False}, RUN)["text"]
    assert with_fig.count("```mermaid") == 3 and "mermaid" not in plain.lower()
    # Bỏ hình thì phần còn lại không đổi: nội dung của hình đã nằm ở bảng.
    stripped = re.sub(r"\n```mermaid\n.*?\n```\n", "\n", with_fig, flags=re.S)
    norm = lambda s: [x for x in s.split("\n") if x.strip() and "Mermaid" not in x]  # noqa: E731
    assert norm(stripped) == norm(plain)
    for block in re.findall(r"```mermaid\n(.*?)\n```", with_fig, flags=re.S):
        assert block.split("\n")[0] in ("flowchart TD", "flowchart LR", "pie showData")
        for lab in re.findall(r'\["(.*?)"\]', block):
            assert not re.search(r'["\[\]{}|]', lab), lab


def test_mai_hoa_draws_hexagrams_and_escapes_table_cells(mai_hoa):
    md = mai_hoa["text"]
    assert mai_hoa["filename"] == "khk-mai-hoa-20261122.md"
    assert "Hỏi việc / có dấu gạch" in md
    assert_tables_ok(md)
    arts = re.findall(r"```text\n(.*?)\n```", md, flags=re.S)
    assert len(arts) == 2 and all(len(a.split("\n")) == 6 for a in arts)
    r = A.run_mon("mai-hoa", MAI_HOA)
    top_down = arts[0].split("\n")
    for i, bit in enumerate(r["main"]["bits"]):
        line = top_down[5 - i]
        assert line.startswith("━━━━━━━━━━━" if bit else "━━━━   ━━━━")
        assert ("hào động" in line) == (i + 1 == r["moving_line"])
    assert not re.search(r"\b[A-Z]{3,}_[A-Z_]+\b", md)  # không in mã máy


def test_bad_input_is_refused():
    for bad in ({"kind": "x", "input": {}}, {"kind": "la-so"}, {"kind": "la-so", "input": []}):
        with pytest.raises(A.ApiError) as e:
            M.build(bad, RUN)
        assert e.value.status == 422
    r = M.build({"kind": "la-so", "input": {"birth_time": "không phải ngày"}}, RUN)
    assert r["ok"] is False and "text" not in r


def test_endpoint_and_page_wiring():
    srv, url = _start({})
    try:
        status, _, r = jreq(f"{url}/api/xuat-md", {"kind": "mai-hoa", "input": MAI_HOA, "mermaid": False})
        assert status == 200 and r["text"].startswith("# Quẻ Mai Hoa") and "```mermaid" not in r["text"]
        status, _, r = jreq(f"{url}/api/xuat-md", {"kind": "la-so", "input": {}})
        assert status == 422 and r["ok"] is False
    finally:
        srv.shutdown()
        srv.server_close()
    static = A.REPO / "web" / "static"
    html = (static / "index.html").read_text(encoding="utf-8")
    assert '<script src="xuat-md.js" defer></script>' in html and 'href="xuat-md.css"' in html
    assert html.index("xuat-md.js") < html.index('"app.js"')
    app = app_text()
    assert 'xuatMdBar("la-so", tuviIn)' in app and 'xuatMdBar("mai-hoa", body)' in app
    js = (static / "xuat-md.js").read_text(encoding="utf-8")
    assert "innerHTML" not in js and "api/xuat-md" in js


def test_am_nhan_reference_line_only_when_it_hits_a_pillar():
    """Nhận can âm (dị bản) hiện thành mục tham khảo riêng, chỉ khi chi ấy có trong bốn trụ; không nằm trong bảng thần sát."""
    hit = M.build({"kind": "la-so", "input": {**LA_SO, "birth_time": "1990-01-22 10:00"}}, RUN)["text"]
    sec = hit.split("### Tham khảo: Nhận can âm (dị bản, không tính điểm)")
    assert len(sec) == 2 and "chi trước Lộc: Tỵ ở trụ năm, giờ" in sec[1].split("###")[0]
    assert "Nhận can âm" not in hit.split("### Thần sát rơi vào bốn trụ")[1].split("###")[0]
    yang = M.build({"kind": "la-so", "input": {**LA_SO, "birth_time": "1990-05-15 14:30"}}, RUN)["text"]  # ngày Canh (dương)
    assert "Nhận can âm" not in yang


def test_gio_ty_muon_sang_ngay_hom_sau_dung_ngay_sinh_that():
    """Sinh 23:00–23:59, chọn tính sang ngày hôm sau: Bát Tự nhận ngày giờ thật (không lệch trụ ngày hai lần)."""
    inp = {"calendar_type": "solar", "birth_time": "2000-02-29 23:59", "gender": "nữ", "query_year": 2026,
           "utc_offset": 7, "late_zi_rule": "next_day"}
    out = M.build({"kind": "la-so", "input": inp}, RUN)
    assert out["ok"], out
    bt = A.run_mon("bat-tu", {"sex": "nữ", "birth_time": "2000-02-29 23:59", "query_year": 2026,
                              "utc_offset": 7, "late_zi_rule": "next_day"}, "json")
    ngay = bt["pillars"]["day"]
    assert ngay["stem"] + ngay["branch"] == "戊午"
    hang_can = next(line for line in out["text"].split("\n") if line.startswith("| **Can** |"))
    assert hang_can.split("|")[4].strip().startswith("**戊**")
    assert out["filename"] == "khk-la-so-2000-02-29-nu.md"
    assert "| Dương lịch | 29/02/2000, 23:59 |" in out["text"]
