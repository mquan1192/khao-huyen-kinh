"""Tests for the KHK Tử Vi skill CLI and the VN lunar calendar profile.

Run from the repo root:  PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-tu-vi
"""
from __future__ import annotations

import hashlib
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
REPO = SCRIPTS.parents[2]
ENGINE = REPO / "artifact" / "ENGINE"
sys.path.insert(0, str(SCRIPTS))

import tuvi_cli  # noqa: E402
import vn_lunar  # noqa: E402


def chart(**kw):
    raw = {"calendar_type": "solar", "gender": "nam"} | kw
    return tuvi_cli.run(raw)


def palace(out, name_vi):
    return next(p for p in out["chart"]["palaces"] if p["name_vi"] == name_vi)


# ---------------------------------------------------------------- VN calendar

@pytest.mark.parametrize("solar, lunar", [
    ((21, 1, 1985), (1985, 1, 1, False)),   # VN Tết 1985 differs from CN (20/2/1985)
    ((17, 2, 2007), (2007, 1, 1, False)),   # VN Tết 2007 differs from CN (18/2/2007)
    ((10, 2, 2024), (2024, 1, 1, False)),
    ((29, 1, 2025), (2025, 1, 1, False)),
    ((22, 3, 2023), (2023, 2, 1, True)),    # tháng 2 nhuận năm Quý Mão
    ((25, 7, 2025), (2025, 6, 1, True)),    # tháng 6 nhuận năm Ất Tỵ
    ((19, 3, 2019), (2019, 2, 14, False)),  # new moon 23:04 UTC+7 -> VN day 14, CN day 13
    ((15, 5, 1990), (1990, 4, 21, False)),
])
def test_solar_to_lunar_vn(solar, lunar):
    d = vn_lunar.solar_to_lunar(*solar)
    assert (d.year, d.month, d.day, d.is_leap) == lunar


def test_lunar_roundtrip_one_year():
    for i in range(400):
        dd, mm, yy = vn_lunar.add_days(1, 1, 2024, i)
        d = vn_lunar.solar_to_lunar(dd, mm, yy)
        assert vn_lunar.lunar_to_solar(d.day, d.month, d.year, d.is_leap) == (dd, mm, yy)


def test_calendar_range_is_fail_closed():
    with pytest.raises(vn_lunar.CalendarRangeError):
        vn_lunar.solar_to_lunar(1, 1, 1960)


def test_nonexistent_leap_month_rejected():
    with pytest.raises(ValueError):
        vn_lunar.lunar_to_solar(1, 3, 2023, True)


# ---------------------------------------------------------------- chart (values cross-checked with iztro@2.6.2 at authoring)

def test_reference_chart_1990():
    out = chart(birth_time="1990-05-15 14:30")
    assert out["ok"], out
    c = out["chart"]
    assert out["calendar"]["lunar"] == {"year": 1990, "year_can_chi_vi": "Canh Ngọ", "month": 4, "day": 21,
                                        "is_leap_month": False}
    assert out["calendar"]["hour_branch_vi"] == "Mùi"
    assert c["menh"]["branch_vi"] == "Tuất" and c["than"]["palace_vi"] == "Phúc Đức"
    assert c["cuc"]["name_vi"] == "Thổ ngũ cục"
    assert [s["vi"] for s in palace(out, "Mệnh")["main_stars"]] == ["Tử Vi", "Thiên Tướng"]
    assert [x["star_vi"] for x in c["year_sihua"]] == ["Thái Dương", "Vũ Khúc", "Thái Âm", "Thiên Đồng"]
    assert palace(out, "Mệnh")["dai_han"] == {"age_start": 5, "age_end": 14}
    assert all(out["self_check"].values())
    assert out["epistemic"] == {"class": "TRADITIONAL_RULE", "empirical_claim": False,
                                "predictive_claim": False, "scan_verified": False}


