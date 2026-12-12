"""PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider knowledge"""
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "knowledge" / "tools"))
sys.path.insert(0, str(ROOT / "web"))
import phong_thuy as P  # noqa: E402


def test_data_valid():
    assert P.validate() == []


@pytest.mark.parametrize("deg,son,ke", [(0, "子", "癸"), (7.49, "子", "癸"), (7.5, "癸", "子"), (352.49, "壬", "子"),
                                       (180, "午", "丁"), (225, "坤", "申"), (-10, "壬", "子"), (720.0, "子", "癸")])
def test_son_at_borders(deg, son, ke):
    s = P.son_at(deg)
    assert s["han"] == son and P.son_at(deg)["ke"]["han"] == ke


def test_toa_huong_is_opposite():
    r = P.toa_huong(172)
    assert r["goi"] == "Tọa Nhâm hướng Bính"
    for d in range(0, 360, 5):
        r = P.toa_huong(d)
        assert (r["toa"]["tam"] - r["huong"]["tam"]) % 360 == 180


def test_que_matches_bat_trach_directions():
    import bat_trach as B  # mô-đun Bát Trạch đang chạy trên web
    for s in P.load_son():
        assert B.DIRECTION_VI[s["que"]] == s["phuong"], s["han"]


@pytest.mark.parametrize("year,yuan,van,span", [(1864, "上元", 1, (1864, 1883)), (1884, "上元", 2, (1884, 1903)),
                                               (2004, "下元", 8, (2004, 2023)), (2024, "下元", 9, (2024, 2043)),
                                               (2043, "下元", 9, (2024, 2043)), (2044, "上元", 1, (2044, 2063))])
def test_van(year, yuan, van, span):
    r = P.van_of(year)
    assert r["nguyen"]["han"] == yuan and r["van"]["so"] == van and (r["van"]["tu"], r["van"]["den"]) == span


def test_yuan_matches_bat_trach():
    import bat_trach as B
    for y in range(1504, 2100, 7):
        assert P.van_of(y)["nguyen"]["tu"] == B.yuan_of(y)[1]


def test_inference_is_labeled():
    # Vận 20 năm theo Thẩm Thị Huyền Không Học (một sách nói thẳng, 28/11/2026); 15 độ mỗi sơn và mốc Lập Xuân có sách (P0).
    notes = P.van_of(2026)["ghi_chu"]
    assert any("tttkh" in x and "20 năm" in x and "Một sách" in x for x in notes) and any("Lập Xuân" in x and "xkbf" in x for x in notes)
    assert not any("Suy luận" in x for x in P.toa_huong(10)["ghi_chu"])
    assert any("xkbf" in x and "15 độ" in x for x in P.toa_huong(10)["ghi_chu"])


def test_nien_tinh_follows_xkbf():
    # xkbf quyển 8: Giáp Tý Thượng nguyên Nhất Bạch, Trung nguyên Tứ Lục, Hạ nguyên Thất Xích vào giữa.
    assert [P.nien_tinh(y)["so"] for y in (1684, 1744, 1804, 1864, 1924, 1984)] == [1, 4, 7, 1, 4, 7]
    # 「甲子一白入中宫二黑在乾三碧在兌四緑在艮五黄在離六白在坎七赤在坤八白在震九紫在巽」
    assert [(c["cung"], c["so"]) for c in P.nien_tinh(1684)["cung"]] == list(zip("中乾兌艮離坎坤震巽", range(1, 10)))
    # Mỗi năm lùi một sao: 2024 Tam Bích, 2025 Nhị Hắc, 2026 Nhất Bạch, 2027 Cửu Tử.
    assert [P.van_of(y)["nien"]["sao"] for y in (2024, 2025, 2026, 2027)] == ["Tam Bích", "Nhị Hắc", "Nhất Bạch", "Cửu Tử"]
    r = P.nien_tinh(2026)["cung"]
    assert sorted(c["so"] for c in r) == list(range(1, 10)) and r[4] == {**r[4], "cung": "離", "phuong": "Nam", "so": 5}


@pytest.mark.parametrize("bad,code", [("10", "DEGREE_INVALID"), (float("nan"), "DEGREE_INVALID"), (True, "DEGREE_INVALID")])
def test_bad_degree(bad, code):
    with pytest.raises(P.PhongThuyError) as e:
        P.son_at(bad)
    assert e.value.code == code


def test_bad_year():
    with pytest.raises(P.PhongThuyError) as e:
        P.van_of(1400)
    assert e.value.code == "YEAR_OUT_OF_RANGE"


