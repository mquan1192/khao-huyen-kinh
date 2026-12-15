"""Trang và API Văn khấn. PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider web"""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import khk_api as A  # noqa: E402
import server as S  # noqa: E402
import van_khan_api as VKA  # noqa: E402
from _js import app_text, gloss_text  # noqa: E402

STATIC = WEB / "static"


def test_registered_as_composite():
    assert S.COMPOSITE["van-khan"] is VKA.build


def test_list():
    r = VKA.build({"action": "list"})
    assert r["ok"] and [g["key"] for g in r["nhom"]][:1] == ["tet"]
    assert [x["id"] for x in r["le"] if x["nhom"] == "tet"] [:3] == ["ong_tao", "tat_nien", "giao_thua"]
    assert [x["id"] for x in r["le"] if x["nhom"] == "nha_dat"] == ["dong_tho", "nhap_trach", "khai_truong", "ta_dat"]


def test_user_fields_stay_as_placeholders():
    r = VKA.build({"bai": "giao_thua", "ngay": "2027-02-05"})
    lines = [x for s in r["bai_khan"] for x in s["loi"]]
    assert any("{tin_chu}" in x for x in lines) and any("Tần Vương" in x for x in lines)
    assert {f["key"] for f in r["truong"]} == {"tin_chu", "dia_chi", "ho"}


@pytest.mark.parametrize("payload,code", [
    ([], "INPUT_NOT_OBJECT"), ({}, "BAI_REQUIRED"), ({"bai": "x"}, "BAI_UNKNOWN"),
    ({"bai": "ong_tao", "ngay": "30/01/2027"}, "DATE_INVALID"), ({"bai": "ong_tao", "tin_chu": "A"}, "FIELD_UNKNOWN"),
    ({"bai": "ong_tao", "phat": "co"}, "PHAT_INVALID"),
])
def test_bad_input(payload, code):
    with pytest.raises(A.ApiError) as e:
        VKA.build(payload)
    assert e.value.code == code


def test_page_wiring():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert html.index('src="van-khan.js"') < html.index('src="app.js"') and 'href="van-khan.css"' in html
    assert 'href="#van-khan"' in html
    app = app_text()
    assert 'if (key === "van-khan") return showVanKhan();' in app and '"data-key": "van-khan"' in app
    js = (STATIC / "van-khan.js").read_text(encoding="utf-8")
    assert "innerHTML" not in js and "style=" not in js
    # Tên, địa chỉ không gửi lên máy chủ: thân yêu cầu chỉ có bai, phat, ngay.
    assert "const body = { bai: id, phat: vkhPhat() };" in js and "tin_chu:" not in js.split("const body")[1].split("\n")[0]
    assert '"wakeLock" in navigator' in js


def test_export_and_print_stay_on_device():
    js = (STATIC / "van-khan.js").read_text(encoding="utf-8")
    # File .md và bản in soạn ngay trên trình duyệt từ bài đã tải, không gọi API nào chứa tên, nơi ở.
    for fn in ("function vkhMd", "function vkhSave", "function vkhPrint"):
        body = js.split(fn)[1].split("\nfunction ")[0]
        assert "api(" not in body, fn
    assert 'new Blob([vkhMd(r)], { type: "text/markdown;charset=utf-8" })' in js and "window.print()" in js
    css = (STATIC / "van-khan.css").read_text(encoding="utf-8")
    assert "@media print" in css and "body.vkh-printing > *:not(.vkh-print) { display: none !important; }" in css


def test_chon_ngay_links_to_rite():
    cn = (STATIC / "chon-ngay.js").read_text(encoding="utf-8")
    for action, bai in (("興造動土", "dong_tho"), ("移徙", "nhap_trach"), ("開市", "khai_truong")):
        assert f'"{action}": ["{bai}"' in cn
        VKA.build({"bai": bai, "ngay": "2027-03-10"})  # bài có thật và nhận ngày chọn
    assert "vkhGo(CN_VAN_KHAN[cnData.cnAction][0], x.date)" in cn
    assert "function vkhGo(id, ngay)" in (STATIC / "van-khan.js").read_text(encoding="utf-8")


# K-04: bộ lọc mã nguồn trên màn hình, file .md và bản in phải bỏ cả mã có chữ số ("(vnn_r7)", "(plo_m1)").
CITE = re.compile(r"\((?:[a-z0-9]+_[a-z0-9_]+(?:,\s*)?)+\)")


def _shown_texts(r):
    sl = r["sam_le"]
    out = [r["khi_cung"], *r["trinh_tu"], *(r.get("ghi_chu") or []), *(x["ghi"] for x in r.get("di_ban") or [])]
    for k in ("chung", "nam", "bac", "trung"):
        v = sl.get(k) or []
        out += [x for xs in v.values() for x in xs] if isinstance(v, dict) else list(v)
    return out


@pytest.mark.skipif(not shutil.which("node"), reason="cần node")
def test_no_cite_codes_left_in_shown_text():
    src = (STATIC / "van-khan.js").read_text(encoding="utf-8")
    line = next(x for x in src.splitlines() if x.startswith("const vkhNoCite"))
    texts = ["Mâm cỗ (abc_x1)", "Hoa quả (voh_m1, plo_m1, bdt_m1)"]
    for le in VKA.build({"action": "list"})["le"]:
        texts += _shown_texts(VKA.build({"bai": le["id"], "ngay": "2027-02-05"}))
    probe = line + "\nconst t = JSON.parse(require('fs').readFileSync(0, 'utf8'));\nprocess.stdout.write(JSON.stringify(t.map(vkhNoCite)));"
    r = subprocess.run(["node", "-e", probe], input=json.dumps(texts, ensure_ascii=False), capture_output=True, text=True, timeout=30, check=True)
    cleaned = json.loads(r.stdout)
    assert sum(bool(CITE.search(str(x))) for x in texts) > 10  # dữ liệu thật có mã nguồn
    assert [x for x in cleaned if CITE.search(x)] == []
    assert cleaned[0] == "Mâm cỗ"
    # Món dạng {"tên mâm": "các món"} thành một dòng chữ, không phải "[object Object]".
    assert "Mâm cỗ như mâm tất niên: thịt kho trứng, canh khổ qua, củ kiệu, bánh tét" in cleaned