def test_tam_phuong_tu_chinh_is_precomputed():
    out = chart(birth_time="1990-05-15 14:30")
    tp = palace(out, "Mệnh")["tam_phuong_tu_chinh"]
    assert tp["doi_cung"] == "Thiên Di" and sorted(tp["tam_hop"]) == ["Quan Lộc", "Tài Bạch"]
    tp = palace(out, "Phu Thê")["tam_phuong_tu_chinh"]
    assert tp["doi_cung"] == "Quan Lộc" and sorted(tp["tam_hop"]) == ["Phúc Đức", "Thiên Di"]


def test_vn_calendar_changes_chart_vs_cn():
    out = chart(birth_time="2019-03-19 16:30", gender="nữ")
    assert out["calendar"]["lunar"]["day"] == 14
    assert [s["han"] for s in palace(out, "Mệnh")["main_stars"]] == ["廉貞", "七殺"]


def test_lunar_input_equals_solar_input():
    a = chart(birth_time="1990-05-15 14:30")
    b = chart(birth_time="1990-04-21 14:30", calendar_type="lunar")
    assert a["chart"] == b["chart"]


def test_horoscope_layers():
    out = chart(birth_time="1990-05-15 14:30", query_year=2026)
    h = out["horoscope"]
    assert h["year_can_chi_vi"] == "Bính Ngọ" and h["nominal_age_tuoi_mu"] == 37
    assert h["dai_han"]["age_start"] <= 37 <= h["dai_han"]["age_end"]
    assert h["luu_nien"]["thai_tue"] == "午"
    assert h["luu_nguyet_nhat_thoi"].startswith("UNRESOLVED")
    # Lưu niên tứ hóa năm Bính Ngọ: Đồng Lộc, Cơ Quyền, Xương Khoa, Liêm Kỵ, kèm cung đang chứa sao.
    ls = h["luu_nien_sihua"]
    assert ls["stem"] == "丙" and [i["star_han"] for i in ls["items"]] == ["天同", "天機", "文昌", "廉貞"]
    where = {s["han"]: p["branch"] for p in out["chart"]["palaces"] for s in p["main_stars"] + p["aux_stars"]}
    assert all(i["branch"] == where[i["star_han"]] for i in ls["items"])
    assert ls["basis"]["rule_type"] == "COMMON_PRACTICE_BY_ANALOGY"


def test_luu_nien_sihua_uses_the_natal_table_for_every_stem():
    """Lưu niên tứ hóa của năm Y dùng đúng bảng tứ hóa sinh niên của người sinh năm Y (cùng can)."""
    for y in range(2026, 2036):
        flow = chart(birth_time="1990-05-15 14:30", query_year=y)
        natal = chart(birth_time=f"{y}-06-15 10:00")["chart"]["year_sihua"]
        assert [(i["type"], i["star_han"]) for i in flow["horoscope"]["luu_nien_sihua"]["items"]] == \
            [(i["type"], i["star_han"]) for i in natal], y
        has_note = any(w.startswith("TU_HOA_VARIANT_LUU_NIEN") for w in flow["warnings"])
        assert has_note == (flow["horoscope"]["luu_nien_sihua"]["stem"] in "庚壬辛"), y


def test_leap_month_keeps_aux_unresolved():
    out = chart(birth_time="2023-03-25 09:00")  # tháng 2 nhuận
    assert out["ok"] and out["calendar"]["lunar"]["is_leap_month"] is True
    assert out["chart"]["aux_status"].startswith("PARTIAL_BLOCKED")
    assert out["chart"]["aux_unresolved"]


# ---------------------------------------------------------------- ask-first / fail-closed

