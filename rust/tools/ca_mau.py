"""Bộ ca mẫu (đầu vào) cho từng môn, sinh tất định từ một hạt giống.

Mỗi hàm trả danh sách đầu vào: dict (được ghi thành JSON một dòng) hoặc str (ghi nguyên văn,
dùng cho JSON hỏng). Đầu ra mong đợi không lưu trong repo: golden.py chạy bản Python để lấy.
"""
from __future__ import annotations

import csv
import random
from datetime import datetime, timedelta
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
HAT_GIONG = 20261219


def _ngau_nhien_gio(rng: random.Random, dau: datetime, cuoi: datetime) -> datetime:
    phut = int((cuoi - dau).total_seconds() // 60)
    return dau + timedelta(minutes=rng.randrange(phut))


def _fmt(t: datetime) -> str:
    return t.strftime("%Y-%m-%d %H:%M")


def lich() -> list[dict | str]:
    rng = random.Random(HAT_GIONG)
    ca: list[dict | str] = []
    dau, cuoi = datetime(1900, 2, 21), datetime(2101, 11, 29)
    lech_sau_1976 = [None, 7, 7.0, 8, "7", 7.5, -5, 0, 14, 5.75, -12]
    lech_truoc_1976 = [7, 8, None, 7.0]
    quy_tac = [None, "next_day", "same_day", "sai"]

    for _ in range(1500):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        if rng.random() < 0.1:
            t = t.replace(hour=23)
        lech = rng.choice(lech_truoc_1976 if t.year < 1976 else lech_sau_1976)
        r: dict = {"action": "pillars", "birth_time": _fmt(t)}
        if lech is not None:
            r["utc_offset"] = lech
        if t.hour == 23 or rng.random() < 0.05:
            q = rng.choice(quy_tac)
            if q is not None:
                r["late_zi_rule"] = q
        ca.append(r)

    # Sát giờ giao tiết: phút trước, đúng phút, phút sau (giờ địa phương UTC+7).
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        bang = [datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ") for d in csv.DictReader(f)]
    for utc in rng.sample(bang[3:-3], 400):
        dia_phuong = (utc + timedelta(hours=7)).replace(second=0)
        for d in (-1, 0, 1):
            t = dia_phuong + timedelta(minutes=d)
            hanh_dong = rng.choice(["pillars", "dayun_jie"])
            r = {"action": hanh_dong, "birth_time": _fmt(t), "utc_offset": 7}
            if hanh_dong == "dayun_jie":
                r["sex"] = rng.choice(["male", "female"])
            elif t.hour == 23:
                r["late_zi_rule"] = "same_day"
            ca.append(r)

    gioi = ["male", "female", "MALE", "Female", "nam", None, 1, "x"]
    for _ in range(800):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        lech = rng.choice(lech_truoc_1976 if t.year < 1976 else lech_sau_1976)
        r = {"action": "dayun_jie", "birth_time": _fmt(t)}
        g = rng.choice(gioi + ["__thieu__"])
        if g != "__thieu__":
            r["sex"] = g
        if lech is not None:
            r["utc_offset"] = lech
        ca.append(r)

    for nam in list(range(1898, 2104)) + ["2026", 2026.5, True, None, "abc", " 2026 ", "1_999"]:
        for lech in (None, 8, 5.5):
            ca.append({"action": "terms", "year": nam, **({} if lech is None else {"utc_offset": lech})})
    ca += [{"action": "terms"}, {"action": "terms", "year": 2026, "utc_offset": 30},
           {"action": "terms", "year": 2026, "utc_offset": -23.5}]

    # Ranh giới bảng và đầu vào sai.
    for bt, lech in [("1900-02-20 06:59", 7), ("1900-02-20 07:00", 7), ("2101-12-01 07:00", 7),
                     ("2101-12-01 07:01", 7), ("1975-12-31 23:59", None), ("1976-01-01 00:00", None),
                     ("1990-05-15 14:30", 14.01), ("1990-05-15 14:30", -12.01), ("1990-05-15 14:30", "abc"),
                     ("1990-05-15 14:30", [7]), ("1990-05-15 14:30", True), ("1990-05-15 14:30", "1_0"),
                     ("1990-05-15 14:30", " 8 "), ("1990-05-15 14:30", "inf"), ("1990-05-15 14:30", "nan")]:
        r = {"action": "pillars", "birth_time": bt}
        if lech is not None:
            r["utc_offset"] = lech
        ca.append(r)
    for bt in ["1990-5-5 9:5", "1990-05-15  14:30", "1990-05- 5 14:30", "1990-02-30 14:30",
               "1990-05-15 14:305", " 1990-05-15 14:30", "1990-05-15 24:00", "90-05-15 14:30",
               "1990-05-15T14:30", "1990/05/15 14:30", "", "1990-05-15 14:30:00", "2000-02-29 12:00",
               "1900-02-29 12:00", "1990-12-31 23:59", "1990-01-01 00:00", "1990-05-15\t14:30"]:
        ca.append({"action": "pillars", "birth_time": bt, "utc_offset": 7, "late_zi_rule": "next_day"})
    ca += [{"action": "pillars"}, {"action": "pillars", "birth_time": None}, {"action": "pillars", "birth_time": 1990},
           {}, {"action": "xyz"}, {"action": None}, {"action": "xyz", "utc_offset": "abc"},
           {"action": "dayun_jie", "birth_time": "1990-05-15 14:30"},
           "{", "null", "[]", "1", '{"action": "pillars", "birth_time": "1990-05-15 14:30", "utc_offset": NaN}']
    return ca


def bat_tu() -> list[dict | str]:
    rng = random.Random(HAT_GIONG)
    ca: list[dict | str] = []
    dau, cuoi = datetime(1900, 2, 21), datetime(2101, 11, 29)
    gioi = ["nam", "nữ", "male", "female", "m", "f", "M", "F", "Nam", "NỮ", "nu", " nam ", "Female", "\tnữ\n"]
    lech_sau_1976 = [None, 7, 7.0, 8, "7", 7.5, -5, 0, 14, 5.75, 5.45, -12, 7.123456, "8.5", True]
    lech_truoc_1976 = [7, 8, 7.0, 8.0, "8", 6.5, 9]
    quy_tac = ["next_day", "same_day"]
    cuong = ["STRONG", "WEAK", "EXTREME_STRONG", "EXTREME_WEAK"]
    token = (list("甲乙丙丁戊己庚辛壬癸子丑寅卯辰巳午未申酉戌亥")
             + ["WOOD", "FIRE", "EARTH", "METAL", "WATER", "比肩", "劫財", "食神", "傷官", "偏財", "正財",
                "七殺", "正官", "偏印", "正印", "丙午", "甲申", "庚辰", "x"])

    def hy_ky() -> dict:
        h: dict = {"profile_id": rng.choice(["USER_TEACHER_A", "P1", 7, True, ["a"], {"k": 1}])}
        for k in ("favorable_tokens", "unfavorable_tokens"):
            r = rng.random()
            if r < 0.7:
                h[k] = rng.sample(token, rng.randrange(0, 5))
            elif r < 0.8:
                h[k] = "".join(rng.sample(token[:22], 2))
            elif r < 0.85:
                h[k] = {t: 1 for t in rng.sample(token, 2)}
            elif r < 0.9:
                h[k] = [1, None, ["甲"]]
        return h

    for _ in range(1500):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        if rng.random() < 0.1:
            t = t.replace(hour=23)
        r: dict = {"birth_time": _fmt(t)}
        r["sex" if rng.random() < 0.7 else "gender"] = rng.choice(gioi)
        lech = rng.choice(lech_truoc_1976 if t.year < 1976 else lech_sau_1976)
        if lech is not None:
            r["utc_offset"] = lech
        if t.hour == 23:
            r["late_zi_rule"] = rng.choice(quy_tac)
        if rng.random() < 0.7:
            r["query_year"] = rng.randrange(1900, 2101)
        if rng.random() < 0.3:
            r["strength_state"] = rng.choice(cuong)
        if rng.random() < 0.3:
            r["natal_xiji"] = hy_ky()
        if rng.random() < 0.1:
            r["calendar_type"] = "solar"
        ca.append(r)

    # Sát giờ giao tiết (cảnh báo BORN_NEAR_JIE ở ngưỡng 2 giờ, trụ tháng, trụ năm ở Lập Xuân).
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        bang = [(int(d["longitude_deg"]), datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ")) for d in csv.DictReader(f)]
    tiet = [u for kd, u in bang[3:-3] if (kd - 315) % 30 == 0]
    for utc in rng.sample(tiet, 250):
        dia_phuong = (utc + timedelta(hours=7)).replace(second=0)
        for d in rng.sample([-121, -120, -119, -1, 0, 1, 119, 120, 121], 4):
            t = dia_phuong + timedelta(minutes=d)
            r = {"birth_time": _fmt(t), "sex": rng.choice(["nam", "nữ"]), "utc_offset": 7,
                 "query_year": rng.randrange(1900, 2101)}
            if t.hour == 23:
                r["late_zi_rule"] = rng.choice(quy_tac)
            ca.append(r)

    goc = {"birth_time": "1990-05-15 14:30", "sex": "nam"}
    ca.append({"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026})
    # Từng trường một, giá trị đúng lẫn sai.
    for v in [1899, 1900, 2100, 2101, "2026", 2026.5, True, False, 0, "abc", None, -5, 1e40, "1" * 50, "1_999",
              " 2026 ", "2026.0", [2026], {"a": 1}, "1__999", "+2026", 1900.9, 2100.99]:
        ca.append({**goc, "query_year": v})
    for v in cuong + ["AUTO", "", "strong", 1, True, None, [], ["WEAK"], {}, {"a": 1}, 0.5]:
        ca.append({**goc, "strength_state": v})
        ca.append({**goc, "strength_state": v, "query_year": 2030})
    for v in ["solar", "lunar", None, 1, "", "SOLAR", ["solar"]]:
        ca.append({**goc, "calendar_type": v})
        ca.append({"calendar_type": v})
    for v in [None, "", 0, False, 1990, [], ["1990-05-15 14:30"], {}, "15/05/1990", "1990-02-30 10:00",
              "1990-5-5 9:5", " 1990-05-15 14:30", "1990-05-15 14:30 ", "1990-05-15T14:30", "1990-05-15  14:30",
              "1990-05-15 24:00", "0000-01-01 00:00", "1990-05-15\t14:30"]:
        ca.append({**goc, "birth_time": v})
        ca.append({"birth_time": v})
    for k in ("sex", "gender"):
        for v in gioi + [None, "", "x", 1, True, ["nam"], "nư", "nũ", "MALE", "\x1cnam\x1f", "\u00a0f"]:
            ca.append({"birth_time": "1990-05-15 14:30", k: v})
    ca.append({"birth_time": "1990-05-15 14:30", "sex": None, "gender": "nam"})
    ca.append({"birth_time": "1990-05-15 14:30", "sex": "x", "gender": "nam"})
    for v in [None, 7, "abc", [7], True, "1_0", " 8 ", "inf", "nan", "-inf", 14.01, -12.01, 14, -12, 0, 5.45, {},
              "", "7,5"]:
        ca.append({**goc, "utc_offset": v})
        ca.append({**goc, "utc_offset": v, "birth_time": "1970-05-15 14:30"})
        ca.append({**goc, "utc_offset": v, "birth_time": "1990-05-15 23:59", "late_zi_rule": "same_day"})
    for v in [None, "next_day", "same_day", "x", 1, ["next_day"], ""]:
        for bt in ("1990-05-15 23:00", "1990-05-15 22:59", "2000-12-31 23:59"):
            r = {**goc, "birth_time": bt}
            if v is not None:
                r["late_zi_rule"] = v
            ca.append(r)
    for v in [None, {}, {"profile_id": ""}, {"profile_id": 0}, {"profile_id": None}, {"profile_id": []},
              {"profile_id": "A"}, {"profile_id": "A", "favorable_tokens": None}, {"profile_id": "A", "favorable_tokens": 5},
              {"profile_id": "A", "favorable_tokens": [], "unfavorable_tokens": []},
              {"profile_id": "A", "favorable_tokens": [1]}, {"profile_id": "A", "favorable_tokens": "丙午"},
              {"profile_id": "A", "favorable_tokens": ["FIRE"], "unfavorable_tokens": ["丙"]},
              {"profile_id": "A", "unfavorable_tokens": ["WATER", "甲申"]}, "A", ["A"], 1, True]:
        for qy in (None, 2026, 1990, 1991):
            r = {**goc, "natal_xiji": v}
            if qy is not None:
                r["query_year"] = qy
            ca.append(r)
    # Ranh giới bảng và tràn ngày giờ của Python.
    for bt, lech, q in [("1900-02-20 06:59", 7, None), ("1900-02-20 07:00", 7, None), ("1900-02-20 07:00", 7, 1900),
                        ("1900-03-01 00:00", 0, 2100), ("2101-12-01 07:00", 7, None), ("2101-12-01 07:01", 7, None),
                        ("2101-11-30 12:00", 7, 2100), ("1975-12-31 23:59", None, None), ("1976-01-01 00:00", None, 1976),
                        ("0001-01-01 00:00", 7, None), ("0001-01-01 05:00", 7, None), ("0001-01-01 00:00", -5, None),
                        ("9999-12-31 22:00", -12, None), ("9999-12-31 10:00", -12, None), ("9999-12-31 23:30", -12, None),
                        ("9999-12-31 23:30", None, None), ("2000-02-29 12:00", None, 2000)]:
        r = {**goc, "birth_time": bt, "late_zi_rule": "next_day"}
        if lech is not None:
            r["utc_offset"] = lech
        if q is not None:
            r["query_year"] = q
        ca.append(r)
    ca += [{}, "{", "null", "[]", "1", '"x"',
           '{"birth_time": "1990-05-15 14:30", "sex": "nam", "utc_offset": NaN}']
    return ca


CA_MAU = {"lich": lich, "bat-tu": bat_tu}
