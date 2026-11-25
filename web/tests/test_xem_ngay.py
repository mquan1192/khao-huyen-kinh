"""Test Chọn ngày dạng lịch: thang điểm, tục lệ Việt, đọc âm Hán Việt và API /api/xem-ngay."""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB))
import han_viet as V  # noqa: E402
import khk_api as A  # noqa: E402
import xem_ngay as X  # noqa: E402
from test_server import _start, jreq  # noqa: E402


@pytest.mark.parametrize("age, rem", [(19, 1), (37, 1), (21, 3), (33, 6), (60, 6), (17, 8), (35, 8)])
def test_kim_lau_hits(age, rem):
    assert X.kim_lau(age)["remainder"] == rem


@pytest.mark.parametrize("age", [18, 20, 22, 23, 27, 36, 38])
def test_kim_lau_clear(age):
    assert X.kim_lau(age) is None


@pytest.mark.parametrize("age, cung", [(10, 1), (20, 2), (30, 3), (40, 4), (50, 5), (60, 6), (70, 1), (80, 2), (37, 4), (35, 2), (9, None)])
def test_hoang_oc(age, cung):
    r = X.hoang_oc(age)
    assert (r["cung"] if r else None) == cung


def test_tam_tai():
    # Thân Tý Thìn phạm năm Dần Mão Thìn; Dần Ngọ Tuất phạm Thân Dậu Tuất.
    assert [X.tam_tai("子", y) for y in (2034, 2035, 2036, 2037)] == [True, True, True, False]
    assert [X.tam_tai("午", y) for y in (2028, 2029, 2030, 2031)] == [True, True, True, False]
    assert X.year_branch(2026) == "午" and X.year_branch(1990) == "午"


def test_scale_covers_0_to_10_and_score_rules():
    pts = sorted(p for s in X.SCALE for p in range(s["min"], s["max"] + 1))
    assert pts == list(range(11))
    base = {"decision": "STRICT_DATE_HOUR", "action_state": "YI", "yi_matched": ["a"], "person_conflicts": [], "person_supports": []}
    assert X.score(base) == 7
    assert X.score({**base, "yi_matched": ["a", "b", "c"]}) == 8
    assert X.score({**base, "person_supports": [{}], "yi_matched": ["a", "b", "c"]}) == 10
    assert X.score({**base, "decision": "REVIEW"}) == 5
    assert X.score({**base, "decision": "REVIEW", "action_state": "BOTH"}) == 4
    assert X.score({**base, "decision": "REVIEW", "action_state": "NEITHER"}) == 3
    assert X.score({**base, "decision": "REVIEW", "person_conflicts": [{}]}) == 2
    assert X.score({**base, "decision": "REJECT"}) == 1
    assert X.score({**base, "decision": "REJECT", "person_conflicts": [{}]}) == 0


def test_han_viet_reading():
    assert V.read("天徳合") == "Thiên Đức Hợp"
    assert V.read("成日") == "Trực Thành" and V.read("壬日") == "Ngày Nhâm"
    assert V.read("元武") == "Huyền Vũ" and V.read("天乙貴人") == "Thiên Ất Quý Nhân"
    assert V.read("丙寅") == "Bính Dần"


@pytest.fixture(scope="module")
def year_result():
    return X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-12-31",
                    "people": [{"name": "Anh", "birth_date": "1990-05-15"}, {"name": "Em", "birth_date": "1995-01-20"}]},
                   lambda k, p: A.run_mon(k, p))


