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


def am_lich() -> list[dict | str]:
    """Mọi ngày dương 1900-2100 (s2l hoặc s2l_pre1968), và đổi ngược âm sang dương cho từng tháng."""
    from datetime import date
    ca: list[dict | str] = []
    d = date(1899, 12, 25)
    while d <= date(2101, 1, 5):
        op = "s2l" if d.year >= 1968 else "s2l_pre1968"
        ca.append({"op": op, "d": d.day, "m": d.month, "y": d.year})
        if d.year < 1968 and d.day == 1:
            ca.append({"op": "s2l", "d": d.day, "m": d.month, "y": d.year})
        d += timedelta(days=1)
    for y in range(1966, 2103):
        for m in range(1, 13):
            for day in (1, 15, 29, 30, 31, 0):
                for leap in (False, True):
                    ca.append({"op": "l2s", "d": day, "m": m, "y": y, "leap": leap})
        ca.append({"op": "l2s", "d": 1, "m": 13, "y": y})
    rng = random.Random(HAT_GIONG)
    for _ in range(500):
        ca.append({"op": "add", "d": rng.randint(1, 28), "m": rng.randint(1, 12), "y": rng.randint(1500, 2200),
                   "n": rng.randint(-100000, 100000)})
    return ca


CA_MAU = {"lich": lich, "am-lich": am_lich}