@pytest.mark.parametrize("raw, code", [
    ({"calendar_type": "solar", "gender": "nam"}, "MISSING_BIRTH_TIME"),
    ({"calendar_type": "solar", "birth_time": "1990-05-15 14:30"}, "MISSING_GENDER"),
    ({"birth_time": "1990-05-15 14:30", "gender": "nam"}, "MISSING_CALENDAR_TYPE"),
    ({"calendar_type": "solar", "birth_time": "1990-05-15", "gender": "nam"}, "INVALID_BIRTH_TIME"),
    ({"calendar_type": "solar", "birth_time": "1990-05-15 23:10", "gender": "nam"}, "LATE_ZI_RULE_REQUIRED"),
    ({"calendar_type": "solar", "birth_time": "1960-05-15 10:00", "gender": "nam"}, "CALENDAR_HISTORICAL_BLOCKED"),
    ({"calendar_type": "lunar", "birth_time": "2023-03-01 10:00", "gender": "nam", "is_leap_month": True},
     "INVALID_LUNAR_DATE"),
])
def test_errors_ask_user(raw, code):
    out = tuvi_cli.run(raw)
    assert out["ok"] is False and out["error"]["code"] == code
    if code != "INVALID_BIRTH_TIME":
        assert out["ask_user"], "every blocking error must tell the model what to ask"


# KA-01: ngày dương không có thật và múi giờ ngoài -12…14 phải là lỗi nhập (422), không để engine ném lỗi (500).
@pytest.mark.parametrize("birth_time", ["1990-02-30 14:30", "1991-02-29 08:00", "1990-04-31 10:00", "1990-13-01 10:00"])
def test_nonexistent_solar_date_is_input_error(birth_time):
    out = chart(birth_time=birth_time)
    assert out["ok"] is False and out["error"]["code"] == "INVALID_BIRTH_TIME"
    assert "không có trong lịch" in out["error"]["message"] and out["ask_user"]


@pytest.mark.parametrize("utc", [30, 24, 14.5, -12.5, "abc", "7h", float("nan"), True])
def test_utc_offset_out_of_range_is_input_error(utc):
    out = chart(birth_time="1990-05-15 14:30", utc_offset=utc)
    assert out["ok"] is False and out["error"]["code"] == "UTC_OFFSET_INVALID"
    assert "-12" in out["error"]["message"] and "+14" in out["error"]["message"] and out["ask_user"]


@pytest.mark.parametrize("utc", [-12, 0, 5.5, 7, 14])
def test_utc_offset_in_range_is_kept(utc):
    out = chart(birth_time="1990-05-15 14:30", utc_offset=utc)
    assert out["ok"] is True, out.get("error")
    assert out["normalized_input"]["utc_offset"] == utc


def test_utc_offset_defaults_to_7():
    assert chart(birth_time="1990-05-15 14:30")["normalized_input"]["utc_offset"] == 7
    assert chart(birth_time="1990-05-15 14:30", utc_offset=None)["normalized_input"]["utc_offset"] == 7


def test_late_zi_next_day_vs_same_day():
    nxt = chart(birth_time="1990-05-15 23:30", late_zi_rule="next_day")
    same = chart(birth_time="1990-05-15 23:30", late_zi_rule="same_day")
    assert nxt["calendar"]["lunar"]["day"] == 22 and same["calendar"]["lunar"]["day"] == 21
    assert nxt["ruleset"]["day_boundary"] == "LATE_ZI_NEXT_DAY"


def test_pre_1968_lunar_input_is_transported_with_warning():
    out = chart(birth_time="1960-04-21 10:30", calendar_type="lunar", gender="nữ")
    assert out["ok"] and out["calendar"]["solar_date_used"] is None
    assert any(w.startswith("UNVERIFIED_LUNAR_INPUT") for w in out["warnings"])


@pytest.mark.parametrize("birth, stem_vi", [("1990-05-15 14:30", "Canh"), ("2002-06-01 10:00", "Nhâm"),
                                             ("2001-11-03 07:10", "Tân")])
def test_tu_hoa_variant_note_keeps_khk_default(birth, stem_vi):
    out = chart(birth_time=birth)
    notes = [w for w in out["warnings"] if w.startswith("TU_HOA_VARIANT")]
    assert len(notes) == 1 and stem_vi in notes[0]
    assert out["ruleset"]["engine_profiles"]["四化"] == "QUANSHU_WIKISOURCE_CURRENT"


def test_no_variant_note_for_stable_stems():
    out = chart(birth_time="1984-06-01 10:00")  # Giáp Tý
    assert not [w for w in out["warnings"] if w.startswith("TU_HOA_VARIANT")]


