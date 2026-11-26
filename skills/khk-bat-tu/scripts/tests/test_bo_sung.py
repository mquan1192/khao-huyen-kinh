"""Ca kiểm phần bổ sung Bát Tự. Mỗi ca lấy từ câu trong 三命通會 (ghi ở chú thích) hoặc đếm tay.
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-bat-tu
"""
from __future__ import annotations

import sys
from collections import Counter
from datetime import datetime, timedelta
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
import bat_tu_cli as B  # noqa: E402
import bo_sung as BS  # noqa: E402


def P(year, month, day, hour):
    return {k: {"stem": gz[0], "branch": gz[1]} for k, gz in zip(BS.ORDER, (year, month, day, hour))}


def star(rows, sid, basis):
    return next(r for r in rows if r["id"] == sid and r["basis"] == basis)


# ---------------------------------------------------------------- nạp âm

def test_nap_am_table_matches_thirty_headings():
    """Đề mục 「释六十甲子性质吉凶」: 甲子乙丑海中金 … 壬戌癸亥大海水."""
    want = {"甲子": "海中金", "乙丑": "海中金", "丙寅": "爐中火", "庚午": "路旁土", "壬申": "劍鋒金", "庚辰": "白蠟金", "辛巳": "白蠟金",
            "癸未": "楊柳木", "甲午": "沙中金", "壬寅": "金箔金", "戊申": "大驛土", "丙午": "天河水", "庚申": "石榴木", "癸亥": "大海水"}
    for gz, han in want.items():
        assert BS.nap_am(gz)["han"] == han, gz
    assert BS.nap_am("癸未")["vi"] == "Dương Liễu Mộc" and BS.nap_am("癸未")["element"] == "Mộc"
    every = [BS.nap_am(BS.STEMS[i % 10] + BS.BRANCHES[i % 12]) for i in range(60)]
    assert all(every[i] == every[i + 1] for i in range(0, 60, 2)), "hai can chi liền nhau cùng một nạp âm"
    assert Counter(e["element"] for e in every) == {"Kim": 12, "Mộc": 12, "Thủy": 12, "Hỏa": 12, "Thổ": 12}
    assert len({e["han"] for e in every}) == 30


def test_nap_am_every_eighth_keeps_element():
    """「甲子…隔八下生壬申…隔八上生庚辰」: ba cặp Kim liên tiếp cách nhau tám vị, rồi sang Hỏa ở 戊子."""
    assert [BS.nap_am(g)["element"] for g in ("甲子", "壬申", "庚辰", "戊子", "丙申", "甲辰", "壬子")] == ["Kim"] * 3 + ["Hỏa"] * 3 + ["Mộc"]


def test_cycle_index_rejects_mixed_polarity():
    assert BS.cycle_index("甲子") == 0 and BS.cycle_index("癸亥") == 59 and BS.cycle_index("庚辰") == 16
    with pytest.raises(ValueError):
        BS.cycle_index("甲丑")


# ---------------------------------------------------------------- trường sinh

@pytest.mark.parametrize("stem,branch,stage", [
    ("甲", "亥", "長生"), ("甲", "寅", "臨官"), ("甲", "午", "死"),      # 甲木生亥…至寅临官归禄…至午则死
    ("丙", "寅", "長生"), ("丙", "巳", "臨官"), ("丙", "酉", "死"),      # 丙火生寅…至已临官归禄…至酉则死
    ("庚", "巳", "長生"), ("庚", "申", "臨官"), ("庚", "子", "死"),      # 庚金生巳…至申临官归禄…至子则死
    ("壬", "申", "長生"), ("壬", "亥", "臨官"), ("壬", "卯", "死"),      # 壬水生申…至亥临官归禄…至卯则死
    ("戊", "寅", "長生"), ("戊", "巳", "臨官"),                          # 戊土生于寅…戊随丙临官归禄巳
    ("乙", "午", "長生"), ("乙", "亥", "死"), ("乙", "卯", "臨官"),      # 乙木生于午地…乙木死于亥; 其禄到卯
])
def test_truong_sinh_statements(stem, branch, stage):
    assert BS.truong_sinh(stem, branch)["han"] == stage


