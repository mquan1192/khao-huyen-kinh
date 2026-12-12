"""Trang và API Phong thủy. PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider web"""
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import khk_api as A  # noqa: E402
import phong_thuy_api as PTA  # noqa: E402
import server as S  # noqa: E402

STATIC = WEB / "static"


def test_registered_as_composite():
    assert S.COMPOSITE["phong-thuy"] is PTA.build


def test_toa_huong_and_van():
    r = PTA.build({"action": "toa_huong", "huong": 172})
    assert r["ok"] and r["goi"] == "Tọa Nhâm hướng Bính"
    v = PTA.build({"action": "van", "nam": 2026})
    assert v["van"]["so"] == 9 and v["nien"]["sao"] == "Nhất Bạch" and len(v["nien"]["cung"]) == 9


def test_son_list_for_ring():
    son = PTA.build({"action": "son"})["son"]
    assert len(son) == 24 and son[1] == {"han": "子", "vi": "Tý", "tam": 0, "que": "坎", "que_vi": "Khảm"}


@pytest.mark.parametrize("payload,code", [
    ([], "INPUT_NOT_OBJECT"), ({}, "ACTION_UNKNOWN"), ({"action": "x"}, "ACTION_UNKNOWN"),
    ({"action": "toa_huong", "huong": "10"}, "DEGREE_INVALID"), ({"action": "toa_huong"}, "DEGREE_INVALID"),
    ({"action": "van", "nam": 1400}, "YEAR_OUT_OF_RANGE"), ({"action": "van", "nam": 2026.5}, "YEAR_INVALID"),
    ({"action": "van", "nam": 2026, "huong": 1}, "FIELD_UNKNOWN"), ({"action": "son", "x": 1}, "FIELD_UNKNOWN"),
])
def test_bad_input(payload, code):
    with pytest.raises(A.ApiError) as e:
        PTA.build(payload)
    assert e.value.code == code


def test_page_wiring():
    html = (STATIC / "index.html").read_text(encoding="utf-8")
    assert html.index('src="phong-thuy.js"') < html.index('src="app.js"') and 'href="phong-thuy.css"' in html
    assert 'href="#phong-thuy"' in html
    app = (STATIC / "app.js").read_text(encoding="utf-8")
    assert 'if (key === "phong-thuy") return showPhongThuy();' in app and '"data-key": "phong-thuy"' in app
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    assert "innerHTML" not in js and "style=" not in js
    # Vòng la bàn tính sơn trên trình duyệt đúng như công cụ Python.
    assert "(d - 337.5) % 360) + 360) % 360 / 15" in js and "createElementNS" in js
    # Bước 1 dùng lại API Bát Trạch đang chạy; phép tính lặp lại lấy từ bộ nhớ đệm (máy chủ giới hạn 30 phép tính mỗi phút).
    assert 'ptApi("api/bat-trach", { year: y, gender: gioi })' in js and "renderBatTrach(ptMenh[0])" in js and "PT_CACHE" in js
    # Luồng năm bước, hai lối vào riêng; không còn bốn thẻ rời.
    assert all(f'ptStep({n}, ' in js for n in range(1, 6)) and '["chon", "Đang chọn nhà"' in js and '["o", "Nhà đang ở"' in js
    assert "PT_TAB" not in js and "pt-tabs" not in (STATIC / "phong-thuy.css").read_text(encoding="utf-8")
    # Bước 5 gọi xem_nha cho từng căn và không cộng điểm.
    assert 'action: "xem_nha"' in js and "diem" not in js and "PT_MAX_CAN = 3" in js
    assert '"phong-thuy": ["Cách dùng"' in (STATIC / "huong-dan.js").read_text(encoding="utf-8")


def test_the_dat_counts_only():
    r = PTA.build({"action": "the_dat", "chon": ["thanh_long", "bach_ho", "chu_tuoc", "huyen_vu", "truoc_cao"]})
    assert r["dem"] == {"cat": 4, "hung": 1, "ghi": 0} and r["du_tu_linh"] and len(r["muc"]) == 37
    assert "diem" not in r and any("không cộng thành điểm" in x for x in r["ghi_chu"])
    for payload, code in [({"action": "the_dat", "chon": "x"}, "CHON_INVALID"), ({"action": "the_dat", "chon": ["x"]}, "CHON_UNKNOWN")]:
        with pytest.raises(A.ApiError) as e:
            PTA.build(payload)
        assert e.value.code == code
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    # Lựa chọn thế đất chỉ lưu trên máy, không gửi lên máy chủ.
    assert 'api("api/phong-thuy", { action: "the_dat" })' in js and 'ptSet("flow"' in js