def test_the_dat_from_dttt():
    d = P.load_the_dat()
    assert d["nguon"] == "dttt" and d["quyen"] == 675 and d["muc_sach"] == "論宅外形第一"
    han = {m["id"]: m["han"] for m in d["muc"]}
    # Bốn phía theo nguyên văn 「凡宅，左有流水，謂之青龍；右有長道，謂之白虎；前有汙池，謂之朱雀；後有丘陵，謂之元武，為最貴地」.
    assert [han[k] for k in ("thanh_long", "bach_ho", "chu_tuoc", "huyen_vu")] == [
        "左有流水，謂之青龍", "右有長道，謂之白虎", "前有汙池，謂之朱雀", "後有丘陵，謂之元武"]
    assert all(m["loai"] in P.LOAI_THE_DAT for m in d["muc"])
    r = P.the_dat(["phai_thap", "dong_tay_dai"])
    assert r["dem"] == {"cat": 0, "hung": 1, "ghi": 1} and not r["du_tu_linh"]


def test_bo_tri_from_dttt():
    import bat_trach as B
    d = P.load_bo_tri()
    assert d["nguon"] == "dttt" and d["quyen"] == 675 and d["muc_sach"] == "論福元第二"
    for g, c in d["cung"].items():
        # Câu quyết du niên trong bo_tri phải trùng bảng đang chạy của mô-đun Bát Trạch.
        assert c["quyet"] == g + B.YOU_NIAN[g]
        assert c["nhom"] == ("dong" if g in B.EAST else "tay")
        star = {x["gua"]: x["star"]["han"] for x in B.directions(g)}
        for m in c["muc"]:
            for p, s in zip(m.get("phuong") or [], m.get("sao") or []):
                if s is not None:
                    assert star[p] == B.STAR[s]["han"], (g, m["viec"], p)
        # Cửa sách khuyên không bao giờ rơi vào phương sao xấu của cung đó.
        cua = next(m for m in c["muc"] if m["viec"] == "cua")
        bad = {x["gua"] for x in B.directions(g) if x["star"]["group"] == "hung"}
        assert not bad & set(cua["phuong"]), g
    r = P.bo_tri("坎")
    assert r["nhom"] == "dong" and [m["viec"] for m in r["muc"]][:3] == ["o", "trach", "cua"]
    assert r["muc"][2]["phuong"][0] == {"cung": "巽", "vi": "Tốn", "phuong": "Đông Nam", "sao": "生"}
    assert any("Suy luận" in x for x in r["ghi_chu"])
    for bad_in in ("", "中", "坎離", 1, None):
        with pytest.raises(P.PhongThuyError) as e:
            P.bo_tri(bad_in)
        assert e.value.code == "CUNG_INVALID"


def test_sao_matches_bat_trach():
    import bat_trach as B
    for k, st in P.SAO.items():
        b = B.STAR[k]
        assert (st["han"], st["vi"], st["cuu"], st["hanh"]) == (b["han"], b["vi"], b["nine_vi"], b["element"])
        assert st["tot"] == (b["group"] != "hung")
    for g in P.GUA8:
        assert P._ring(g) == {x["gua"]: next(k for k, v in B.STAR.items() if v["han"] == x["star"]["han"])
                              for x in B.directions(g)}


@pytest.mark.parametrize("sao,cung,qh", [("金", "木", "sao_khac_cung"), ("金", "水", "sao_sinh_cung"),
                                         ("金", "火", "cung_khac_sao"), ("金", "土", "cung_sinh_sao"), ("木", "木", "ty_hoa")])
def test_quan_he(sao, cung, qh):
    assert P.quan_he(sao, cung) == qh


def test_ngu_hanh_from_dttt():
    d = P.load_ngu_hanh()
    assert d["quyen"] == 676 and d["muc_sach"] == "五行生剋訣" and len(d["ca"]) == 25
    r = P.ngu_hanh("坎")
    by = {x["cung"]: x for x in r["phuong"]}
    # Người cung Khảm: Sinh Khí (Mộc) ở Tốn (Mộc), cùng hành, sách nói tốt.
    assert by["巽"]["sao"]["key"] == "生" and by["巽"]["quan_he"] == "ty_hoa" and by["巽"]["sach"]["ket"] == "tot"
    # Diên Niên (Kim) ở Ly (Hỏa): phương khắc sao.
    assert by["離"]["sao"]["key"] == "延" and by["離"]["quan_he"] == "cung_khac_sao" and by["離"]["sach"]["ket"] == "xau"
    assert by["坎"]["sach"] is None  # Phục Vị: sách không nói
    # Sách tách riêng Vũ Khúc và Phá Quân khi Kim vào Thủy.
    ca = {(c["sao"], c["cung"]): c for c in d["ca"]}
    assert ca[("金", "水")]["theo_sao"] == {"延": "tot", "絕": "xau"}