def test_truong_sinh_loc_is_lam_quan_and_cycle_is_complete():
    for s in BS.STEMS:
        assert BS.truong_sinh(s, BS._LOC[s])["han"] == "臨官", s
        assert sorted(BS.truong_sinh(s, b)["index"] for b in BS.BRANCHES) == list(range(12))
    assert BS.truong_sinh("甲", "亥")["vi"] == "Trường Sinh" and BS.truong_sinh("辛", "子")["vi"] == "Trường Sinh"


# ---------------------------------------------------------------- tuần không

def test_tuan_khong():
    """「如甲子的遁至酉而十干足，所以无戌亥」; Toàn Thư: 甲寅旬中空子丑, 甲辰旬中空寅卯."""
    assert BS.tuan_khong("甲子")["void"] == ["戌", "亥"] and BS.tuan_khong("癸酉")["void"] == ["戌", "亥"]
    assert BS.tuan_khong("甲寅")["void"] == ["子", "丑"] and BS.tuan_khong("甲辰")["void"] == ["寅", "卯"]
    t = BS.tuan_khong("庚辰")
    assert t["tuan"] == "甲戌" and t["void_vi"] == ["Thân", "Dậu"]


# ---------------------------------------------------------------- hợp xung hình hại

def kinds(rows):
    return sorted((r["type"], r["chars"], tuple(r["between"])) for r in rows)


def test_relations_pairs():
    rows = BS.relations(P("甲子", "己丑", "庚午", "丙子"))
    assert kinds(rows) == sorted([
        ("can_hop", "甲己", ("year", "month")), ("luc_hop", "子丑", ("year", "month")), ("luc_hop", "丑子", ("month", "hour")),
        ("luc_xung", "子午", ("year", "day")), ("luc_xung", "午子", ("day", "hour")), ("luc_hai", "丑午", ("month", "day")),
    ])
    hop = next(r for r in rows if r["type"] == "can_hop")
    assert hop["transforms_to"] == "Thổ" and hop["name_han"] == "中正之合" and hop["adjacent"] is True
    assert next(r for r in rows if r["chars"] == "子午")["adjacent"] is False


def test_tam_hop_needs_all_three():
    """「若三字缺一则化不成局」."""
    full = BS.relations(P("壬申", "壬子", "甲辰", "甲子"))
    assert [r["transforms_to"] for r in full if r["type"] == "tam_hop"] == ["Thủy", "Thủy"]  # 申子辰 với mỗi chữ 子
    assert not [r for r in BS.relations(P("壬申", "壬子", "甲午", "甲子")) if r["type"] == "tam_hop"]


def test_tam_hinh_and_tu_hinh():
    rows = BS.relations(P("甲寅", "己巳", "壬申", "庚子"))
    hinh = [r for r in rows if r["type"] == "tam_hinh"]
    assert sorted(r["chars"] for r in hinh) == ["寅巳", "寅申", "巳申"] and {r["han"] for r in hinh} == {"無恩之刑"}
    assert [r["chars"] for r in rows if r["type"] == "tam_hinh_du"] == ["寅巳申"]
    assert ("luc_hai", "寅巳", ("year", "month")) in kinds(rows) and ("luc_hop", "巳申", ("month", "day")) in kinds(rows)
    rows = BS.relations(P("甲子", "丁卯", "甲辰", "戊辰"))
    assert ("tam_hinh", "子卯", ("year", "month")) in kinds(rows) and ("tu_hinh", "辰辰", ("day", "hour")) in kinds(rows)
    assert ("luc_hai", "卯辰", ("month", "day")) in kinds(rows)
    assert not [r for r in BS.relations(P("甲子", "丙子", "甲寅", "甲子")) if r["type"] == "tu_hinh"], "Tý không tự hình"


def test_relations_with_outside_pillar():
    natal = P("壬申", "壬子", "甲午", "甲子")
    rows = BS.relations_with("liunian", "戊辰", natal)
    assert [r["between"] for r in rows if r["type"] == "tam_hop"] == [["liunian", "year", "month"], ["liunian", "year", "hour"]]
    assert all(r["between"][0] == "liunian" for r in rows)


# ---------------------------------------------------------------- thần sát

