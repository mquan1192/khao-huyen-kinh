"""Test Sổ vận mệnh. Chạy từ gốc repo:
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider skills/khk-van-menh
"""
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import so_van_menh as S  # noqa: E402

BASE = {"label": "Mẫu", "calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam",
        "utc_offset": 7, "query_year": 2026}


def test_combines_both_engines_without_changing_them():
    r = S.run(BASE)
    assert r["ok"]
    assert r["tu_vi"] == S.TV.run({k: v for k, v in BASE.items() if k != "label"})
    assert r["bat_tu"] == S.BT.run({"birth_time": BASE["birth_time"], "gender": "nam", "utc_offset": 7, "query_year": 2026})
    assert r["boundaries"]["predictive_claim"] is False


def test_tu_vi_dai_han_years_match_horoscope():
    r = S.run(BASE)
    h = r["tu_vi"]["horoscope"]
    cur = [x for x in r["timeline"]["tu_vi_dai_han"] if x["lunar_years"][0] <= 2026 <= x["lunar_years"][1]]
    assert len(cur) == 1 and cur[0]["palace_vi"] == h["dai_han"]["palace_vi"]
    spans = r["timeline"]["tu_vi_dai_han"]
    assert all(b["lunar_years"][0] == a["lunar_years"][1] + 1 for a, b in zip(spans, spans[1:]))


def test_journal_alignment_uses_lichun_and_tet():
    r = S.run({**BASE, "journal": [{"date": "1995-01-10", "text": "Chuyển nhà"},
                                    {"date": "2026-06-01", "text": "Việc A", "tags": ["x"]}]})
    early, late = r["journal"]
    # trước Lập Xuân và trước Tết 1995: vẫn là năm Giáp Tuất / âm lịch 1994
    assert early["bat_tu"]["liunian"].startswith("甲戌") and early["tu_vi"]["lunar_year"].startswith("1994")
    assert early["bat_tu"]["dayun"] == "chưa vào đại vận đầu"
    h = r["tu_vi"]["horoscope"]
    assert late["tu_vi"]["tieu_han"] == h["tieu_han"]["palace_vi"]
    assert late["bat_tu"]["dayun"].startswith("Giáp Thân") and late["bat_tu"]["liunian"].startswith("丙午")


def test_journal_sorted_and_validated():
    r = S.run({**BASE, "journal": [{"date": "2020-01-01", "text": "b"}, {"date": "2010-01-01", "text": "a"}]})
    assert [j["text"] for j in r["journal"]] == ["a", "b"]
    bad = S.run({**BASE, "journal": [{"date": "2020", "text": "x"}]})
    assert not bad["ok"] and bad["error"]["code"] == "JOURNAL_DATE_INVALID" and bad["ask_user"]


def test_lunar_input_converted_for_bat_tu():
    # 21/4 âm Canh Ngọ = 15/5/1990 dương
    r = S.run({**BASE, "calendar_type": "lunar", "birth_time": "1990-04-21 14:30"})
    assert r["ok"] and r["bat_tu"]["normalized_input"]["birth_time"] == "1990-05-15 14:30"
    assert r["bat_tu"]["pillars"] == S.run(BASE)["bat_tu"]["pillars"]
    assert any("đổi sang dương lịch" in w for w in r["warnings"])


def test_fail_closed_asks_user():
    assert S.run({**BASE, "gender": ""})["error"]["code"] == "MISSING_GENDER"
    late = S.run({**BASE, "birth_time": "1990-05-15 23:10"})
    assert late["error"]["code"] == "LATE_ZI_RULE_REQUIRED" and late["ask_user"]
    old = S.run({k: v for k, v in BASE.items() if k != "utc_offset"} | {"birth_time": "1970-05-15 10:00"})
    assert old["error"]["code"] == "UTC_OFFSET_REQUIRED"


def test_cards_are_verbatim_from_knowledge():
    import yaml
    doc = yaml.safe_load(S.CARDS.read_text(encoding="utf-8"))
    by_id = {c["id"]: c for c in doc["cards"]}
    r = S.run(BASE)
    ids = [c["id"] for c in r["cards"]]
    assert {"tv_tu_vi", "tv_thien_tuong", "tv_hoa_ky", "bt_that_sat", "bt_nguyet_lenh"} <= set(ids)
    assert len(ids) == len(set(ids))
    for c in r["cards"]:
        assert c["quote"] == by_id[c["id"]]["quote"] and c["vi"] == by_id[c["id"]]["vi"]