def test_bo_tri_action():
    r = PTA.build({"action": "bo_tri", "cung": "兌"})
    assert r["ok"] and r["vi"] == "Đoài" and len(r["muc"]) == 9 and r["vo_chong"]["tay"]["han"]
    for payload, code in [({"action": "bo_tri"}, "CUNG_INVALID"), ({"action": "bo_tri", "cung": "中"}, "CUNG_INVALID"),
                          ({"action": "bo_tri", "cung": "坎", "x": 1}, "FIELD_UNKNOWN")]:
        with pytest.raises(A.ApiError) as e:
            PTA.build(payload)
        assert e.value.code == code


def test_xem_nha_action():
    r = PTA.build({"action": "xem_nha", "nguoi": ["坎"], "huong": 180, "noi_hinh": ["xuyen_tam"]})
    assert r["ok"] and r["dem"]["ky"] == 1 and r["cai_tao"] == []
    assert PTA.build({"action": "ngu_hanh", "cung": "離"})["vi"] == "Ly"
    assert PTA.build({"action": "noi_hinh"})["dem"] == {"cat": 0, "hung": 0, "ghi": 0}
    with pytest.raises(A.ApiError) as e:
        PTA.build({"action": "xem_nha", "nguoi": ["坎"], "huong": 180, "diem": 1})
    assert e.value.code == "FIELD_UNKNOWN"


def test_tong_hop_luu():
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    css = (STATIC / "phong-thuy.css").read_text(encoding="utf-8")
    # File .md và bản in soạn trên máy từ cùng một danh sách khối, không gọi thêm máy chủ.
    assert "function ptBlocks()" in js and "ptBlocks()) {" in js and js.count("ptBlocks()") >= 3
    assert 'type: "text/markdown;charset=utf-8"' in js and "window.print()" in js and "khk-phong-thuy-" in js
    assert "body.pt-printing > *:not(.pt-print) { display: none !important; }" in css
    # Bản in trắng đen: chữ con (cả ô tiêu đề bảng so căn) không lấy màu --muted của giao diện.
    assert "body.pt-printing .pt-print * { color: #000; }" in css
    # Lời nhắc giới hạn đi kèm cả file và bản in.
    assert js.count("không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu") >= 2


def test_van_la_gi():
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    # Bước 4 giải thích vận bằng lời thường, ghi rõ vận 20 năm chỉ một sách nói thẳng; sao năm tách riêng khỏi vận 20 năm.
    assert "function ptVanLaGi(r, y, start)" in js and "ptVanLaGi(r, y, start)," in js
    for s in ("vòng 180 năm", "mỗi phần 20 năm, gọi là một vận", "nên KHK ghi rõ là một nguồn", "Vận đổi 20 năm một lần, sao năm đổi mỗi năm"):
        assert s in js, s
    assert 'class: "pt-nien-box"' in js
    # Trang Phong thủy tra "Thượng nguyên" theo nghĩa Tam nguyên (60 năm), không theo Kỳ Môn (5 ngày).
    assert '"data-gloss-group": "Phong thủy"' in js
    gl = (STATIC / "glossary.js").read_text(encoding="utf-8")
    assert "function glossPick(key, el)" in gl and "glossPick(m[1].toLowerCase(), host)" in gl


def test_chung_cu_va_tuc_le():
    r = PTA.build({"action": "xem_nha", "nguoi": ["坎"], "huong": 45, "ban_cong": 135, "lay": "ban_cong"})
    assert r["ok"] and r["lay"] == "ban_cong" and r["doi_chieu"]["la"] == "cua"
    assert r["tuc_le"]["nhan"] == "Tục lệ, chưa có sách"
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    # Mỗi lựa chọn một nút riêng: Nhà đất / Chung cư, Theo cửa căn hộ / Theo ban công.
    for s in ('"Nhà đất"', '"Chung cư"', '"Theo cửa căn hộ"', '"Theo ban công"', "function ptTucLe(r)", "function ptDoiChieu(r)",
              "ban_cong: c.ban_cong, lay: c.lay", "không phải lời sách"):
        assert s in js, s
    # Tục lệ là một nút riêng ở bước 5, tách khỏi các cách sửa có sách; file .md và bản in cũng ghi nhãn.
    assert '{ k: "tuc", t: "Tục lệ", el: tuc }' in js and "Tục lệ dân gian (${r.tuc_le.nhan.toLowerCase()})" in js