def test_build_year(year_result):
    r = year_result
    assert r["ok"] and len(r["days"]) == 365 and sum(r["counts"].values()) == 365
    assert [d["date"] for d in r["days"]] == sorted(d["date"] for d in r["days"])
    # Sinh 20/01/1995 là trước Tết: năm âm Giáp Tuất 1994; trụ năm Bát Tự cũng Giáp Tuất (trước Lập Xuân).
    em = r["people"][1]
    assert em["lunar_birth_year"] == 1994 and em["year_ganzhi"] == "甲戌"
    for d in r["days"]:
        assert X.level(d["score"])["key"] == d["level"]
        if d["decision"].startswith("STRICT"):
            assert d["score"] >= 7 and not d["ji"]
    anh_2026 = next(t for t in r["tuc_viet"] if t["person"] == "Anh" and t["lunar_year"] == 2026)
    assert anh_2026["tuoi_mu"] == 37 and anh_2026["flags"][0]["code"] == "KIM_LAU"
    assert any("TUC_VIET_SEPARATE" in w for w in r["warnings"])


def test_build_rejects_bad_input():
    run = lambda k, p: A.run_mon(k, p)  # noqa: E731
    with pytest.raises(A.ApiError):
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2028-03-01"}, run)
    with pytest.raises(A.ApiError):
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-01-31", "people": [{"birth_date": "x"}]}, run)


def test_api_xem_ngay_needs_token_and_runs():
    srv, url = _start({"KHK_TOKEN": "246810"})
    try:
        body = {"action": "移徙", "start_date": "2027-03-01", "end_date": "2027-03-31",
                "people": [{"name": "A", "birth_date": "1990-05-15"}], "site": {"sitting_branch": "子"}}
        assert jreq(f"{url}/api/xem-ngay", body)[0] == 401
        s, _, d = jreq(f"{url}/api/xem-ngay", body, headers={"Authorization": "Bearer 246810"})
        assert s == 200 and d["schema"] == X.SCHEMA and d["site"]["facing_branch"] == "午" and not d["needs_site"]
        s, _, d = jreq(f"{url}/api/xem-ngay", {"action": "嫁娶"}, headers={"Authorization": "Bearer 246810"})
        assert s == 422 and d["error"]["code"] == "DATE_RANGE_REQUIRED"
    finally:
        srv.shutdown()
        srv.server_close()


# ---------- Vai người theo việc, giờ hoàng đạo, ngày kỵ dân gian ----------

RUN = lambda k, p: A.run_mon(k, p)  # noqa: E731


def test_roles_table_is_consistent():
    for action, roles in {**X.ROLES, "": X.ROLES_DEFAULT}.items():
        keys = [r["key"] for r in roles]
        assert len(keys) == len(set(keys)), action
        assert roles[0]["first"] and roles[0]["main"], action       # vai đầu là vai chính hiện sẵn
        assert not roles[-1]["main"], action                          # vai cuối là vai phụ để thêm tùy ý
        for r in roles:
            assert set(r["tuc"]) <= {"kim_lau", "hoang_oc", "tam_tai", "dai_loi"}
            assert not r["tuc"] or r["main"], (action, r["key"])    # tục chỉ xét cho vai chính
    # Cưới: Kim Lâu chỉ xét cô dâu; làm nhà: chủ nhà và người mượn tuổi.
    w = {r["key"]: r for r in X.ROLES["嫁娶"]}
    assert "kim_lau" in w["co_dau"]["tuc"] and "kim_lau" not in w["chu_re"]["tuc"]
    b = {r["key"]: r for r in X.ROLES["興造動土"]}
    assert b["chu_nha"]["tuc"] == b["muon_tuoi"]["tuc"] == ["kim_lau", "hoang_oc", "tam_tai"]
    assert X.MAX_PEOPLE >= 6