def test_noi_hinh_and_cai_tao():
    r = P.noi_hinh(["xuyen_tam", "truoc_thap_sau_cao"])
    assert r["dem"] == {"cat": 1, "hung": 1, "ghi": 0} and r["nguon"]["quyen"] == 677
    with pytest.raises(P.PhongThuyError):
        P.noi_hinh(["x"])
    ids = {c["id"] for c in P.load_cai_tao()["muc"]}
    assert {"doi_cua", "ngan_rieng", "bep_phuong_xau", "cao_thap", "da_chan_duong"} <= ids
    text = " ".join(c["dich"] + c.get("nay", "") for c in P.load_cai_tao()["muc"])
    for word in ("gương bát quái", "tỳ hưu", "chuông gió"):
        assert word not in text.replace("không có vật phẩm", "")


def test_xem_nha_lists_without_score():
    r = P.xem_nha({"nguoi": ["坎"], "huong": 180, "bep": "艮", "phong": "巽"})
    assert r["toa_huong"]["goi"] == "Tọa Tý hướng Ngọ" and r["cua"] == "離"
    sao = {m["cho"]: m for m in r["muc"] if m["nhom"] == "sao"}
    assert sao["cua"]["sao"]["key"] == "延" and sao["cua"]["loai"] == "hop"
    assert sao["bep"]["sao"]["key"] == "五" and sao["bep"]["loai"] == "hop"   # bếp ở phương xấu là đúng sách
    assert sao["phong"]["sao"]["key"] == "生" and sao["toa"]["loai"] == "ghi"
    assert r["dem"]["ky"] == 0 and r["cai_tao"] == [] and "diem" not in r
    # Nhà mặt Tây cho người cung Khảm: sách dặn không nên ở; vợ khác nhóm thì có cách chia gian.
    r = P.xem_nha({"nguoi": ["坎", "乾"], "huong": 270, "bep": "巽", "the_dat": ["duong_dam"]})
    nhom = [m["nhom"] for m in r["muc"] if m["loai"] in ("ky", "ghi")]
    assert "trach" in nhom and "vo_chong" in nhom and "the_dat" in nhom
    fix = {c["id"] for c in r["cai_tao"]}
    assert {"doi_cua", "ngan_rieng", "bep_phuong_xau", "da_chan_duong"} <= fix
    for bad, code in [({"nguoi": []}, "NGUOI_INVALID"), ({"nguoi": ["中"], "huong": 1}, "CUNG_INVALID"),
                      ({"nguoi": ["坎"]}, "DEGREE_INVALID"), ({"nguoi": ["坎"], "huong": 1, "x": 1}, "FIELD_UNKNOWN")]:
        with pytest.raises(P.PhongThuyError) as e:
            P.xem_nha(bad)
        assert e.value.code == code


def test_da_tran_thien_10():
    # Thiên 10 論符鎮 (quyển 678): đá có chữ khi đường, nóc nhà bên cạnh, đền chùa đâm vào nhà.
    tran = {c["id"]: c for c in P.load_cai_tao()["muc"] if c.get("loai") == "tran"}
    assert set(tran) == {"da_thach_cam_duong", "da_can_nguyen", "da_ngoc_thanh"}
    assert all(c["quyen"] == 678 and c["muc_sach"] == "論符鎮第十" for c in tran.values())
    assert "泰山石敢當" in tran["da_thach_cam_duong"]["han"] and "乾元" in tran["da_can_nguyen"]["han"]
    r = P.xem_nha({"nguoi": ["坎"], "huong": 180, "the_dat": ["mai_dam"]})
    fix = {c["id"]: c for c in r["cai_tao"]}
    assert fix["da_can_nguyen"]["loai"] == "tran" and "da_thach_cam_duong" not in fix


def test_tuc_le_tach_khoi_sach():
    tl = P.load_tuc_le()
    assert "chưa có sách" in tl["nhan"]
    assert {"guong_bat_quai", "ty_huu", "ho_lo", "chuong_gio", "mau_menh"} <= {x["id"] for x in tl["muc"]}
    r = P.xem_nha({"nguoi": ["坎"], "huong": 180, "the_dat": ["duong_dam"]})
    tuc = r["tuc_le"]["muc"]
    # Mục khớp điều kỵ đã chọn đứng đầu; tục lệ không tính vào số điều hợp, kỵ.
    assert tuc[0]["id"] == "guong_bat_quai" and tuc[0]["vi_sao"] == ["the_dat"]
    assert r["dem"] == P.xem_nha({"nguoi": ["坎"], "huong": 180, "the_dat": ["duong_dam"]})["dem"]
    mau = next(x for x in tuc if x["id"] == "mau_menh")
    assert mau["goi_y"].startswith("Cung Khảm hành Thủy") and "đen" in mau["goi_y"] and "trắng" in mau["goi_y"]
    assert not {x["id"] for x in tuc} & {c["id"] for c in r["cai_tao"]}