def test_phi_tinh_action():
    r = PTA.build({"action": "phi_tinh", "huong": 180, "nam": 2015})
    assert r["ok"] and r["toa_huong"]["goi"] == "Tọa Tý hướng Ngọ" and r["van"]["so"] == 8 and len(r["cung"]) == 9
    assert r["pham"] == "ha_thuy" and r["dem"]["ky"] >= 1
    r = PTA.build({"action": "phi_tinh", "huong": 184, "van": 3})
    assert r["kiem"]["dung_the"] and r["pham"] == "dao_son_dao_huong"
    for payload, code in (({"action": "phi_tinh", "huong": 180}, "VAN_INVALID"),
                          ({"action": "phi_tinh", "huong": 180, "van": 1, "nguoi": ["坎"]}, "FIELD_UNKNOWN")):
        with pytest.raises(A.ApiError) as e:
            PTA.build(payload)
        assert e.value.code == code


def test_phi_tinh_panel():
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    # Bước 4: ô năm xây xong lưu theo từng căn, gọi API phi_tinh với hướng của bước 2; lưới chín ô Nam ở trên.
    assert "ptPhiTinhBox()," in js and 'action: "phi_tinh"' in js and "ptCan().xay" in js
    assert "PT_NIEN_LAYOUT.map(cell)" in js and "ptPhiTinhSoon();" in js
    # Có ghi nguồn một sách và đưa vào tờ tổng hợp (.md, in).
    assert "Theo Thẩm Thị Huyền Không Học" in js and "Phi tinh (Huyền Không, theo Thẩm Thị Huyền Không Học)" in js
    gl = (STATIC / "glossary.js").read_text(encoding="utf-8")
    for t in ("Phi tinh", "Vận bàn", "Sơn tinh", "Hướng tinh", "Đáo sơn đáo hướng", "Thượng sơn hạ thủy", "Nhập tù", "Phục ngâm", "Sao thế"):
        assert f'["Phong thủy", "{t}"' in gl and f'  "{t}": "' in gl, t
    css = (STATIC / "phong-thuy.css").read_text(encoding="utf-8")
    assert ".pt-pt-n.vuong" in css


def test_boi_mach_action_va_tam_doc():
    r = PTA.build({"action": "boi_mach", "chon": ["duong_dam"]})
    assert r["ok"] and r["dem_lien_quan"] == 1 and r["truyen_thuyet"]["nhan"] == "Truyền thuyết, chưa có sách"
    with pytest.raises(A.ApiError):
        PTA.build({"action": "boi_mach", "chon": ["la"]})
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    for s in ('action: "boi_mach"', "function ptBoiMach(c)", '"Bồi bổ và giữ mạch "', '"Trấn yểm, khai mở long mạch "', "không phải lời sách",
              "sách nói về mộ phần, chỉ lấy nguyên lý", '"Bồi bổ thế đất theo sách"', "PT_UI.boiPaint"):
        assert s in js, s
    # Nhóm truyền thuyết quét chú giải riêng, để chữ "long mạch" trong tên mục chạm được
    # (phần trên đã gạch chấm "đứt mạch", tên khác của Long mạch).
    assert 'h("details", { class: "pt-more pt-tuc", "data-gloss-scan": "" },' in js
    gl = (STATIC / "glossary.js").read_text(encoding="utf-8")
    assert '["Phong thủy", "Long mạch",' in gl


def test_the_nuoc_va_huyen_khong_bo_sung():
    r = PTA.build({"action": "the_nuoc", "chon": ["om_nha"]})
    assert r["ok"] and r["dem"]["cat"] == 1
    r = PTA.build({"action": "phi_tinh", "huong": 0, "nam": 2015, "nam_xem": 2026})
    assert len(r["thanh_mon"]) == 2 and r["luu_nien"]["ngu_hoang"]["toi_toa"]
    assert PTA.build({"action": "van", "nam": 2026})["linh_chinh"]["linh"]["phuong"] == "Bắc"
    assert PTA.build({"action": "xem_nha", "nguoi": ["坎"], "huong": 180, "the_nuoc": ["dam_thang"]})["boi_mach"]
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    for s in ('action: "the_nuoc"', '"Sông, rạch, kênh quanh nhà"', "nam_xem: PT_UI.y", "function ptLinhChinh(x)", '"Phương hợp nước, phương hợp đất cao"'):
        assert s in js, s


