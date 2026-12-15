"""Rà soát 10/12/2026 (KA-01…KA-07, KA-09): các điểm giao diện kiểm được bằng cách đọc mã tĩnh.

Phần kiểm trên trình duyệt (320/390/1024/1440, bản in, Tết 2028) ghi trong PR; ở đây giữ để không quay lại lỗi cũ.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

WEB = Path(__file__).resolve().parents[1]
STATIC = WEB / "static"
REPO = WEB.parent
sys.path.insert(0, str(REPO / "skills" / "khk-tu-vi" / "scripts"))
sys.path.insert(0, str(REPO / "skills" / "khk-lich" / "scripts"))
import tuvi_cli  # noqa: E402
from _js import app_text, gloss_text  # noqa: E402


def read(name: str) -> str:
    return (STATIC / name).read_text(encoding="utf-8")


def test_ka01_o_mui_gio_co_min_max_khop_may_chu():
    app = app_text()
    m = re.search(r"const UTC_MIN = (-?\d+), UTC_MAX = (\d+);", app)
    assert m, "app.js phải khai báo UTC_MIN, UTC_MAX"
    assert (float(m[1]), float(m[2])) == (tuvi_cli.UTC_OFFSET_MIN, tuvi_cli.UTC_OFFSET_MAX)
    # Bát Tự (khk_lich.to_utc) cũng nhận đúng khoảng này.
    lich = (REPO / "skills" / "khk-lich" / "scripts" / "khk_lich.py").read_text(encoding="utf-8")
    assert "if not -12 <= utc_offset <= 14:" in lich
    # Cả ô của từng môn (FORMS) và ô trong ⚙ Tùy chọn của Xem lá số đều qua limitUtc.
    assert "if (f.utc) limitUtc(input);" in app and "utc: true" in app
    assert 'limitUtc(h("input", { name: "utc"' in app


def test_ka03_mui_gio_0_khong_doi_thanh_7():
    app = app_text()
    assert 'Number(v("utc").value) || 7' not in app
    assert 'utc_offset: v("utc").value.trim() === "" ? 7 : Number(v("utc").value)' in app


def test_ka02_nhan_can_chi_theo_tiet_khi_va_dau_trang_dung_nam_am_lich():
    lich = read("lich.js")
    assert "(theo tiết khí)" in lich and "x.ganzhi.year.vi !== l.year_vi" in lich
    app = app_text()
    assert "r.lunar ? r.lunar.year_vi" in app
    assert "${r.ganzhi.year.vi} · ${r.solar_term" not in app  # đầu trang không còn lấy năm theo Lập Xuân


def test_ka04_so_diem_tren_nen_pha_dung_mau_chu_chinh():
    css = read("style.css")
    assert ".cn-grid.big .d.lv-rat-hop .sc, .cn-grid.big .d.lv-hop .sc, .cn-grid.big .d.lv-kha .sc { color: var(--ink); }" in css


def test_ka05_co_ban_in_chu_den_an_khung():
    css = read("style.css")
    start = css.index("KA-05")
    block = css[start:]
    assert "@media print" in block and "@page" in block
    for sel in ("header#top", "nav#nav", ".gloss-fab", "#help", ".recap button"):
        assert sel in block, sel
    assert "color: #000 !important" in block and "background: transparent !important" in block


def test_ka06_huy_hieu_khong_co_o_man_hep():
    css = read("style.css")
    assert "a.brand { flex: none; }" in css
    assert "@media (max-width: 340px)" in css and "--sw: 35px" in css


def test_ka07_hom_nay_khong_co_chu_duoi_12px():
    css = read("hom-nay.css")
    assert ".hn-term-next small { font-size: inherit; }" in css
    for size in re.findall(r"font-size:\s*([\d.]+)px", css):
        assert float(size) >= 12, size


def test_ka09_chu_thich_khong_con_nut_aa():
    assert 'nút "Aa"' not in read("style.css")
