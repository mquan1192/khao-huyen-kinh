"""Test tạp diệu lớp Toàn Thư: giá trị mong đợi đếm tay từ nguyên văn bài an (quyển 2), không lấy từ code."""
from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import sao_phu as sp  # noqa: E402
import tuvi_cli  # noqa: E402

B = sp.BRANCHES


def chart(**kw):
    out = tuvi_cli.run({"calendar_type": "solar", "gender": "nam"} | kw)
    assert out["ok"], out
    return out


def where(out, star_id):
    hits = [p["branch"] for p in out["chart"]["palaces"] for m in p["minor_stars"] if m["id"] == star_id]
    assert len(hits) == 1, (star_id, hits)
    return hits[0]


def test_hand_case_canh_ngo_male():
    """15/5/1990 14:30, nam: 21/4 Canh Ngọ, giờ Mùi. Lộc Tồn ở Thân, dương nam nên vòng Bác Sĩ đi thuận."""
    out = chart(birth_time="1990-05-15 14:30", query_year=2026)
    ring = ["bac_si", "luc_si", "thanh_long", "tieu_hao", "tuong_quan", "tau_thu", "phi_liem", "hy_than",
            "benh_phu", "dai_hao", "phuc_binh", "quan_phu_bs"]
    assert [where(out, s) for s in ring] == list("申酉戌亥子丑寅卯辰巳午未")
    assert where(out, "thien_thuong") == "卯" and where(out, "thien_su") == "巳"   # Nô Bộc, Tật Ách
    assert where(out, "tam_thai") == "卯"    # Tả Phù ở Mùi là mùng 1, thuận tới ngày 21
    assert where(out, "bat_toa") == "亥"     # Hữu Bật ở Mùi là mùng 1, nghịch tới ngày 21
    assert where(out, "thien_khoc") == "子" and where(out, "thien_hu") == "子"   # năm Ngọ: hai sao gặp nhau ở Tý
    assert where(out, "giai_than") == "辰"
    c = out["chart"]
    assert c["tuan_triet"]["tuan"] == ["戌", "亥"]     # Canh Ngọ thuộc tuần Giáp Tý
    assert c["tuan_triet"]["triet"] == ["午", "未"]    # 乙庚午未
    assert c["menh_chu"]["vi"] == "Lộc Tồn"            # Mệnh ở Tuất
    assert c["than_chu"]["resolved"] is False and "Hỏa Tinh" in c["than_chu"]["vi"]
    assert sorted(p["branch"] for p in c["palaces"] if p["tuan"]) == ["亥", "戌"]
    assert sorted(p["branch"] for p in c["palaces"] if p["triet"]) == ["午", "未"]
    assert all(m["tier"] == "TOAN_THU" for p in c["palaces"] for m in p["minor_stars"])
    ln = out["horoscope"]["luu_nien_sao"]   # năm xem Bính Ngọ: Thái Tuế ở Ngọ
    assert {k: ln[k]["branch"] for k in ("tang_mon", "dieu_khach", "bach_ho", "quan_phu", "thien_duc", "nguyet_duc")} == {
        "tang_mon": "申", "dieu_khach": "辰", "bach_ho": "寅", "quan_phu": "戌", "thien_duc": "卯", "nguyet_duc": "亥"}


@pytest.mark.parametrize("gender, expect", [
    ("nam", "卯寅丑子亥戌酉申未午巳辰"),   # Ất là can âm: âm nam đi nghịch
    ("nữ", "卯辰巳午未申酉戌亥子丑寅"),    # âm nữ đi thuận
])
def test_bac_si_direction_yin_year(gender, expect):
    out = chart(birth_time="1985-06-10 09:00", gender=gender)   # Ất Sửu, Lộc Tồn ở Mão
    assert out["calendar"]["lunar"]["year_can_chi_vi"] == "Ất Sửu"
    ring = [s[0] for s in sp.BAC_SI_RING]
    assert "".join(where(out, s) for s in ring) == expect


def test_tuan_triet_tables_follow_verses():
    tuan = {"子": "戌亥", "寅": "子丑", "辰": "寅卯", "午": "辰巳", "申": "午未", "戌": "申酉"}   # theo chi của can Giáp đầu tuần
    triet = {"甲": "申酉", "己": "申酉", "乙": "午未", "庚": "午未", "丙": "辰巳", "辛": "辰巳",
             "丁": "寅卯", "壬": "寅卯", "戊": "子丑", "癸": "子丑"}
    for i in range(60):
        stem, branch = sp.STEMS[i % 10], B[i % 12]
        head = B[(i - i % 10) % 12]
        r = sp.tuan_triet(stem, branch)
        assert "".join(r["tuan"]) == tuan[head], (stem, branch)
        assert "".join(r["triet"]) == triet[stem], (stem, branch)
    with pytest.raises(ValueError):
        sp.tuan_triet("甲", "丑")