def test_trang_gon():
    """Trang gọn 29/11/2026: thẻ kết luận trên cùng, bước gập có dòng tóm tắt, cụm nút, điều kỵ đi liền cách sửa."""
    r = PTA.build({"action": "xem_nha", "nguoi": ["艮"], "huong": 172, "the_dat": ["duong_dam"]})
    by = {c["id"]: c["khop"] for c in r["cai_tao"]}
    # Máy chủ nói rõ điều nào làm cách sửa hiện ra, để web xếp cách sửa ngay dưới điều đó.
    assert by["doi_cua"] == {"sao_xau": ["cua"]} and any(k.get("the_dat") == ["duong_dam"] for k in by.values())
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    css = (STATIC / "phong-thuy.css").read_text(encoding="utf-8")
    for s in ("function ptKetLuan()", "function ptSums()", "function ptToggle(n, only)", "function ptPanels(name, label, defs, first)",
              "function ptFixFor(r, m)", '"aria-expanded"', 'class: "pt-kl card"', '"Xem đủ kết quả"',
              '{ k: "hk", t: "Huyền Không của nhà", el: hk }', '{ k: "boi", t: "Bồi bổ, giữ mạch"'):
        assert s in js, s
    # Mỗi lựa chọn một nút riêng (aria-pressed), không dùng nút xoay vòng.
    assert 'b.setAttribute("aria-pressed", String(b.dataset.k === cur))' in js
    # Phần giải thích vận gập sẵn.
    assert 'h("details", { class: "pt-more pt-vlg" }' in js
    for s in (".pt-kl {", ".pt-pick {", "details.pt-row", ".pt-stage-in[hidden] { display: none; }"):
        assert s in css, s


def test_cuon_the_ket_luan_va_them_can():
    """Sửa sau bản ec3858a: nhảy tới dòng, tới bước không bị đầu trang che; thẻ kết luận dính; căn mới có năm xây trống."""
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    css = (STATIC / "phong-thuy.css").read_text(encoding="utf-8")
    # Dòng đã mở cao hơn màn hình: cuộn tới đầu dòng, không canh giữa.
    goto = js.split("function ptGoto(i, k, j) {")[1].split("\n}\n")[0]
    assert 'row.scrollIntoView({ block: "start"' in goto and 'block: "center"' not in goto
    # Chừa chỗ theo chiều cao thật của đầu trang.
    assert "ptHeadWatch();" in js and 'setProperty("--head-h", `${head.offsetHeight}px`)' in js
    assert ".pt-stage, .pt-sum details.pt-row { scroll-margin-top: calc(var(--head-h, 116px) + 12px); }" in css
    # Cùng độ ưu tiên thì quy tắc viết sau thắng: khối sticky phải đứng sau quy tắc .pt-kl chung.
    sticky = ".pt-kl { order: 2; position: sticky; top: calc(var(--head-h, 116px) + 16px);"
    assert css.count("position: sticky; top: calc(var(--head-h") == 1
    assert css.index(sticky) > css.index(".pt-kl { position: relative;")
    # Thiếu xay thì trang gọi phi_tinh không kèm năm, máy chủ trả VAN_INVALID.
    push = js.split("PT.can.push({")[1].split("});")[0]
    assert 'xay: ""' in push
    with pytest.raises(A.ApiError) as e:
        PTA.build({"action": "phi_tinh", "huong": 180, "nam_xem": 2026})
    assert e.value.code == "VAN_INVALID"


def test_thuoc_lo_ban_action_va_o_do():
    b = PTA.build({"action": "thuoc_lo_ban"})
    assert b["ok"] and [c["vi"] for c in b["cung"]] == ["Tài", "Bệnh", "Ly", "Nghĩa", "Quan", "Kiếp", "Hại", "Cát"]
    assert b["thuoc_nay"]["nhan"] == "Tục lệ, chưa có sách" and len(b["mat_sau"]) == 8
    r = PTA.build({"action": "thuoc_lo_ban", "tac": 28})
    assert r["cung"]["vi"] == "Cát" and r["ap_bach"]["sao"] == "Bát Bạch"
    with pytest.raises(A.ApiError) as e:
        PTA.build({"action": "thuoc_lo_ban", "cm": 80})
    assert e.value.code == "TLB_THUOC_THO"
    with pytest.raises(A.ApiError):
        PTA.build({"action": "thuoc_lo_ban", "huong": 1})
    js = (STATIC / "phong-thuy.js").read_text(encoding="utf-8")
    # Nút riêng "Thước cửa" ở bước 3; đơn vị là cụm nút cm / Tấc thước thợ; trang không chọn sẵn độ dài thước thợ.
    for s in ('{ k: "thuoc", t: "Thước cửa", el: thuoc }', '["cm", "cm"], ["tac", "Tấc thước thợ"]', "function ptThuoc()",
              "trang không chọn hộ", 'action: "thuoc_lo_ban"'):
        assert s in js, s
