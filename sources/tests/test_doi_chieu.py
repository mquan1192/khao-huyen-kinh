"""PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider sources"""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "sources" / "tools"))
sys.path.insert(0, str(ROOT / "skills" / "khk-bat-tu" / "scripts"))
import doi_chieu as D  # noqa: E402
import bo_sung as BS  # noqa: E402

STEMS = "甲乙丙丁戊己庚辛壬癸"


def item(iid):
    return next(i for i in D.load()["items"] if i["id"] == iid)


def test_valid_and_doc_in_sync():
    doc = D.load()
    assert D.validate(doc) == []
    assert D.OUT.read_text(encoding="utf-8") == D.render(doc)


def test_choice_without_clear_majority_must_be_flagged():
    doc = D.load()
    it = next(i for i in doc["items"] if i["id"] == "bt_truong_sinh_tho")
    assert it["suy_luan"] is True and D.tally(it)["A"] < D.tally(it)["B"]
    del it["suy_luan"]
    assert any("suy_luan" in e for e in D.validate(doc))


def test_vote_from_unlocated_book_is_rejected():
    doc = D.load()
    doc["items"][0]["readings"][0]["votes"].append({"source_id": "ziping_zhenquan", "page": "x", "quote": "y"})
    assert any("chưa có bản công khai" in e for e in D.validate(doc))


def test_every_located_book_is_accounted_for():
    """Sách nào có bản công khai cũng phải nằm ở một trong ba chỗ: có phiếu, môn một sách, hoặc chưa dùng được (có lý do)."""
    doc, known = D.load(), D.works()
    voted = {v["source_id"] for it in doc["items"] for r in it["readings"] for v in r["votes"]}
    listed = voted | {r["source_id"] for r in doc["not_used"]} | {r["source_id"] for r in doc["single_source"]}
    located = {k for k, w in known.items() if w["status"].startswith("PUBLIC_")}
    used_elsewhere = {"yanbo_diaosou_ge", "dunjia_yanyi"}      # Kỳ Môn: hai sách đã dùng chung, đối chiếu ở skills/khk-tam-thuc/data/PROVENANCE.md
    assert located - listed == used_elsewhere, sorted(located - listed - used_elsewhere)


def test_bat_tu_tables_equal_the_quoted_books():
    """Bảng trong mã trùng đúng chuỗi chữ mà sách chép (không chỉ trùng lời tóm tắt)."""
    zg = next(v["quote"] for v in item("bt_thien_at")["readings"][0]["votes"] if v["source_id"] == "guolao_xingzong")
    day, night = zg.split("，")[1], "丑子亥酉未申未午巳卯"          # 張果星宗: quý nhân ngày, quý nhân đêm
    assert [set(BS._THIEN_AT[s]) for s in STEMS] == [{d, n} for d, n in zip(day, night)]
    assert "".join(BS._LOC[s] for s in STEMS) == "寅卯巳午巳午申酉亥子"   # 神峰通考 十干禄
    td = dict(zip("寅卯辰巳午未申酉戌亥子丑", "丁坤壬辛乾甲癸艮丙乙巽庚"))    # 協紀辨方書 卷五 引 堪輿經
    gua = {"坤": "申", "乾": "亥", "艮": "寅", "巽": "巳"}
    assert {m: gua.get(x, x) for m, x in td.items()} == BS._THIEN_DUC
    ham_tri = next(v["quote"] for v in item("bt_sao_tam_hop")["readings"][0]["votes"] if v["source_id"] == "guolao_xingzong")
    seq = ham_tri.split("，")[1].rstrip("。")
    assert [BS._by_cuc(b)["ham_tri"] for b in "子丑寅卯辰巳午未申酉戌亥"] == list(seq)
    assert [BS._by_cuc(b)["kiep_sat"] for b in "子丑寅卯辰巳午未申酉戌亥"] == list("巳寅亥申" * 3)
    assert BS._SINH["戊"] == "寅" and BS._SINH["己"] == "酉"
    assert BS.truong_sinh("戊", "巳")["han"] == "臨官" and BS.truong_sinh("己", "午")["han"] == "臨官"  # Lộc = Lâm Quan