def test_chung_cu_cua_hay_ban_cong():
    # Mặc định tính theo cửa căn hộ, ban công ghi để đối chiếu.
    r = P.xem_nha({"nguoi": ["坎"], "huong": 45, "ban_cong": 225})
    assert r["lay"] == "cua" and r["toa_huong"]["goi"] == "Tọa Khôn hướng Cấn"
    assert r["doi_chieu"]["la"] == "ban_cong" and r["doi_chieu"]["cung"] == "坤"
    # Theo ban công: ban công thay cho cửa, cửa căn hộ ghi để đối chiếu; ghi chú nói rõ là suy luận.
    r = P.xem_nha({"nguoi": ["坎"], "huong": 45, "ban_cong": 135, "lay": "ban_cong"})
    assert r["lay"] == "ban_cong" and r["toa_huong"]["goi"] == "Tọa Càn hướng Tốn" and r["cua"] == "巽"
    assert r["doi_chieu"]["la"] == "cua" and r["doi_chieu"]["goi"] == "Tọa Khôn hướng Cấn"
    assert any("Đang tính theo ban công" in g and "Suy luận" in g for g in r["ghi_chu"])
    assert P.xem_nha({"nguoi": ["坎"], "huong": 45})["doi_chieu"] is None
    for bad, code in [({"lay": "x"}, "LAY_INVALID"), ({"lay": "ban_cong"}, "BAN_CONG_INVALID"),
                      ({"lay": "ban_cong", "ban_cong": 135, "cua": "離"}, "FIELD_UNKNOWN"),
                      ({"ban_cong": "abc"}, "DEGREE_INVALID")]:
        with pytest.raises(P.PhongThuyError) as e:
            P.xem_nha({"nguoi": ["坎"], "huong": 45, **bad})
        assert e.value.code == code


def test_boi_mach_co_sach():
    """Bồi bổ và giữ mạch: mỗi câu có nguồn trong sổ, câu gốc âm trạch có dòng cách hiểu cho đất ở, truyền thuyết tách riêng."""
    r = P.boi_mach(["ao_moi", "nuoc_dam"])
    assert r["ok"] and len(r["muc"]) == 30 and {g["key"] for g in r["nhom"]} == {"nguyen_ly", "gioi_han", "dut_mach", "cach_boi", "khoi_nuoc"}
    by = {m["id"]: m for m in r["muc"]}
    assert by["dao_san"]["lien_quan"] == ["ao_moi"] and by["nuoc_san_ngang"]["lien_quan"] == ["nuoc_dam"] and r["dem_lien_quan"] == 5
    assert by["chi_sua_sa_thuy"]["nguon"]["vi"] == "Táng Kinh Dực" and by["chi_sua_sa_thuy"]["quyen"] == 670
    assert "障空補闕，祇可施之砂水及水口" in by["chi_sua_sa_thuy"]["han"] and "山骨培補終不應" in by["khoi_nuoc"]["han"]
    assert by["tang_cao_dao_bua"]["goc"] == "duong" and by["noi_mach"]["goc"] == "am" and "Suy luận" in by["noi_mach"]["nay"]
    assert {m["ban"] for m in r["muc"]} == {1, 2} and by["cong_luc"]["di_ban"]
    tt = r["truyen_thuyet"]
    assert tt["nhan"] == "Truyền thuyết, chưa có sách" and [x["id"] for x in tt["muc"]] == ["tran_yem", "xay_thap_tran", "khai_mo_long_mach"]
    # Không có mục nào dạy trấn yểm: phần truyền thuyết chỉ kể và nói sách không dạy.
    assert all("không" in x["sach"] or "chỉ nói" in x["sach"] for x in tt["muc"])
    assert not P.boi_mach()["dem_lien_quan"]
    with pytest.raises(P.PhongThuyError):
        P.boi_mach(["khong_co"])
    x = P.xem_nha({"nguoi": ["坎"], "huong": 180, "the_dat": ["ao_moi"]})
    assert [m["id"] for m in x["boi_mach"]] == ["dao_san"] and not P.xem_nha({"nguoi": ["坎"], "huong": 180})["boi_mach"]


