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


def tam_thuc() -> list[dict | str]:
    """Kỳ Môn (hai phép xếp cục, ngưỡng đặt nhuận, quanh tiết và quanh Đông chí, Hạ chí), Thái Ất, Thất Chính."""
    rng = random.Random(HAT_GIONG)
    ca: list[dict | str] = []
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        bang = [(int(d["longitude_deg"]), datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ")) for d in csv.DictReader(f)]
    lech_km = [None, None, 7, 7.0, 8, 5.75, -5, 0, 14, -12, True, 7.5]
    ho_so = [None, "CHAOJIE", "CHAIBU"]
    nguong = [None, 8, 9, 10]

    def km(t: datetime, **them) -> dict:
        r: dict = {"system": "qimen", "time": _fmt(t)}
        for k, v in them.items():
            if v is not None:
                r[k] = v
        return r

    # Kỳ Môn: giờ ngẫu nhiên 1900-2101, đủ 12 giờ, cả 23:xx.
    dau, cuoi = datetime(1900, 2, 21), datetime(2101, 11, 29)
    for _ in range(800):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        if rng.random() < 0.1:
            t = t.replace(hour=23)
        lech = rng.choice(lech_km)
        if lech is None and t.year < 1976 and rng.random() < 0.8:
            lech = 7
        r = km(t, utc_offset=lech, profile=rng.choice(ho_so), zhirun_min_days=rng.choice(nguong))
        if t.hour == 23 or rng.random() < 0.05:
            q = rng.choice(["next_day", "same_day", "next_day", None, "sai"])
            if q is not None:
                r["late_zi_rule"] = q
        ca.append(r)

    # Quanh Mang Chủng, Đại Tuyết (đặt nhuận), Đông chí, Hạ chí (đổi âm dương độn): từng ngày, đủ ba ngưỡng, hai phép.
    moc = [(lon, u) for lon, u in bang if lon in (75, 255, 90, 270) and 1903 <= u.year <= 2100]
    for lon, u in rng.sample(moc, 70):
        tam = (u + timedelta(hours=7)).replace(second=0)
        for d in range(-16, 17, 2 if lon in (90, 270) else 1):
            t = (tam + timedelta(days=d)).replace(hour=rng.choice([0, 6, 11, 15, 22]), minute=rng.randrange(60))
            ca.append(km(t, utc_offset=7, profile=rng.choice(ho_so), zhirun_min_days=rng.choice(nguong)))
    # Sát giờ giao tiết: phút trước, đúng phút, phút sau; cả hai phép.
    for lon, u in rng.sample([x for x in bang if 1903 <= x[1].year <= 2100], 150):
        lech = rng.choice([7, 8, 0, -5, 5.75])
        tam = (u + timedelta(hours=lech)).replace(second=0)
        for d in (-1, 0, 1):
            t = tam + timedelta(minutes=d)
            r = km(t, utc_offset=lech, profile=rng.choice(["CHAOJIE", "CHAIBU"]))
            if t.hour == 23:
                r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
            ca.append(r)
    # Nửa đêm giờ Tý muộn quanh ngày phù đầu, đủ 60 giờ can chi.
    t = datetime(2026, 1, 1, 0, 10)
    for k in range(130):
        ca.append(km(t + timedelta(hours=2 * k), utc_offset=7, profile=rng.choice(ho_so),
                     late_zi_rule=rng.choice(["next_day", "same_day"])))
    # Ranh bảng và đầu vào sai.
    for tg, lech in [("1900-02-20 06:59", 7), ("1900-02-20 07:00", 7), ("1902-12-31 12:00", 7), ("1903-01-01 12:00", 7),
                     ("2101-12-01 07:00", 7), ("2101-12-01 07:01", 7), ("1975-12-31 23:59", None), ("1976-01-01 00:00", None),
                     ("1990-05-15 14:30", 14.01), ("1990-05-15 14:30", -12.01), ("1990-05-15 14:30", 15),
                     ("1990-05-15 14:30", "7"), ("1990-05-15 14:30", [7]), ("1990-05-15 14:30", False),
                     ("0001-01-01 05:00", 14), ("0001-01-01 05:00", 3), ("9999-12-31 23:00", -12), ("9999-12-31 20:00", 7),
                     ("1850-06-01 12:00", 7), ("2150-06-01 12:00", None), ("1960-01-01 12:00", "abc")]:
        for prof in (None, "CHAIBU"):
            ca.append(km(datetime(2000, 1, 1), profile=prof) | {"time": tg} | ({} if lech is None else {"utc_offset": lech}))
    for tg in ["2026-11-22 9:30", "2026-11-22  09:30", "2026-11-22T09:30", "2026/11/22 09:30", "", "2026-11-22",
               "2026-02-30 09:30", "2026-11-22 24:00", " 2026-11-22 09:30", 20261122, 0, None, True, False, [], {},
               ["2026-11-22 09:30"], {"a": 1}, 2026.5, "2026-11-22 23:30"]:
        ca.append({"system": "qimen", "time": tg})
    for k, v in [("profile", "chaojie"), ("profile", ""), ("profile", None), ("profile", 1), ("profile", ["CHAOJIE"]),
                 ("profile", {}), ("profile", True), ("zhirun_min_days", 7), ("zhirun_min_days", 11),
                 ("zhirun_min_days", 9.0), ("zhirun_min_days", "9"), ("zhirun_min_days", True), ("zhirun_min_days", None),
                 ("zhirun_min_days", -8), ("late_zi_rule", 1), ("utc_offset", None)]:
        ca.append({"system": "qimen", "time": "2026-11-22 09:30", k: v})
        ca.append({"system": "qimen", "time": "2026-06-05 23:10", "late_zi_rule": "next_day", k: v})

    # Thái Ất: mọi năm 1880-2120 (đủ 72 cục), năm ngẫu nhiên, tích niên khai thẳng.
    for y in range(1880, 2121):
        ca.append({"system": "taiyi", "year": y})
    for _ in range(250):
        ca.append({"system": "taiyi", "year": rng.randint(-1_936_556 - 50, 1_000_000)})
    for _ in range(100):
        ca.append({"system": "taiyi", "accumulated_years": rng.randint(-5, 3_000_000)})
    for y in [-1_936_557, -1_936_556, 0, -1, 724, 10**12, 2**53 + 1, 2**63 - 1, 2**63, 2**64 - 1_937_000,
              "2026", 2026.0, 2026.5, True, False, None, [2026], {"y": 1}, ""]:
        ca.append({"system": "taiyi", "year": y})
        ca.append({"system": "taiyi", "year": y, "accumulated_years": 1_938_583})
    for a in [0, -1, 1, 1_937_281, "1938583", 1938583.0, True, None, [1]]:
        ca.append({"system": "taiyi", "accumulated_years": a})
    ca.append({"system": "taiyi"})

    # Thất Chính: giờ ngẫu nhiên quanh bảng 1920-2080, hai quy ước 羅 計, nhiều kiểu múi giờ.
    dau, cuoi = datetime(1919, 12, 25), datetime(2081, 1, 6)
    ten_ho_so = [None, "TANG_SONG_MING", "QING_SHIXIAN", "", None]
    lech_tc = [None, None, 7, 7.0, 8, "7", " 8 ", 5.5, -3, 14, -12, 0, True, 9.75]
    for _ in range(1000):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        lech = rng.choice(lech_tc)
        if lech is None and t.year < 1976 and rng.random() < 0.8:
            lech = 7
        r = {"system": "qizheng", "time": _fmt(t)}
        p = rng.choice(ten_ho_so)
        if p is not None:
            r["luoji_profile"] = p
        if lech is not None:
            r["utc_offset"] = lech
        ca.append(r)
    for tg in ["1920-01-01 00:00", "1920-01-02 05:59", "1920-01-02 06:00", "1920-01-02 07:00", "1920-01-02 13:00",
               "1920-01-03 12:00", "2080-12-29 12:00", "2080-12-29 17:59", "2080-12-29 18:00", "2080-12-30 00:00",
               "2080-12-31 23:00", "1900-06-01 12:00", "2100-06-01 12:00", "2101-01-01 00:00", "0001-01-01 03:00",
               "9999-12-31 22:00"]:
        for lech in (7, 0, -11.5):
            ca.append({"system": "qizheng", "time": tg, "utc_offset": lech})
    for lech in ["abc", "nan", "inf", "-inf", "1_0", "", [7], {"h": 7}, 23.9, 24, -24, 23.99999999999, 1e10, 2.4e10,
                 -2.4e10, 1e300, False, "7.5", "+7", "0x7"]:
        ca.append({"system": "qizheng", "time": "2026-11-22 09:30", "utc_offset": lech})
    for p in ["TANG_SONG_MING ", "tang_song_ming", 1, 0, True, False, [], {}, ["QING_SHIXIAN"], {"a": 1}, None]:
        ca.append({"system": "qizheng", "time": "2026-11-22 09:30", "luoji_profile": p})
    for tg in ["", None, 0, "2026-11-22", "1970-01-01 00:00", "2026-11-22 09:30:00", 20261122, ["x"], True]:
        ca.append({"system": "qizheng", "time": tg})
    ca.append({"system": "qizheng", "time": "1970-06-01 12:00", "luoji_profile": "QING_SHIXIAN"})

    # Chung: thiếu hoặc sai system, JSON hỏng, gốc không phải object.
    ca += [{}, {"system": None}, {"system": "QIMEN"}, {"system": "x"}, {"system": 1}, {"system": ["qimen"]},
           {"system": {"a": 1}}, {"time": "2026-11-22 09:30"}, "{", "", "null", "[]", "1", '"qimen"', "[1, 2]",
           '{"system": "taiyi", "year": NaN}', '{"system": "qizheng", "time": "2026-11-22 09:30", "utc_offset": Infinity}',
           '{"system": "taiyi", "year": 2026', '{"system": "taiyi", "year": 2026, "year": 1999}']
    return ca


CA_MAU = {"lich": lich, "am-lich": am_lich}
CA_MAU["tam-thuc"] = tam_thuc
