"""Dữ liệu Lục Hào phải khớp phép tính, và skill Lục Hào phải an đúng mọi quẻ sách có in."""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
GOC = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(GOC / "knowledge" / "tools"), str(GOC / "skills" / "khk-luc-hao" / "scripts")]
import luc_hao as L  # noqa: E402
import luc_hao_cli as K  # noqa: E402


def _khk(q, bien=None, thang="寅", ngay="甲子", useful=None):
    a = L.QUE[q][0]
    b = L.QUE[bien][0] if bien else a
    raw = {"question": "đối chiếu", "month_branch": thang, "day_ganzhi": ngay,
           "lines": [(9 if x else 6) if x != y else (7 if x else 8) for x, y in zip(a, b)]}
    r = K.run({**raw, "useful": useful} if useful else raw)
    assert r["ok"], r
    return r


def test_bang_que_va_luat():
    assert L.kiem() == []


def test_du_lieu_du():
    qs = L.que_sach()
    assert len(qs) == 274 and {r["que"] for r in qs} == set(L.QUE)


def test_khk_an_dung_que_trong_sach():
    for r in L.que_sach():
        k = _khk(r["que"], r.get("bien"), r["thang"] or "寅", r["ngay"] or "甲子")
        assert k["main"]["world_line"] == r["the"], r["cau"]
        assert "".join(x["branch"] for x in k["main"]["lines"]) == r["chi"], r["cau"]
        assert [x["kin"] for x in k["main"]["lines"]] == r["than"], r["cau"]
        if r.get("bien"):
            assert "".join(x["branch"] for x in k["changed"]["lines"]) == r["bien_chi"], r["cau"]
            assert [x["kin"] for x in k["changed"]["lines"]] == r["bien_than"], r["cau"]


def test_khk_phuc_than_va_quai_than_khop_bang_64_que():
    for ten in L.QUE:
        th = L.quai_than(ten)
        q = _khk(ten)["quai_than"]
        assert (q["branch"], q["lines"]) == (th["chi"], th["hien"]), ten
        dau = L.que(L.QUE[ten][1])
        for i, chi in L.phuc_than(ten).items():
            fs = _khk(ten, useful=dau["than"][i - 1])["useful"]["fushen"]
            assert fs["hidden"]["branch"] == chi, ten