def test_markdown_sections_and_no_forbidden_words():
    md = S.render_md(S.run({**BASE, "journal": [{"date": "2015-09-01", "text": "Đổi việc"}]}))
    for h in ("## 1.", "## 2. Tử Vi", "## 3. Bát Tự", "## 4. Dòng thời gian", "## 5. Lời sách",
              "## 6. Nhật ký", "## 7. Lưu ý"):
        assert h in md
    assert "Hóa Lộc" in md and "chưa được người hiệu đính" in md
    for bad in ("chắc chắn", "định mệnh", "không tránh được"):
        assert bad not in md.lower()


def test_markdown_is_plain_vietnamese_json_keeps_codes():
    """Sổ Markdown viết cho người đọc: không in mã máy, can chi đọc tiếng Việt kèm chữ Hán, ngày dd/mm/yyyy.
    Mã (ruleset, state, mã cảnh báo) vẫn nguyên trong JSON."""
    import re
    code = re.compile(r"\b[A-Z][A-Z0-9]*_[A-Z0-9_]+\b|\bUNRESOLVED\b|\bREVIEW\b")
    cases = [BASE, {**BASE, "calendar_type": "lunar", "birth_time": "1990-04-21 14:30"},
             {**BASE, "birth_time": "1990-05-15 23:10", "late_zi_rule": "next_day"},
             {**BASE, "strength_state": "WEAK"}, {**BASE, "birth_time": "1985-11-03 06:15", "gender": "nữ"},
             {**BASE, "journal": [{"date": "2015-09-01", "text": "Đổi việc"}]}]
    for inp in cases:
        r = S.run(inp)
        md = S.render_md(r)
        assert not code.findall(md), code.findall(md)
        assert "quy ước `" not in md  # mọi mã engine đang phát ra đều đã có lời thường
        js = json.dumps(r, ensure_ascii=False)
        assert "VN_AMLICH_UTC7_V1" in js and "TRADITIONAL_RULE" in js and "KHK_LICH_TIET_KHI_JPL_V1" in js
        assert any(re.match(r"\[Tử Vi\] [A-Z_]+: ", w) for w in r["warnings"])  # mã cảnh báo còn trong JSON
    r = S.run({**BASE, "query_year": 2026})
    md = S.render_md(r)
    assert "14:30 ngày 15/05/1990" in md and "âm lịch tính theo giờ Việt Nam" in md and "Lập Xuân (立春)" in md
    assert "Nhật chủ (chữ đại diện cho người xem): Canh 庚" in md and "Bính Ngọ 丙午" in md and "Giáp Thân 甲申" in md
    assert "KHK không tự định" in md and "không phải lời đoán cho lá số này" in md
    assert "| 31/07/1997 | 7,2 | Nhâm Ngọ 壬午 |" in md
    late = S.render_md(S.run({**BASE, "birth_time": "1990-05-15 23:10", "late_zi_rule": "same_day"}))
    assert "sinh từ 23 giờ thì giữ ngày cũ" in late
    weak = S.render_md(S.run({**BASE, "strength_state": "WEAK"}))
    assert "đã khai là nhược" in weak and "喜幫喜助" in weak
    # Mã chưa có lời thường thì giữ nguyên mã, không lặng lẽ bỏ.
    assert S._plain(S.MONTH_STATE_VI, "NEW_STATE") == "quy ước `NEW_STATE`"
    # Sổ lỗi: lời trước, mã lỗi sau.
    err = S.render_md(S.run({**BASE, "gender": ""}))
    assert err.startswith("# Chưa lập được sổ") and "(mã lỗi `MISSING_GENDER`)" in err


def test_cli_and_example_profile():
    cli = SCRIPTS / "so_van_menh.py"
    example = SCRIPTS.parent / "examples" / "profile.example.json"
    ok = subprocess.run([sys.executable, "-B", str(cli), "--input", str(example)], text=True, capture_output=True)
    assert ok.returncode == 0 and "# Sổ vận mệnh" in ok.stdout
    js = subprocess.run([sys.executable, "-B", str(cli), "--input", "-", "--format", "json"], text=True,
                        capture_output=True, input=json.dumps({"birth_time": "1990-05-15 14:30"}))
    assert js.returncode == 2 and json.loads(js.stdout)["ask_user"]