def test_wedding_roles_apply_folk_rules_to_the_right_person():
    r = X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-12-31",
                 "people": [{"birth_date": "1990-05-15", "role": "chu_re"}, {"birth_date": "1992-11-23", "role": "co_dau"},
                            {"name": "Mẹ", "birth_date": "1965-03-02", "role": "cha_me"}]}, RUN)
    by = {p["name"]: p for p in r["people"]}
    assert by["Chú rể"]["main"] and by["Cô dâu"]["main"] and not by["Mẹ"]["main"]
    # Chú rể 37 tuổi mụ năm 2026 (chia 9 dư 1) nhưng Kim Lâu khi cưới không xét chú rể.
    assert not any(f["code"] == "KIM_LAU" for t in r["tuc_viet"] if t["person"] == "Chú rể" for f in t["flags"])
    # Cô dâu Nhâm Thân, 35 tuổi mụ năm 2026 (dư 8): có cảnh báo, kèm ghi chú 8 tuổi không kỵ.
    cd = next(t for t in r["tuc_viet"] if t["person"] == "Cô dâu" and t["lunar_year"] == 2026)
    assert cd["flags"][0]["code"] == "KIM_LAU" and "8 tuổi" in cd["flags"][0]["note_vi"]
    assert not any(t["person"] == "Mẹ" for t in r["tuc_viet"])
    # Mẹ sinh 1965 (trước 1968): năm âm theo lịch UTC+8, Ất Tỵ; có cảnh báo riêng.
    assert by["Mẹ"]["lunar_birth_ganzhi"] == "乙巳" and by["Mẹ"]["lunar_calendar"] == "VN_AMLICH_UTC8_1900_1967_V1"
    assert any("LUNAR_PRE1968_UTC8" in w for w in r["warnings"]) and any("ROLE_SECONDARY" in w for w in r["warnings"])
    # Người phụ bị xung không kéo điểm: ngày Hợi xung tuổi Tỵ của mẹ chỉ nằm ở conflicts_other.
    hit = [d for d in r["days"] if d["conflicts_other"]]
    assert hit and all(c["person"] == "Mẹ" for d in hit for c in d["conflicts_other"])
    assert all(c["person"] != "Mẹ" for d in r["days"] for c in d["conflicts"] + d["supports"])
    same = X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-12-31",
                    "people": [{"birth_date": "1990-05-15", "role": "chu_re"}, {"birth_date": "1992-11-23", "role": "co_dau"}]}, RUN)
    assert [d["score"] for d in same["days"]] == [d["score"] for d in r["days"]]
    # Tháng đại lợi chỉ theo tuổi cô dâu (Nhâm Thân: tháng 2 và 8), chỉ báo, không đổi điểm.
    assert [(t["person"], t["dai_loi_months"]) for t in r["thang_cuoi"]] == [("Cô dâu", [2, 8])]
    assert any("THANG_CUOI_TUC" in w for w in r["warnings"]) and "惑世誣民" in r["ruleset"]["thang_cuoi"]["critique"]


def test_dai_loi_follows_the_quoted_rule():
    """「子寅辰午申戌六陽年自本命前一月向前順數 … 六隂年自本命後一月向後逆數」, sáu nhãn rồi lặp lại;
    sách tự kiểm: "第十二月為女本命第六月為本命之衝"."""
    for i, b in enumerate(X.CHI):
        t = X.dai_loi(b)
        by_branch = {m["branch"]: m["code"] for m in t["months"]}
        step = 1 if i % 2 == 0 else -1
        seq = [by_branch[X.CHI[(i + step * k) % 12]] for k in range(1, 13)]
        assert seq == [c for c, _ in X.DAI_LOI] * 2, b
        assert X.CHI[(i + step * 12) % 12] == b and by_branch[b] == "妨本身"
        assert by_branch[X.CHI[(i + 6) % 12]] == "妨本身"
        assert t["dai_loi_months"][1] - t["dai_loi_months"][0] == 6
    assert X.dai_loi("子")["dai_loi_months"] == [6, 12] and X.dai_loi("丑")["dai_loi_months"] == [5, 11]
    assert X.dai_loi("寅")["months"][0] == {"month": 1, "branch": "寅", "code": "妨本身", "vi": "Kỵ cô dâu"}