def test_the_nuoc_thuy_long_kinh():
    """Thế nước đồng bằng: 22 câu, ba sách; chỉ đếm; câu nước đâm thẳng kéo theo cách sửa có sách (ao hứng, gò chắn)."""
    r = P.the_nuoc(["om_nha", "dam_thang", "ngang_vua"])
    assert r["ok"] and len(r["muc"]) == 22 and r["dem"] == {"cat": 1, "hung": 1, "ghi": 1}
    assert {m["nguon"]["id"] for m in r["muc"]} == {"tlk", "qtdl", "tkd"} and "diem" not in r
    by = {m["id"]: m for m in r["muc"]}
    assert by["dam_thang"]["han"] == "直則衝，曲則朝" and by["ban_co"]["loai"] == "hung" and by["ra_khuat"]["quyen"] == 670
    with pytest.raises(P.PhongThuyError):
        P.the_nuoc(["la"])
    x = P.xem_nha({"nguoi": ["坎"], "huong": 180, "the_nuoc": ["dam_thang", "om_nha"]})
    assert [m["id"] for m in x["boi_mach"]] == ["ho_chan_nuoc_dam"] and x["boi_mach"][0]["vi_sao"] == ["the_nuoc"]
    assert sum(1 for m in x["muc"] if m["nhom"] == "the_nuoc") == 2
    b = P.boi_mach(None, ["phan_cung"])
    assert [m["id"] for m in b["muc"] if m["lien_quan"]] == ["nan_tron"]


# ----- Thước Lỗ Ban (slqj, lbk, dttt; 12/12/2026) -----
def test_thuoc_lo_ban_vi_du_lbk():
    d = P.load_thuoc_lo_ban()
    for ex in d["vi_du"]["lbk"]["muc"]:
        assert P.thuoc_lo_ban(ex["tac"])["cung"]["so"] == ex["cung"], ex


def test_thuoc_lo_ban_vi_du_slqj_chi_lech_hai_cho_da_ghi():
    d = P.load_thuoc_lo_ban()
    for ex in d["vi_du"]["slqj"]["muc"]:
        r = P.thuoc_lo_ban(ex["tac"])
        assert r["ap_bach"]["bach"], ex  # mọi số trong 用尺定法 đều "合白"
        if "lech" not in ex:
            assert r["cung"]["so"] == ex["cung"], ex
    assert sum(1 for ex in d["vi_du"]["slqj"]["muc"] if "lech" in ex) == 2


@pytest.mark.parametrize("tac,sao", [(21, "Nhất Bạch"), (28, "Bát Bạch"), (42, "Nhị Hắc"), (43.1, "Tứ Lục"), (10, "Nhất Bạch")])
def test_thuoc_lo_ban_ap_bach(tac, sao):
    assert P.thuoc_lo_ban(tac)["ap_bach"]["sao"] == sao


def test_thuoc_lo_ban_ranh_gioi_va_mat_sau():
    assert P.thuoc_lo_ban(1.79)["cung"]["vi"] == "Tài"
    assert P.thuoc_lo_ban(1.8)["cung"]["vi"] == "Bệnh"
    assert P.thuoc_lo_ban(14.4)["cung"]["vi"] == "Tài"  # hết một vòng 1 thước 4 tấc 4 phân
    r = P.thuoc_lo_ban(5)  # 5 tấc: cung 3 Ly, xấu
    assert r["cung"]["vi"] == "Ly" and r["mat_sau"]["vi"] == "Thiên Họa"
    assert r["khoang"]["tot_duoi"]["cung"] == "Tài" and r["khoang"]["tot_tren"]["cung"] == "Nghĩa"


def test_thuoc_lo_ban_cm_can_thuoc_tho_va_nhan_tuc_le():
    with pytest.raises(P.PhongThuyError):
        P.thuoc_lo_ban({"cm": 80})
    with pytest.raises(P.PhongThuyError):
        P.thuoc_lo_ban({"cm": 80, "thuoc_tho_cm": 50})
    with pytest.raises(P.PhongThuyError):
        P.thuoc_lo_ban(0)
    r = P.thuoc_lo_ban({"cm": 87, "thuoc_tho_cm": 29.8})
    assert r["thuoc_nay"]["nhan"] == "Tục lệ, chưa có sách"
    assert {m["id"]: m["cung"] for m in r["thuoc_nay"]["muc"]}["duong_trach"] == "Tài"
    assert r["khoang"]["hien_tai"]["tu_cm"] <= 87 <= r["khoang"]["hien_tai"]["den_cm"]