def test_khoc_hu_giai_than_by_year_branch():
    base = dict(year_stem="甲", lunar_day=1, is_leap=False, sex="M", ming="子",
                palace_branch={"奴僕": "未", "疾厄": "巳"}, aux={"祿存": "寅", "左輔": "辰", "右弼": "戌"})
    khoc = "午巳辰卯寅丑子亥戌酉申未"   # khởi Tý tại Ngọ, đi nghịch (哭逆巳)
    hu = "午未申酉戌亥子丑寅卯辰巳"     # khởi Tý tại Ngọ, đi thuận (虚顺未)
    giai = "戌酉申未午巳辰卯寅丑子亥"   # khởi Tý tại Tuất, đi nghịch
    for i, yb in enumerate(B):
        stem = "甲" if i % 2 == 0 else "乙"
        pos = {s["id"]: s["branch"] for s in sp.place(**base | {"year_branch": yb, "year_stem": stem})["stars"]}
        assert (pos["thien_khoc"], pos["thien_hu"], pos["giai_than"]) == (khoc[i], hu[i], giai[i]), yb


def test_menh_chu_than_chu_tables():
    menh = dict(zip(B, ["Tham Lang", "Cự Môn", "Lộc Tồn", "Văn Khúc", "Liêm Trinh", "Vũ Khúc", "Phá Quân",
                        "Vũ Khúc", "Liêm Trinh", "Văn Khúc", "Lộc Tồn", "Cự Môn"]))
    than = dict(zip(B, [None, "Thiên Tướng", "Thiên Lương", "Thiên Đồng", "Văn Xương", "Thiên Cơ", None,
                        "Thiên Tướng", "Thiên Lương", "Thiên Đồng", "Văn Xương", "Thiên Cơ"]))
    for b in B:
        assert sp.menh_chu(b)["vi"] == menh[b]
        t = sp.than_chu(b)
        assert (t["vi"] == than[b] and t["resolved"]) if than[b] else (not t["resolved"] and "nguyên văn" in t["note"])


def test_luu_nien_ty_year():
    ln = sp.luu_nien("子")
    assert (ln["tang_mon"], ln["dieu_khach"], ln["bach_ho"], ln["quan_phu"]) == ("寅", "戌", "申", "辰")   # Quan Phù đối cung Điếu Khách
    assert ln["thien_duc"] == "酉" and ln["nguyet_duc"] == "巳" and "月德星从子上起子" in ln["nguyet_duc_note"]


def test_structure_over_many_charts():
    """Vòng Bác Sĩ phủ đủ 12 cung, Bác Sĩ đồng cung Lộc Tồn, Giải Thần đồng cung Phượng Các, Thương Sứ đúng cung."""
    for year in range(1984, 1996):
        for gender in ("nam", "nữ"):
            out = chart(birth_time=f"{year}-08-0{year % 9 + 1} 0{year % 8 + 1}:20", gender=gender)
            pal = out["chart"]["palaces"]
            ring = [where(out, s[0]) for s in sp.BAC_SI_RING]
            assert sorted(ring) == sorted(B)
            loc_ton = next(p["branch"] for p in pal for a in p["aux_stars"] if a["han"] == "祿存")
            phuong = next(p["branch"] for p in pal for a in p["aux_stars"] if a["han"] == "鳳閣")
            assert ring[0] == loc_ton and where(out, "giai_than") == phuong
            name = {p["branch"]: p["name_vi"] for p in pal}
            assert name[where(out, "thien_thuong")] == "Nô Bộc" and name[where(out, "thien_su")] == "Tật Ách"
            assert sum(p["tuan"] for p in pal) == 2 and sum(p["triet"] for p in pal) == 2
            assert set(out["chart"]["minor_star_profile"]["verses"]) == set(sp.VERSES)


def test_leap_month_leaves_day_stars_open():
    out = tuvi_cli.run({"calendar_type": "lunar", "birth_time": "2001-04-15 10:30", "gender": "nữ", "is_leap_month": True})
    assert out["ok"]
    ids = {m["id"] for p in out["chart"]["palaces"] for m in p["minor_stars"]}
    assert "tam_thai" not in ids and "bat_toa" not in ids and "bac_si" in ids
    assert {u["id"] for u in out["chart"]["minor_star_profile"]["unresolved"]} == {"tam_thai", "bat_toa"}
    assert any(w.startswith("MINOR_STARS_UNRESOLVED") for w in out["warnings"])


# ---------------------------------------------------------------- lớp sách Việt (vn_stars)

def test_vn_stars_off_by_default_and_flag_validated():
    out = chart(birth_time="1990-05-15 14:30")
    assert all(m["tier"] == "TOAN_THU" for p in out["chart"]["palaces"] for m in p["minor_stars"])
    assert out["chart"]["minor_star_profile"]["vn_stars"] is False and "SACH_VIET" not in out["chart"]["minor_star_profile"]["tiers"]
    bad = tuvi_cli.run({"calendar_type": "solar", "gender": "nam", "birth_time": "1990-05-15 14:30", "vn_stars": "yes"})
    assert bad["ok"] is False and bad["error"]["code"] == "INVALID_INPUT"