def test_loc_kim_du_duong_nhan():
    """「如甲子人禄在寅，辰为金舆」; 羊刃常居禄前一辰."""
    rows = BS.than_sat_targets(P("甲子", "丙寅", "乙卯", "庚辰"))
    assert star(rows, "loc", "year_stem")["targets"] == ["寅"] and star(rows, "kim_du", "year_stem")["targets"] == ["辰"]
    assert star(rows, "duong_nhan", "year_stem")["targets"] == ["卯"]
    assert star(rows, "loc", "day_stem")["targets"] == ["卯"]
    assert not [r for r in rows if r["id"] == "duong_nhan" and r["basis"] == "day_stem"], "can âm không an Dương Nhận"
    assert {s: BS._LOC[s] for s in "丙丁戊己"} == {"丙": "巳", "丁": "午", "戊": "巳", "己": "午"}


@pytest.mark.parametrize("branch,ma,ham_tri,kiep,vong,tuong,cai", [
    ("午", "申", "卯", "亥", "巳", "午", "戌"),   # 寅午戌生人，马在申; 寅午戌卯; 寅午戌以亥为劫煞; 以巳为亡神
    ("子", "寅", "酉", "巳", "亥", "子", "辰"),   # 申子辰人，马在寅; 申子辰酉; 申子辰以巳为劫煞; 以亥为亡神
    ("丑", "亥", "午", "寅", "申", "酉", "丑"),   # 巳酉丑人，马在亥; 已酉丑午; 巳酉丑以寅为劫煞; 以申为亡神
    ("未", "巳", "子", "申", "寅", "卯", "未"),   # 亥卯未人，马在巳; 亥卯未子; 亥卯未以申为劫煞; 以寅为亡神
])
def test_stars_by_tam_hop_group(branch, ma, ham_tri, kiep, vong, tuong, cai):
    assert BS._by_cuc(branch) == {"tuong_tinh": tuong, "hoa_cai": cai, "dich_ma": ma, "ham_tri": ham_tri, "kiep_sat": kiep, "vong_than": vong}


def test_co_than_qua_tu():
    """「如辛丑人得庚寅，寅为丑孤辰」; 「如寅卯辰人，巳为孤，丑为寡」."""
    rows = BS.than_sat(P("辛丑", "庚寅", "甲戌", "甲子"))
    assert star(rows, "co_than", "year_branch")["at"] == ["month"] and star(rows, "qua_tu", "year_branch")["at"] == ["day"]
    rows = BS.than_sat_targets(P("甲寅", "丙寅", "甲子", "甲子"))
    assert star(rows, "co_than", "year_branch")["targets"] == ["巳"] and star(rows, "qua_tu", "year_branch")["targets"] == ["丑"]


def test_thien_at_and_nguyet_duc():
    assert {s: BS._THIEN_AT[s] for s in "甲乙丙辛壬"} == {"甲": "丑未", "乙": "子申", "丙": "亥酉", "辛": "午寅", "壬": "卯巳"}
    assert [BS._NGUYET_DUC[b] for b in "寅申亥巳"] == ["丙", "壬", "甲", "庚"]
    rows = BS.than_sat(P("庚午", "辛巳", "庚辰", "癸未"))
    assert star(rows, "thien_at", "day_stem")["at"] == ["hour"] and star(rows, "nguyet_duc", "month_branch")["at"] == ["year", "day"]
    assert star(rows, "triet_lo", "day_stem")["at"] == ["hour"]  # 乙庚见午未, chỉ xét giờ
    assert star(rows, "vong_than", "year_branch")["at"] == ["month"] and star(rows, "kiep_sat", "day_branch")["at"] == ["month"]
    assert star(rows, "tuong_tinh", "year_branch")["at"] == [], "sao an theo chi năm không tính chính trụ năm"


def test_every_star_has_source_and_vietnamese_name():
    for r in BS.than_sat(P("庚午", "辛巳", "庚辰", "癸未")):
        want = "shenfeng_tongkao" if r["id"] == "thien_duc" else "sanming_tonghui"
        assert r["source"]["source_id"] == want and r["source"]["text"] and r["vi"] and r["basis_vi"]