def test_hour_boundary_warning():
    out = chart(birth_time="1990-05-15 14:55")
    assert any(w.startswith("HOUR_BOUNDARY_SENSITIVE") for w in out["warnings"])


# ---------------------------------------------------------------- integrity

def _engine_sums():
    sums = {}
    for line in (ENGINE / "META" / "CHECKSUMS_FULL_RUN42854.sha256").read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-f]{64})\s+\./(.+)$", line.strip())
        if m:
            sums[m.group(2)] = m.group(1)
    return sums


def test_tampered_engine_fails_closed(tmp_path):
    fake = tmp_path / "ENGINE"
    (fake / "META").mkdir(parents=True)
    shutil.copy(ENGINE / "META" / "CHECKSUMS_FULL_RUN42854.sha256", fake / "META")
    for rel in tuvi_cli.ENGINE_MODULES:
        (fake / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ENGINE / rel, fake / rel)
    with (fake / tuvi_cli.ENGINE_MODULES[0]).open("a") as f:
        f.write("\n# tampered\n")
    out = tuvi_cli.run({"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam"}, fake)
    assert out["error"]["code"] == "BOOT_INTEGRITY_FAIL_ENGINE"


def test_sealed_bytecode_untouched_after_cli_run():
    subprocess.run([sys.executable, str(SCRIPTS / "tuvi_cli.py"), "--input", "-"],
                   input=json.dumps({"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam"}),
                   text=True, capture_output=True, check=True)
    sums = _engine_sums()
    for rel in tuvi_cli.ENGINE_MODULES:
        p = Path(rel)
        pyc = p.parent / "__pycache__" / f"{p.stem}.cpython-313.pyc"
        if str(pyc) in sums:
            assert hashlib.sha256((ENGINE / pyc).read_bytes()).hexdigest() == sums[str(pyc)]


# ---------- GĐ2: độ sáng, Khôi Việt, Hỏa Linh ----------

import quanshu_brightness as qb  # noqa: E402

MAIN_14 = ["紫微", "天機", "太陽", "武曲", "天同", "廉貞", "天府", "太陰", "貪狼", "巨門", "天相", "天梁", "七殺", "破軍"]


def test_brightness_table_complete_and_consistent():
    t = qb.table()
    for b, stars in t.items():
        for s in MAIN_14 + ["文昌", "文曲", "火星", "鈴星"]:
            assert s in stars, (b, s)
        assert ("祿存" in stars) == (b not in "辰戌丑未")
        assert ("擎羊" in stars) == (b not in "寅申巳亥")
        assert ("陀羅" in stars) == (b not in "子午卯酉")


@pytest.mark.parametrize("star,branch,level", [
    ("紫微", "子", "Bình hòa"), ("紫微", "午", "Miếu"), ("太陽", "子", "Hãm"), ("太陽", "卯", "Miếu"),
    ("天機", "丑", "Hãm"), ("巨門", "辰", "Hãm"), ("擎羊", "辰", "Miếu"), ("文昌", "午", "Hãm"),
])
def test_brightness_known_cells(star, branch, level):
    assert qb.brightness(star, branch)["vi"] == level


def test_brightness_table_tamper_detected(monkeypatch, tmp_path):
    f = tmp_path / "t.txt"
    f.write_bytes(qb.TABLE_FILE.read_bytes().replace("紫廉".encode(), "廉紫".encode(), 1))
    monkeypatch.setattr(qb, "TABLE_FILE", f)
    qb.table.cache_clear()
    with pytest.raises(qb.BrightnessTableError):
        qb.table()
    qb.table.cache_clear()


def test_chart_has_brightness_on_main_stars():
    out = chart(birth_time="1990-05-15 14:30")
    for p in out["chart"]["palaces"]:
        for s in p["main_stars"]:
            assert s["brightness"]["vi"]
    assert out["chart"]["brightness_profile"]["scan_verified"] is False