def test_vn_hand_case_canh_ngo_male():
    """15/5/1990 14:30, nam: 21/4 Canh Ngọ, giờ Mùi; Mệnh Tuất, Thân Tý, Lộc Tồn Thân, Văn Xương Mão, Văn Khúc Hợi.
    Vị trí đếm tay theo phép an của sách Việt (Tân Biên)."""
    out = chart(birth_time="1990-05-15 14:30", vn_stars=True)
    ring = ["thai_tue", "thieu_duong", "tang_mon", "thieu_am", "quan_phu", "tu_phu", "tue_pha", "long_duc",
            "bach_ho", "phuc_duc", "dieu_khach", "truc_phu"]
    assert "".join(where(out, s) for s in ring) == "午未申酉戌亥子丑寅卯辰巳"
    expect = {
        "thien_duc": "卯", "nguyet_duc": "亥", "thien_khong": "未",       # theo chi năm Ngọ
        "co_than": "申", "qua_tu": "辰",                                   # Tỵ Ngọ Mùi: Thân, Thìn
        "dao_hoa": "卯", "hoa_cai": "戌", "kiep_sat": "亥", "pha_toai": "巳",
        "thien_quan": "亥", "thien_phuc": "午", "luu_ha": "申", "thien_tru": "寅", "van_tinh": "亥",   # can Canh
        "thien_la": "辰", "dia_vong": "戌",
        "thien_tai": "辰", "thien_tho": "午",                              # Mệnh Tuất + 6, Thân Tý + 6
        "quoc_an": "辰", "duong_phu": "丑",                                # Lộc Tồn ở Thân
        "an_quang": "戌", "thien_quy": "辰",                               # ngày 21 từ Văn Xương (Mão), Văn Khúc (Hợi)
        "thien_y": "辰", "thien_giai": "亥", "dia_giai": "戌", "dau_quan": "戌",   # tháng 4, giờ Mùi
    }
    assert {k: where(out, k) for k in expect} == expect
    vn = [m for p in out["chart"]["palaces"] for m in p["minor_stars"] if m["tier"] == "SACH_VIET"]
    assert len(vn) == 38 and len({m["id"] for m in vn}) == 38
    assert next(m for m in vn if m["id"] == "luu_ha")["note"].startswith("can Đinh và Canh")
    assert "SACH_VIET" in out["chart"]["minor_star_profile"]["tiers"]
    assert any(w.startswith("VN_STARS_ENABLED") for w in out["warnings"])
    assert where(out, "thien_y") == next(p["branch"] for p in out["chart"]["palaces"] for a in p["aux_stars"] if a["han"] == "天姚")


def test_vn_year_tables_and_groups():
    base = dict(lunar_month=1, lunar_day=1, is_leap=False, hour_branch="子", ming="寅", shen="寅",
                aux={"祿存": "寅", "文昌": "戌", "文曲": "辰"})
    co = dict(zip(B, "寅寅巳巳巳申申申亥亥亥寅"))
    qua = dict(zip(B, "戌戌丑丑丑辰辰辰未未未戌"))
    dao = dict(zip(B, "酉午卯子酉午卯子酉午卯子"))
    for i, yb in enumerate(B):
        stars, opened = sp.place_vn(**base | {"year_branch": yb, "year_stem": "甲" if i % 2 == 0 else "乙"})
        pos = {s["id"]: s["branch"] for s in stars}
        assert not opened and (pos["co_than"], pos["qua_tu"], pos["dao_hoa"]) == (co[yb], qua[yb], dao[yb]), yb
        assert pos["thai_tue"] == yb and pos["tue_pha"] == B[(i + 6) % 12] and pos["thien_khong"] == B[(i + 1) % 12]
        assert pos["an_quang"] == "酉" and pos["thien_quy"] == "巳"    # mùng 1: lùi một cung từ Văn Xương, tiến một cung từ Văn Khúc
    for stem, quan, phuc in zip(sp.STEMS, "未辰巳寅卯酉亥酉戌午", "酉申子亥卯寅午巳午巳"):
        stars, _ = sp.place_vn(**base | {"year_stem": stem, "year_branch": "子" if sp.STEMS.index(stem) % 2 == 0 else "丑"})
        pos = {s["id"]: s["branch"] for s in stars}
        assert (pos["thien_quan"], pos["thien_phuc"]) == (quan, phuc), stem


def test_vn_leap_month_leaves_month_stars_open():
    out = tuvi_cli.run({"calendar_type": "lunar", "birth_time": "2001-04-15 10:30", "gender": "nữ", "is_leap_month": True, "vn_stars": True})
    assert out["ok"]
    ids = {m["id"] for p in out["chart"]["palaces"] for m in p["minor_stars"]}
    assert not ids & {"thien_y", "thien_giai", "dia_giai", "dau_quan"} and {"thai_tue", "dao_hoa", "an_quang"} <= ids
    assert {"thien_y", "thien_giai", "dia_giai", "dau_quan"} <= {u["id"] for u in out["chart"]["minor_star_profile"]["unresolved"]}