def test_thien_duc_four_books():
    """神峰通考 「正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚」; 坤乾艮巽 xét chi 申亥寅巳."""
    assert "".join(BS._THIEN_DUC[b] for b in "寅卯辰巳午未申酉戌亥子丑") == "丁申壬辛亥甲癸寅丙乙巳庚"
    rows = BS.than_sat(P("丁卯", "壬寅", "丁亥", "丁未"))          # tháng Dần: Đinh, xét can
    td = star(rows, "thien_duc", "month_branch")
    assert td["on"] == "stem" and td["at"] == ["year", "day", "hour"] and td["doi_chieu"] == "bt_thien_duc"
    rows = BS.than_sat(P("甲申", "丁卯", "庚申", "丙子"))          # tháng Mão: Khôn, xét chi Thân
    td = star(rows, "thien_duc", "month_branch")
    assert td["on"] == "branch" and td["targets_vi"] == ["Thân"] and td["at"] == ["year", "day"]
    assert BS.than_sat_hits_for("甲申", P("甲申", "丁卯", "庚申", "丙子"))  # lưu niên trúng chi Thân


# ---------------------------------------------------------------- qua CLI

def test_cli_carries_additions():
    r = B.run({"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026})
    assert r["ok"], r
    pl = r["pillars"]
    assert [pl[k]["nap_am"]["vi"] for k in BS.ORDER] == ["Lộ Bàng Thổ", "Bạch Lạp Kim", "Bạch Lạp Kim", "Dương Liễu Mộc"]
    assert [pl[k]["truong_sinh"]["vi"] for k in BS.ORDER] == ["Mộc Dục", "Trường Sinh", "Dưỡng", "Quan Đới"]
    assert pl["hour"]["tu_toa"]["vi"] == "Mộ" and not any(pl[k]["void_by_day"] for k in BS.ORDER)
    assert r["tuan_khong"]["day"]["void"] == ["申", "酉"]
    assert [(x["type"], x["chars"]) for x in r["relations"]] == [("luc_hop", "午未")]
    ln = r["liunian"]
    assert ln["ganzhi"] == "丙午" and ln["nap_am"]["vi"] == "Thiên Hà Thủy" and ln["truong_sinh"]["vi"] == "Mộc Dục"
    assert {(x["type"], x["chars"]) for x in ln["relations"]} == {("tu_hinh", "午午"), ("can_hop", "丙辛"), ("luc_hop", "午未")}
    assert [h["id"] for h in ln["than_sat_hits"]] == ["tuong_tinh"]
    assert all("nap_am" in d and "truong_sinh" in d for d in r["dayun"]["pillars"])
    assert r["ruleset"]["bo_sung"]["profile"] == "KHK_BAT_TU_BO_SUNG_V1" and "Thiên Đức" not in r["ruleset"]["bo_sung"]["not_placed"]
    assert r["boundaries"]["predictive_claim"] is False


def test_void_flag_on_pillar():
    r = B.run({"birth_time": "1992-11-23 08:15", "sex": "nu"})
    assert r["ok"], r
    void = r["tuan_khong"]["day"]["void"]
    for k in ("year", "month", "hour"):
        assert r["pillars"][k]["void_by_day"] == (r["pillars"][k]["branch"] in void)
    assert r["pillars"]["day"]["void_by_day"] is False


# ---------------------------------------------------------------- đối chiếu thư viện ngoài (tự bỏ qua khi máy không cài)

def test_cross_check_lunar_python():
    """Nạp âm, tuần không trên đủ 60 hoa giáp và địa thế của nhật chủ trên ngày thật 1950 đến 2050.
    Chỗ lệch duy nhất được chấp nhận: 甲申乙酉 thư viện gọi 泉中水, Tam Mệnh Thông Hội gọi 井泉水."""
    pytest.importorskip("lunar_python")
    from lunar_python import Solar
    from lunar_python.util import LunarUtil
    t2s = str.maketrans("爐劍鋒頭澗楊長蠟釵釧燈驛靂", "炉剑锋头涧杨长蜡钗钏灯驿雳")
    stage_s = ["长生", "沐浴", "冠带", "临官", "帝旺", "衰", "病", "死", "墓", "绝", "胎", "养"]
    for i in range(60):
        gz = BS.STEMS[i % 10] + BS.BRANCHES[i % 12]
        want = LunarUtil.NAYIN[gz].replace("泉中水", "井泉水")
        assert BS.nap_am(gz)["han"].translate(t2s) == want, gz
        assert "".join(BS.tuan_khong(gz)["void"]) == LunarUtil.getXunKong(gz), gz
    t, n = datetime(1950, 1, 1, 1, 30), 0
    while t < datetime(2050, 1, 1):
        ec = Solar.fromYmdHms(t.year, t.month, t.day, t.hour, t.minute, 0).getLunar().getEightChar()
        ds = ec.getDay()[0]
        for gz, got in ((ec.getYear(), ec.getYearDiShi()), (ec.getMonth(), ec.getMonthDiShi()), (ec.getDay(), ec.getDayDiShi()), (ec.getTime(), ec.getTimeDiShi())):
            assert stage_s[BS.truong_sinh(ds, gz[1])["index"]] == got, (t, gz)
            n += 1
        t += timedelta(hours=997)
    assert n > 3000


# ---------------------------------------------------------------- Nguyệt Đức Hợp (月德合)

def test_nguyet_duc_hop_table():
    """doi_chieu/nguyet_duc.md: 寅午戌月辛, 申子辰月丁, 亥卯未月己, 巳酉丑月乙; luôn là can ngũ hợp với Nguyệt Đức."""
    want = {"寅午戌": "辛", "申子辰": "丁", "亥卯未": "己", "巳酉丑": "乙"}
    for group, stem in want.items():
        for b in group:
            assert BS._NGUYET_DUC_HOP[b] == stem
    assert set(BS._NGUYET_DUC_HOP) == set(BS.BRANCHES)
    for b in BS.BRANCHES:  # ngũ hợp: 甲己 乙庚 丙辛 丁壬 戊癸
        assert abs(BS.STEMS.index(BS._NGUYET_DUC[b]) - BS.STEMS.index(BS._NGUYET_DUC_HOP[b])) == 5


def test_nguyet_duc_hop_in_than_sat_with_source():
    rows = BS.than_sat(P("乙卯", "己丑", "丁亥", "辛酉"))  # tháng Sửu: Nguyệt Đức 庚, Nguyệt Đức Hợp 乙 (trụ năm)
    r = star(rows, "nguyet_duc_hop", "month_branch")
    assert (r["han"], r["vi"], r["on"], r["targets"], r["targets_vi"], r["at"]) == ("月德合", "Nguyệt Đức Hợp", "stem", ["乙"], ["Ất"], ["year"])
    assert r["source"]["source_id"] == "sanming_tonghui" and r["source"]["text"] and r["doi_chieu"] == "bt_nguyet_duc_hop"
    assert star(rows, "nguyet_duc", "month_branch")["targets"] == ["庚"]


# ---------------------------------------------------------------- Nhận can âm (dị bản, chỉ tham khảo)

# Ảnh chụp `than_sat` trước khi thêm dòng tham khảo, cho lá số 乙卯 己丑 丁亥 辛酉 (chỉ thiếu Nguyệt Đức Hợp, việc riêng).
THAN_SAT_BEFORE = [
    ("thien_at", "day_stem", ["亥", "酉"], ["day", "hour"]), ("loc", "day_stem", ["午"], []), ("kim_du", "day_stem", ["申"], []),
    ("thien_at", "year_stem", ["子", "申"], []), ("loc", "year_stem", ["卯"], ["year"]), ("kim_du", "year_stem", ["巳"], []),
    ("tuong_tinh", "year_branch", ["卯"], []), ("hoa_cai", "year_branch", ["未"], []), ("dich_ma", "year_branch", ["巳"], []),
    ("ham_tri", "year_branch", ["子"], []), ("kiep_sat", "year_branch", ["申"], []), ("vong_than", "year_branch", ["寅"], []),
    ("tuong_tinh", "day_branch", ["卯"], ["year"]), ("hoa_cai", "day_branch", ["未"], []), ("dich_ma", "day_branch", ["巳"], []),
    ("ham_tri", "day_branch", ["子"], []), ("kiep_sat", "day_branch", ["申"], []), ("vong_than", "day_branch", ["寅"], []),
    ("co_than", "year_branch", ["巳"], []), ("qua_tu", "year_branch", ["丑"], ["month"]), ("thien_duc", "month_branch", ["庚"], []),
    ("nguyet_duc", "month_branch", ["庚"], []), ("khong_vong", "day_pillar", ["午", "未"], []),
    ("khong_vong", "year_pillar", ["子", "丑"], ["month"]), ("triet_lo", "day_stem", ["寅", "卯"], []),
]


def test_than_sat_unchanged_by_reference_rows():
    p = P("乙卯", "己丑", "丁亥", "辛酉")  # can ngày Đinh, can năm Ất đều là can âm
    now = [(r["id"], r["basis"], r["targets"], r["at"]) for r in BS.than_sat(p) if r["id"] != "nguyet_duc_hop"]
    assert now == THAN_SAT_BEFORE
    out = BS.enrich(p)
    assert out["than_sat"] == BS.than_sat(p)
    assert not [r for r in out["than_sat"] if r["id"] == "duong_nhan"], "can âm vẫn không an Dương Nhận trong than_sat"
    assert not [r for r in out["than_sat"] if r["id"] == "duong_nhan_am"]


def test_am_nhan_reference_rows_only_for_yin_stems():
    yang = P("甲子", "丙寅", "戊午", "庚申")
    assert BS.enrich(yang)["than_sat_tham_khao"] == []
    rows = BS.enrich(P("乙卯", "己丑", "丁亥", "辛酉"))["than_sat_tham_khao"]
    assert [(r["basis"], r["position"], r["targets"]) for r in rows] == [
        ("day_stem", "sau_loc", ["未"]), ("day_stem", "truoc_loc", ["巳"]),
        ("year_stem", "sau_loc", ["辰"]), ("year_stem", "truoc_loc", ["寅"])]
    for r in rows:
        assert r["vi"] == "Nhận can âm (dị bản, chỉ tham khảo)" and r["scored"] is False and r["variant"] is True
        assert "Dị bản" in r["note"] and "không tính điểm" in r["note"] and "không đưa vào lời giải" in r["note"]
        assert "at" not in r, "dòng tham khảo không trúng trụ nào, không tính điểm"
    # chỉ một trong hai can là âm: chỉ sinh dòng cho can âm
    mixed = BS.than_sat_tham_khao(P("乙卯", "己丑", "戊午", "辛酉"))
    assert {r["basis"] for r in mixed} == {"year_stem"}


@pytest.mark.parametrize("stem,sau,truoc", [("乙", "辰", "寅"), ("丁", "未", "巳"), ("己", "未", None), ("辛", "戌", "申"), ("癸", "丑", "亥")])
def test_am_nhan_positions_per_stem(stem, sau, truoc):
    """Sau Lộc: 乙辰 丁未 己未 辛戌 癸丑 (9 sách); trước Lộc: 乙寅 丁巳 辛申 癸亥 (滴天髓闡微), không nói can Kỷ."""
    branch = "子" if stem != "癸" else "寅"
    rows = BS.than_sat_tham_khao(P(stem + branch, "甲子", "壬午", "甲子"))  # can năm âm, can ngày Nhâm (dương)
    assert [r["basis"] for r in rows] == ["year_stem"] * 2
    assert rows[0]["targets"] == [sau] and rows[0]["source"]["source_id"] == "yilin_buyi"
    assert len(rows[0]["source"]["books"].split(", ")) == 9
    if truoc:
        assert rows[1]["targets"] == [truoc] and rows[1]["source"]["source_id"] == "ditiansui_chanwei"
    else:
        assert rows[1]["targets"] == [] and rows[1]["targets_vi"] == [] and "không nói can Kỷ" in rows[1]["note"]


def test_variants_sentence_names_both_positions():
    v = next(x for x in BS.enrich(P("乙卯", "己丑", "丁亥", "辛酉"))["variants"] if x.startswith("Dương Nhận"))
    for need in ("than_sat_tham_khao", "sau Lộc", "trước Lộc", "滴天髓闡微", "không nói can Kỷ", "không tính điểm"):
        assert need in v