def test_khoi_viet_hoa_linh_default_pair_only():
    out = chart(birth_time="1990-05-15 14:30")
    kv = out["chart"]["khoi_viet_hoa_linh"]
    assert kv["khoi_viet"]["unordered_pair"] == ["丑", "未"] and kv["khoi_viet"]["placed"] is False
    assert kv["hoa_linh"]["unordered_start_pair"] == ["丑", "卯"] and kv["hoa_linh"]["placed"] is False
    names = {s["han"] for p in out["chart"]["palaces"] for s in p["aux_stars"]}
    assert not names & {"天魁", "天鉞", "火星", "鈴星"}


def test_secondary_profiles_place_stars_when_enabled():
    out = chart(birth_time="1990-05-15 14:30", secondary_aux_profiles=True)
    pos = {s["han"]: p["branch"] for p in out["chart"]["palaces"] for s in p["aux_stars"]}
    assert (pos["天魁"], pos["天鉞"], pos["火星"], pos["鈴星"]) == ("丑", "未", "申", "戌")
    assert any(w.startswith("SECONDARY_AUX_PROFILE_ENABLED") for w in out["warnings"])
    assert any(w.startswith("KHOI_VIET_VARIANT") for w in out["warnings"])  # năm Canh


def test_secondary_flag_must_be_bool():
    out = chart(birth_time="1990-05-15 14:30", secondary_aux_profiles="yes")
    assert out["error"]["code"] == "INVALID_INPUT"


def test_notes_and_errors_are_vietnamese():
    """Lưu ý của engine niêm phong (tiếng Anh) phải ra tiếng Việt kèm mã; lỗi nhập liệu cũng bằng tiếng Việt."""
    coded = re.compile(r"^[A-Z][A-Z0-9_]{2,}: \S")
    assert all(coded.match(v) for v in tuvi_cli.ENGINE_NOTE_VI.values())
    seen = set()
    for kw in (dict(birth_time="1990-05-15 14:30", query_year=2026),
               dict(birth_time="1985-01-03 02:10", gender="nữ", secondary_aux_profiles=True, vn_stars=True, query_year=2026),
               dict(birth_time="1993-03-10 10:00", calendar_type="lunar", is_leap_month=True, query_year=2026),
               dict(birth_time="2001-04-05 23:30", late_zi_rule="next_day", birth_time_uncertainty_minutes=30),
               dict(birth_time="1950-02-17 08:00", calendar_type="lunar", query_year=2026)):
        out = chart(**kw)
        assert out["ok"], out
        seen.update(out["warnings"])
    assert len(seen) >= 15
    for w in seen:
        assert coded.match(w) and not w.startswith("ENGINE_NOTE"), w
        assert not re.search(r"\b(transcription|physical scan|unresolved|operational|collated)\b", w), w
    # Câu engine chưa có trong bảng: giữ nguyên văn, gắn mã để dễ thấy.
    assert tuvi_cli.note_vi("some new engine note") == "ENGINE_NOTE: some new engine note"
    assert tuvi_cli.note_vi("TRUE_SOLAR_TIME_NOT_APPLIED: x") == "TRUE_SOLAR_TIME_NOT_APPLIED: x"
    for kw, code in ((dict(birth_time="1990-05-15 25:00"), "INVALID_BIRTH_TIME"), (dict(birth_time="1990-05-15 10:00", query_year=1980), "INVALID_INPUT"),
                     (dict(birth_time="1990-13-15 10:00", calendar_type="lunar"), "INVALID_LUNAR_DATE"),
                     (dict(birth_time="1991-05-15 10:00", calendar_type="lunar", is_leap_month=True), "INVALID_LUNAR_DATE"),
                     (dict(birth_time="1890-05-15 10:00"), "CALENDAR_HISTORICAL_BLOCKED"), (dict(birth_time="1990-05-15 23:10"), "LATE_ZI_RULE_REQUIRED")):
        err = chart(**kw)["error"]
        assert err["code"] == code, (kw, err)
        assert not re.search(r"\b(must|is required|out of range|precedes|does not exist|has no|outside|needs)\b", err["message"]), err