def test_engagement_has_no_wedding_month():
    r = X.build({"action": "納采問名", "start_date": "2027-01-01", "end_date": "2027-01-31",
                 "people": [{"birth_date": "1992-11-23", "role": "co_dau"}]}, RUN)
    assert r["thang_cuoi"] == [] and not any("THANG_CUOI_TUC" in w for w in r["warnings"])


def test_borrowed_age_makes_owner_secondary():
    r = X.build({"action": "興造動土", "start_date": "2027-03-01", "end_date": "2027-04-30",
                 "people": [{"birth_date": "1990-05-15", "role": "chu_nha"},
                            {"name": "Bác Tư", "birth_date": "1961-08-20", "role": "muon_tuoi"}],
                 "site": {"sitting_branch": "子"}}, RUN)
    by = {p["name"]: p for p in r["people"]}
    assert not by["Chủ nhà"]["main"] and by["Chủ nhà"]["note_vi"] and by["Bác Tư"]["main"]
    assert {t["person"] for t in r["tuc_viet"]} == {"Chủ nhà", "Bác Tư"}
    assert all(c["person"] == "Bác Tư" for d in r["days"] for c in d["conflicts"])


def test_role_validation_and_duplicate_names():
    with pytest.raises(A.ApiError) as e:
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-01-31",
                 "people": [{"birth_date": "1990-05-15", "role": "chu_nha"}]}, RUN)
    assert e.value.code == "ROLE_INVALID"
    with pytest.raises(A.ApiError) as e:
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-01-31",
                 "people": [{"birth_date": "1890-05-15", "role": "co_dau"}]}, RUN)
    assert e.value.code == "BIRTH_YEAR_RANGE"
    with pytest.raises(A.ApiError):
        X.build({"action": "嫁娶", "start_date": "2027-01-01", "end_date": "2027-01-31",
                 "people": [{"birth_date": "1990-05-15"}] * (X.MAX_PEOPLE + 1)}, RUN)
    r = X.build({"action": "出行", "start_date": "2027-01-01", "end_date": "2027-01-10",
                 "people": [{"birth_date": "1990-05-15", "role": "khac"}, {"birth_date": "1991-05-15", "role": "khac"}]}, RUN)
    assert [p["name"] for p in r["people"]] == ["Người đi cùng", "Người đi cùng 2"]
    assert r["roles"] == X.ROLES_DEFAULT and not r["tuc_viet"]


def test_hoang_dao_hours_match_volume_32_table():
    """Công thức 12 thần theo chi ngày phải khớp các ngày đã kiểm của bảng 六十日時辰定局 (Hiệp Kỷ quyển 32)."""
    import yaml
    reg = yaml.safe_load((A.REPO / "artifact/ENGINE/CURRENT_RUN26704/REGISTRIES/J1_VOL32_HOUR_TABLE_TRANSCRIPTION.yaml")
                         .read_text(encoding="utf-8"))
    names = set(X.HOANG_DAO_SEQ)
    checked, missing = 0, []
    for gz, day in reg["verified_days"].items():
        gods = X.hour_gods(gz[1])
        for branch, cell in day["cells"].items():
            in_table = [x for x in cell if x in names]
            if in_table:
                assert in_table == [gods[branch]], (gz, branch, cell)   # không ô nào ghi thần khác công thức
            else:
                missing.append((gz, branch))
            checked += 1
    assert checked >= 48
    # Bản chép thiếu đúng một ô: ngày 庚申 giờ 未 không ghi 玉堂 (11 ô còn lại của ngày ấy khớp vòng 12 thần).
    assert missing == [("庚申", "未")]
    # Bảng dân gian quen thuộc: ngày Tý, Ngọ có giờ hoàng đạo Tý, Sửu, Mão, Ngọ, Thân, Dậu.
    assert [h["branch_vi"] for h in X.hoang_dao_hours("子")] == ["Tý", "Sửu", "Mão", "Ngọ", "Thân", "Dậu"]
    assert [h["branch_vi"] for h in X.hoang_dao_hours("午")] == ["Tý", "Sửu", "Mão", "Ngọ", "Thân", "Dậu"]
    assert [h["branch_vi"] for h in X.hoang_dao_hours("寅")] == ["Tý", "Sửu", "Thìn", "Tỵ", "Mùi", "Tuất"]
    assert [h["branch_vi"] for h in X.hoang_dao_hours("辰")] == ["Dần", "Thìn", "Tỵ", "Thân", "Dậu", "Hợi"]
    assert {h["than_vi"] for h in X.hoang_dao_hours("子")} == {"Thanh Long", "Minh Đường", "Kim Quỹ", "Bảo Quang", "Ngọc Đường", "Tư Mệnh"}


def test_day_has_hoang_dao_and_folk_days(year_result):
    r = year_result
    assert set(r["hoang_dao"]) == set(X.CHI) and all(len(v) == 6 for v in r["hoang_dao"].values())
    for d in r["days"]:
        good = {h["branch"] for h in r["hoang_dao"][d["day_ganzhi"][1]]}
        assert set(d["hd_off"]) <= good
        codes = {t["code"] for t in d["tuc_ngay"]}
        assert ("TAM_NUONG" in codes) == (d["lunar"]["day"] in {3, 7, 13, 18, 22, 27})
        assert ("NGUYET_KY" in codes) == (d["lunar"]["day"] in {5, 14, 23})
    # Ngày Tý: giờ Ngọ là Tư Mệnh (hoàng đạo) nhưng phá ngày nên engine đã loại.
    ty = next(d for d in r["days"] if d["day_ganzhi"][1] == "子")
    assert "午" in ty["hd_off"]
    # Không khai vai (API cũ) vẫn chạy như trước: mọi người là người chính.
    assert all(p["main"] and p["role"] == "" for p in r["people"])


def test_pre1968_lunar_year_by_tet():
    sys.path.insert(0, str(A.SKILLS / "khk-tu-vi" / "scripts"))
    import vn_lunar
    # Ngày Tết các năm trước 1968 (lịch tính ở UTC+8).
    for y, (d, m) in {1930: (30, 1), 1945: (13, 2), 1950: (17, 2), 1955: (24, 1), 1960: (28, 1), 1963: (25, 1),
                      1965: (2, 2), 1967: (9, 2)}.items():
        lu = vn_lunar.solar_to_lunar_pre1968(d, m, y)
        assert (lu.day, lu.month, lu.year, lu.is_leap) == (1, 1, y, False)
    assert vn_lunar.solar_to_lunar_pre1968(1, 2, 1965).year == 1964          # trước Tết Ất Tỵ
    with pytest.raises(vn_lunar.CalendarRangeError):
        vn_lunar.solar_to_lunar_pre1968(1, 1, 1968)
    with pytest.raises(vn_lunar.CalendarRangeError):
        vn_lunar.solar_to_lunar(1, 1, 1967)                                  # profile UTC+7 vẫn đóng trước 1968


def test_api_roles_endpoint():
    srv, url = _start({"KHK_TOKEN": "246810"})
    try:
        assert jreq(f"{url}/api/xem-ngay/roles")[0] == 401
        s, _, d = jreq(f"{url}/api/xem-ngay/roles", headers={"Authorization": "Bearer 246810"})
        assert s == 200 and d["roles"]["嫁娶"][0]["key"] == "co_dau" and d["max_people"] == X.MAX_PEOPLE
        body = {"action": "嫁娶", "start_date": "2027-03-01", "end_date": "2027-03-31",
                "people": [{"birth_date": "1992-11-23", "role": "co_dau"}, {"birth_date": "1990-05-15", "role": "chu_re"}]}
        s, _, d = jreq(f"{url}/api/xem-ngay", body, headers={"Authorization": "Bearer 246810"})
        assert s == 200 and [p["role_vi"] for p in d["people"]] == ["Cô dâu", "Chú rể"]
    finally:
        srv.shutdown()
        srv.server_close()
