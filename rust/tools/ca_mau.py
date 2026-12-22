"""Bộ ca mẫu (đầu vào) cho từng môn, sinh tất định từ một hạt giống.

Mỗi hàm trả danh sách đầu vào: dict (được ghi thành JSON một dòng) hoặc str (ghi nguyên văn,
dùng cho JSON hỏng). Đầu ra mong đợi không lưu trong repo: golden.py chạy bản Python để lấy.
"""
from __future__ import annotations

import csv
import sys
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


# --- Lục Hào, Mai Hoa Dịch Số ------------------------------------------------------------------

_BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
_STEMS = "甲乙丙丁戊己庚辛壬癸"
_NGAY_60 = [_STEMS[i % 10] + _BRANCHES[i % 12] for i in range(60)]


def _gio_gieo(rng: random.Random, dau: datetime, cuoi: datetime) -> tuple[str, dict]:
    """Giờ gieo ngẫu nhiên kèm các trường múi giờ, quy tắc giờ Tý hợp lệ cho năm đó."""
    t = _ngau_nhien_gio(rng, dau, cuoi)
    if rng.random() < 0.08:
        t = t.replace(hour=23)
    thêm: dict = {}
    if t.year < 1976 or rng.random() < 0.1:
        thêm["utc_offset"] = rng.choice([7, 8, 7.0, 7.5, 0, -5, True] if t.year >= 1976 else [7, 8, 7.0, 6])
    if t.hour == 23 and rng.random() < 0.85:
        thêm["late_zi_rule"] = rng.choice(["next_day", "same_day"])
    return _fmt(t), thêm


def _moc_giao_tiet(rng: random.Random, n: int, dau_nam: int = 1900, cuoi_nam: int = 2101) -> list[datetime]:
    """Các mốc giờ địa phương (UTC+7) sát giờ giao tiết: phút trước, đúng phút, phút sau."""
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        bang = [datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ") for d in csv.DictReader(f)]
    bang = [u for u in bang if dau_nam <= u.year <= cuoi_nam]
    ra = []
    for utc in rng.sample(bang, n):
        dia_phuong = (utc + timedelta(hours=7)).replace(second=0)
        ra += [dia_phuong + timedelta(minutes=d) for d in (-1, 0, 1)]
    return ra


def luc_hao() -> list[dict | str]:
    rng = random.Random(HAT_GIONG)
    ca: list[dict | str] = []
    dung_than = ["父母", "兄弟", "官鬼", "妻財", "子孫", "世", "phụ mẫu", "Huynh Đệ", "QUAN QUỶ", "thê tài", "tử tôn",
                 "thế", " 妻財 ", "sai", "", None, 0, ["妻財"], "妻财", "Thê  tài"]
    loai_viec = ["PARENT", "ELDER", "DOCUMENT", "HOUSE", "VEHICLE", "CAREER", "OFFICIAL", "HUSBAND", "THIEF",
                 "SIBLING", "PEER", "WEALTH", "WIFE", "SERVANT", "PROPERTY_VALUE", "CHILD", "MEDICINE", "STUDENT",
                 "ANIMAL", "wealth", "Child", "x", "", None, 5, "WEALTH "]
    dau, cuoi = datetime(1900, 3, 1), datetime(2101, 10, 30)

    # Toàn bộ 4^6 tổ hợp hào 6/7/8/9, mỗi tổ hợp một giờ gieo và một lựa chọn dụng thần.
    for i in range(4096):
        hao = [(6, 7, 8, 9)[(i >> (2 * k)) & 3] for k in range(6)]
        gio, them = _gio_gieo(rng, dau, cuoi)
        r: dict = {"question": "Hỏi việc", "cast_time": gio, "lines": hao, **them}
        if rng.random() < 0.9:
            r["useful"] = rng.choice(dung_than[:13])
        elif rng.random() < 0.7:
            r["question_category"] = rng.choice(loai_viec)
        ca.append(r)

    # Mỗi quẻ 64 × dụng thần: đủ các nhánh lục thân lộ, phục thần, nhiều hào cùng lục thân.
    for i in range(64):
        hao = [(7, 8)[(i >> k) & 1] for k in range(6)]
        for u in ["父母", "兄弟", "官鬼", "妻財", "子孫", "世"]:
            gio, them = _gio_gieo(rng, datetime(1980, 1, 1), datetime(2100, 1, 1))
            ca.append({"question": "Q", "cast_time": gio, "lines": hao, "useful": u, **them})

    for u in dung_than:
        for loai in (None, "WEALTH"):
            r = {"question": "Hỏi", "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8]}
            if u is not None:
                r["useful"] = u
            if loai:
                r["question_category"] = loai
            ca.append(r)
    for loai in loai_viec:
        ca.append({"question": "Hỏi", "cast_time": "2026-11-22 09:30", "lines": [9, 8, 8, 7, 7, 6], "question_category": loai})
        ca.append({"question": "Hỏi", "cast_time": "2026-11-22 09:30", "lines": [9, 8, 8, 7, 7, 6], "question_category": loai,
                   "useful": "官鬼"})

    # Mọi cách viết giá trị hào.
    cach_viet = ["6", "7", "8", "9", "老陰", "少陽", "少陰", "老陽", "ㄨ", "x", "X", "⚊", "⚋", "○", "o", "O", " 7 ", "0", "1",
                 "", "abc", 7.0, 6.5, True, False, None, [7], {"a": 1}, "x ", "老陽 ", "Ｘ", "10", 10, -7, "７", "'7'"]
    for v in cach_viet:
        for vi_tri in range(6):
            hao = [7, 8, 9, 7, 6, 8]
            hao[vi_tri] = v
            ca.append({"question": "Hỏi", "cast_time": "2026-11-22 09:30", "lines": hao})
    for hao in [[], [7] * 5, [7] * 7, "789766", {"a": 1}, None, 6, True, "", ["7", "8", "9", "7", "6", "8"],
                ["老陽", "少陰", "少陽", "老陰", "○", "ㄨ"], ["⚊", "⚋", "⚊", "⚋", "o", "x"]]:
        ca.append({"question": "Hỏi", "cast_time": "2026-11-22 09:30", "lines": hao})
    ca.append({"question": "Hỏi", "cast_time": "2026-11-22 09:30"})

    # Câu hỏi.
    for q in ["", "  ", "\u3000", "\x1f", None, 0, False, 5, 1.5, [], ["a"], {}, {"a": 1}, "x" * 5, " việc  ", "Ca\u00a0y", True,
              ["it's"], 1e16, [1.0, None, True, "a'b"]]:
        ca.append({"question": q, "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8]})
    ca.append({"cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8]})

    # Thời điểm gieo: sát giờ giao tiết (nguyệt kiến đổi), 23:xx, ranh giới bảng, định dạng sai.
    for t in _moc_giao_tiet(rng, 250):
        r = {"question": "Hỏi", "cast_time": _fmt(t), "lines": [rng.choice((6, 7, 8, 9)) for _ in range(6)],
             "useful": rng.choice(["父母", "兄弟", "官鬼", "妻財", "子孫", "世"])}
        if t.year < 1976:
            r["utc_offset"] = 7
        if t.hour == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        ca.append(r)
    lech = [None, 7, 8, 7.0, 7.5, -5, 14, -12, 14.01, -12.01, 99, -99, 1000.5, "7", "abc", [7], {}, True, False, 0, 0.0,
            "inf", 1e-5, 3, 5.75, 6.999999999, -0.5]
    for gio in ["1899-12-31 12:00", "1900-02-20 06:59", "1900-02-20 07:00", "1900-03-01 12:00", "1975-12-31 23:59",
                "1976-01-01 00:00", "2000-01-01 23:00", "2026-11-22 23:30", "2101-11-30 12:00", "2101-12-01 07:00",
                "2101-12-01 07:01", "2102-01-01 00:00", "0001-01-01 00:00", "9999-12-31 23:59", "1976-06-15 12:00"]:
        for l in lech:
            r = {"question": "Hỏi", "cast_time": gio, "lines": [7, 8, 9, 7, 6, 8]}
            if l is not None:
                r["utc_offset"] = l
            ca.append(r)
    for quy_tac in [None, "next_day", "same_day", "sai", 1, "", ["next_day"]]:
        for gio in ["2026-11-22 22:59", "2026-11-22 23:00", "2026-11-22 23:59", "2026-11-23 00:00"]:
            r = {"question": "Hỏi", "cast_time": gio, "lines": [7, 8, 9, 7, 6, 8]}
            if quy_tac is not None:
                r["late_zi_rule"] = quy_tac
            ca.append(r)
    for gio in ["2026-11-22 09:30:00", "2026-11-22T09:30", "2026/11/22 09:30", "22/11/2026 09:30", "2026-11-22", "09:30", "",
                "abc", " 2026-11-22 09:30", "2026-02-30 09:30", "2026-11-22 24:00", "2026-11-22 9:5", "2026-1-2 3:4",
                None, 0, False, 20261122, 2026.5, [], ["2026-11-22 09:30"], {}, True, "2026-11-22 09:30\n"]:
        ca.append({"question": "Hỏi", "cast_time": gio, "lines": [7, 8, 9, 7, 6, 8]})

    # Nguyệt kiến và nhật thần tự khai.
    for _ in range(300):
        r = {"question": "Hỏi", "lines": [rng.choice((6, 7, 8, 9)) for _ in range(6)],
             "month_branch": rng.choice(_BRANCHES), "day_ganzhi": rng.choice(_NGAY_60)}
        if rng.random() < 0.8:
            r["useful"] = rng.choice(["父母", "兄弟", "官鬼", "妻財", "子孫", "世"])
        if rng.random() < 0.3:
            r["cast_time"] = "bad"
        ca.append(r)
    for mb in ["子", "亥", "", "子丑", "丑寅卯", "x", "None", None, 5, "甲", " 子", "子 ", "巳午未申酉戌亥子丑寅卯辰", True, ["子"]]:
        for dg in ["甲子", "乙卯", "癸亥", "甲丑", "", "abc", None, 12, "乙卯 ", "甲子甲子", True, "子甲"]:
            r = {"question": "Hỏi", "lines": [7, 8, 9, 7, 6, 8], "useful": "官鬼"}
            if mb is not None:
                r["month_branch"] = mb
            if dg is not None:
                r["day_ganzhi"] = dg
            ca.append(r)
    ca += [{"question": "Hỏi", "lines": [7, 8, 9, 7, 6, 8], "month_branch": "子"},
           {"question": "Hỏi", "lines": [7, 8, 9, 7, 6, 8], "day_ganzhi": "乙卯"},
           {"question": "Hỏi", "lines": [7, 8, 9, 7, 6, 8], "month_branch": "", "day_ganzhi": "乙卯"},
           {"question": "Hỏi", "lines": [7, 8, 9, 7, 6, 8], "month_branch": None, "day_ganzhi": "乙卯"},
           {"question": "Hỏi", "lines": [7, 8, 9, 7, 6, 8], "month_branch": "子", "day_ganzhi": None}]

    # Đầu vào không phải object, JSON hỏng.
    ca += ["{", "", "   ", "null", "[]", "1", '"x"', "true", "{}", '{"question": "Hỏi"}', "[1, 2]", '{"question":',
           '{"question": "Hỏi", "lines": [7,8,9,7,6,8], "cast_time": "2026-11-22 09:30", "useful": NaN}',
           '{"question": "Hỏi", "lines": [7,8,9,7,6,8], "cast_time": "2026-11-22 09:30", "utc_offset": Infinity}']
    return ca


def _ngay_nhuan() -> list[datetime]:
    """Một ngày dương trong mỗi tháng nhuận âm lịch 1968-2100 (quét 5 ngày một lần, đủ bắt mọi tháng nhuận)."""
    sys.path.insert(0, str(REPO / "skills/khk-tu-vi/scripts"))
    import vn_lunar  # noqa: PLC0415

    ra: list[datetime] = []
    d = datetime(1968, 1, 1)
    while d.year <= 2100:
        if vn_lunar.solar_to_lunar(d.day, d.month, d.year).is_leap:
            ra.append(d)
        d += timedelta(days=3)
    return ra


def mai_hoa() -> list[dict | str]:
    rng = random.Random(HAT_GIONG)
    ca: list[dict | str] = []
    dau, cuoi = datetime(1968, 1, 1), datetime(2100, 12, 31, 23, 59)
    nhuan = _ngay_nhuan()

    # Khởi quẻ theo thời gian: ngày ngẫu nhiên khắp 1968-2100, đủ 24 giờ, kể cả 23:xx.
    for _ in range(1600):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        if rng.random() < 0.1:
            t = t.replace(hour=23)
        r: dict = {"question": "Hỏi việc", "method": "time", "cast_time": _fmt(t)}
        if t.hour == 23 and rng.random() < 0.85:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        if rng.random() < 0.1:
            r["utc_offset"] = rng.choice([7, 8, 7.0, 7.5, 0, -5, True])
        if rng.random() < 0.05:
            r["leap_month_number"] = rng.choice([1, 4, 12, "5", 0, 13, -1, 3.9, True, "0"])
        ca.append(r)

    # Tháng nhuận: không khai, khai số tháng đủ kiểu.
    cach_khai = [None, 1, 4, 5, 12, "4", " 5 ", 0, "0", -3, 99, 3.9, True, False, "abc", "", "4.5", [], {}, [4], "1_2"]
    for t in nhuan:
        t = t.replace(hour=rng.randrange(24), minute=rng.randrange(60))
        r = {"question": "Hỏi", "method": "time", "cast_time": _fmt(t)}
        if t.hour == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        k = rng.choice(cach_khai)
        if k is not None:
            r["leap_month_number"] = k
        ca.append(r)
    for k in cach_khai:
        for gio in ["2026-11-22 09:30", "2023-03-30 12:00", "2025-08-01 12:00"]:
            r = {"question": "Hỏi", "method": "time", "cast_time": gio}
            if k is not None:
                r["leap_month_number"] = k
            ca.append(r)

    # Sát giờ giao tiết (mùa và nguyệt kiến đổi), trong khoảng âm lịch hỗ trợ.
    for t in _moc_giao_tiet(rng, 200, 1968, 2100):
        r = {"question": "Hỏi", "method": rng.choice(["time", "numbers"]), "cast_time": _fmt(t)}
        if r["method"] == "numbers":
            r["numbers"] = [rng.randint(1, 100)]
        if t.hour == 23:
            r["late_zi_rule"] = "next_day"
        ca.append(r)

    # Đủ 64 quẻ qua số quẻ: ghép hai số, ghép với giờ.
    for a in range(1, 9):
        for b in range(1, 13):
            ca.append({"question": "Hỏi", "method": "numbers", "numbers": [a, b]})
    for _ in range(300):
        r = {"question": "Hỏi", "method": "numbers",
             "numbers": [rng.choice([rng.randint(1, 50), rng.randint(1, 10**6), 10**15])
                         for _ in range(rng.choice([1, 2]))]}
        if rng.random() < 0.7:
            r["cast_time"] = _fmt(_ngau_nhien_gio(rng, dau, cuoi))
        ca.append(r)
    for nums in [[], [1, 2, 3], [0], [-1], [1, 0], [1.5], [3.0], ["3"], [True], [False], [True, True], [None], "3", 3, None,
                  {"a": 1}, [1, [2]], [8, 8], [16, 16], [6, 6], [7, 7], [2**62], [2**63 - 1]]:
        for cast in (None, "2026-11-22 09:30", "2026-11-22 23:30"):
            r = {"question": "Hỏi", "method": "numbers", "numbers": nums}
            if cast:
                r["cast_time"] = cast
                if cast.endswith("23:30"):
                    r["late_zi_rule"] = "same_day"
            ca.append(r)
    ca.append({"question": "Hỏi", "method": "numbers"})

    # Âm lịch tự khai.
    for _ in range(400):
        r = {"question": "Hỏi", "method": "time",
             "lunar_declared": {"year_branch": rng.choice(_BRANCHES), "month": rng.randint(1, 12),
                                "day": rng.randint(1, 30), "hour_branch": rng.choice(_BRANCHES)}}
        if rng.random() < 0.2:
            r["cast_time"] = _fmt(_ngau_nhien_gio(rng, dau, cuoi))
        ca.append(r)
    for d in [{}, None, "abc", [], [1], 5, True, 0, "", {"year_branch": "子"}, {"year_branch": "子", "month": 1, "day": 1},
              {"year_branch": "子", "month": 0, "day": 1, "hour_branch": "子"},
              {"year_branch": "子", "month": 13, "day": 1, "hour_branch": "子"},
              {"year_branch": "子", "month": 1, "day": 31, "hour_branch": "子"},
              {"year_branch": "子", "month": 1, "day": 0, "hour_branch": "子"},
              {"year_branch": "x", "month": 1, "day": 1, "hour_branch": "子"},
              {"year_branch": "子", "month": 1, "day": 1, "hour_branch": "x"},
              {"year_branch": "", "month": 1, "day": 1, "hour_branch": ""},
              {"year_branch": "子丑", "month": 1, "day": 1, "hour_branch": "丑寅"},
              {"year_branch": "亥子", "month": 1, "day": 1, "hour_branch": "子"},
              {"year_branch": "子", "month": "3", "day": "4", "hour_branch": "午"},
              {"year_branch": "子", "month": 3.9, "day": 4.1, "hour_branch": "午"},
              {"year_branch": "子", "month": True, "day": True, "hour_branch": "午"},
              {"year_branch": "子", "month": None, "day": 1, "hour_branch": "午"},
              {"year_branch": "子", "month": "x", "day": 1, "hour_branch": "午"},
              {"year_branch": 1, "month": 1, "day": 1, "hour_branch": "午"},
              {"year_branch": "亥", "month": 12, "day": 30, "hour_branch": "亥"}]:
        r = {"question": "Hỏi", "method": "time", "lunar_declared": d}
        ca.append(r)
        ca.append({**r, "cast_time": "2026-11-22 09:30"})
        ca.append({**r, "method": "numbers", "numbers": [3, 4]})
    ca.append({"question": "Hỏi", "method": "time", "lunar_declared": {"year_branch": "子", "month": 1, "day": 1,
                                                                        "hour_branch": "子"}, "cast_time": "bad"})

    # Biên giới, định dạng sai, thiếu trường.
    lech = [None, 7, 8, 7.0, 7.5, -5, 14, -12, 14.01, 99, "7", "abc", [7], True, 0]
    for gio in ["1899-12-31 12:00", "1900-03-01 12:00", "1967-12-31 12:00", "1968-01-01 00:00", "1968-01-01 06:59",
                "1975-12-31 23:59", "1976-01-01 00:00", "2100-12-31 12:00", "2100-12-31 23:30", "2101-01-01 12:00",
                "2101-12-01 07:01", "2102-01-01 00:00", "0001-01-01 00:00", "9999-12-31 23:59"]:
        for l in lech:
            for method in ("time", "numbers"):
                r = {"question": "Hỏi", "method": method, "cast_time": gio}
                if method == "numbers":
                    r["numbers"] = [5]
                if l is not None:
                    r["utc_offset"] = l
                if gio.endswith("23:30") or gio.endswith("23:59"):
                    r["late_zi_rule"] = "next_day"
                ca.append(r)
    for gio in ["2026-11-22 09:30:00", "2026-11-22T09:30", "2026/11/22 09:30", "2026-11-22", "", "abc", None, 0, False, 20261122,
                [], {}, True, "2026-02-30 09:30", "2026-11-22 24:00", "2026-11-22 9:5", " 2026-11-22 09:30"]:
        for method in ("time", "numbers"):
            r = {"question": "Hỏi", "method": method, "cast_time": gio}
            if method == "numbers":
                r["numbers"] = [3]
            ca.append(r)
    for q in ["", "  ", None, 0, 5, [], ["a"], {}, True, "việc"]:
        ca.append({"question": q, "method": "time", "cast_time": "2026-11-22 09:30"})
    for m in [None, "", "Time", "TIME", "numbers ", "x", 0, [], ["time"], True, "time"]:
        r = {"question": "Hỏi", "cast_time": "2026-11-22 09:30"}
        if m is not None:
            r["method"] = m
        ca.append(r)
    ca.append({"method": "time", "cast_time": "2026-11-22 09:30"})
    ca.append({"question": "Hỏi", "method": "time"})
    for quy_tac in [None, "next_day", "same_day", "sai", 1, ""]:
        for gio in ["2026-11-22 22:59", "2026-11-22 23:00", "2026-11-22 23:59", "2024-02-29 23:30", "2100-12-30 23:30"]:
            r = {"question": "Hỏi", "method": "time", "cast_time": gio}
            if quy_tac is not None:
                r["late_zi_rule"] = quy_tac
            ca.append(r)
    ca += ["{", "", "null", "[]", "1", '"x"', "{}", '{"question": "Hỏi"}', '{"question":',
           '{"question": "Hỏi", "method": "time", "cast_time": "2026-11-22 09:30", "utc_offset": NaN}']
    return ca


CA_MAU["luc-hao"] = luc_hao
CA_MAU["mai-hoa"] = mai_hoa
# Bản chữ (`--format text`) dùng lại đúng bộ ca của bản JSON.
CA_MAU["luc-hao-text"] = luc_hao
CA_MAU["mai-hoa-text"] = mai_hoa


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


CA_MAU["bat-tu"] = bat_tu


def tu_vi() -> list[dict | str]:
    """Tử Vi: ngày dương 1968-2100 và ngoài phạm vi, ngày âm (có tháng nhuận), đủ 12 giờ, mọi tùy chọn."""
    import sys
    sys.path.insert(0, str(REPO / "skills/khk-tu-vi/scripts"))
    import vn_lunar  # noqa: E402  (chỉ để tìm các tháng nhuận có thật)

    rng = random.Random(HAT_GIONG + 7)
    ca: list[dict | str] = []
    gioi = ["nam", "nữ", "male", "female", "M", "F", " Nam ", "NỮ", "nu", "Female"]
    lech = [None, None, None, 7, 7.0, "7", 8, 5.5, -5, 0, 14, -12, 9.75]
    nam_xem = [None, None, 2026, 2000, 2050, 1990, 2100, 2200]

    def tuy_chon(r: dict) -> dict:
        if rng.random() < 0.35:
            r["secondary_aux_profiles"] = True
        elif rng.random() < 0.1:
            r["secondary_aux_profiles"] = False
        if rng.random() < 0.35:
            r["vn_stars"] = True
        elif rng.random() < 0.1:
            r["vn_stars"] = False
        if rng.random() < 0.08:
            r["birth_time_uncertainty_minutes"] = rng.choice([0, 15, 30, "20", 1.9, True, None, ""])
        o = rng.choice(lech)
        if o is not None:
            r["utc_offset"] = o
        return r

    def them_nam_xem(r: dict, nam: int) -> dict:
        k = rng.random()
        if k < 0.25:
            r["query_year"] = rng.choice(nam_xem)
        elif k < 0.6:
            r["query_year"] = nam + rng.randint(-2, 130)
        return r

    # Ngày dương trong phạm vi lịch, đủ 12 giờ, hai giới.
    dau, cuoi = datetime(1968, 1, 1), datetime(2100, 12, 31, 23, 59)
    for i in range(1800):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        if i < 240:
            t = t.replace(hour=i % 24, minute=rng.choice([0, 15, 16, 44, 45, 59, 30]))
        r: dict = {"birth_time": _fmt(t), "gender": rng.choice(gioi), "calendar_type": "solar"}
        if t.hour == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day", "next_day", None, "sai"])
            if r["late_zi_rule"] is None:
                del r["late_zi_rule"]
        elif rng.random() < 0.05:
            r["late_zi_rule"] = "next_day"
        ca.append(them_nam_xem(tuy_chon(r), t.year))

    # Ngày âm trong phạm vi, có tháng nhuận thật và tháng nhuận không có.
    nhuan = [(y, m) for y in range(1968, 2101) for m in range(1, 13) if _co_thang_nhuan(vn_lunar, y, m)]
    for i in range(900):
        if i < 400:
            y, m = rng.choice(nhuan)
            leap = rng.random() < 0.8
        else:
            y, m, leap = rng.randint(1968, 2100), rng.randint(1, 12), rng.random() < 0.1
        d = rng.choice([1, 2, 15, 28, 29, 30, rng.randint(1, 30)])
        h = rng.randrange(24)
        r = {"birth_time": f"{y:04d}-{m:02d}-{d:02d} {h:02d}:{rng.randrange(60):02d}", "gender": rng.choice(gioi),
             "calendar_type": rng.choice(["lunar", "Lunar", " LUNAR"]), "is_leap_month": leap}
        if h == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        ca.append(them_nam_xem(tuy_chon(r), y))

    # Sát ranh tháng âm (mùng 1, có Tết): 23:xx hôm trước sang ngày hoặc giữ ngày, và 00:xx của mùng 1.
    for _ in range(120):
        y, m = rng.randint(1968, 2100), rng.choice([1, 1, rng.randint(1, 12)])
        try:
            d0, m0, y0 = vn_lunar.lunar_to_solar(1, m, y, False)
        except ValueError:
            continue
        mung1 = datetime(y0, m0, d0)
        for t, lz in [(mung1 - timedelta(minutes=rng.randint(1, 59)), "next_day"),
                      (mung1 - timedelta(minutes=rng.randint(1, 59)), "same_day"),
                      (mung1 + timedelta(minutes=rng.randint(0, 59)), None)]:
            r = {"birth_time": _fmt(t), "gender": rng.choice(gioi), "calendar_type": "solar", "query_year": y + 30}
            if lz:
                r["late_zi_rule"] = lz
            ca.append(tuy_chon(r))

    # Ngoài phạm vi lịch: dương bị chặn, âm được chở nguyên (kể cả ngày dân sự không có thật).
    for i in range(400):
        y = rng.choice([rng.randint(1900, 1967), rng.randint(2101, 2300), rng.randint(1, 1899), 1967, 2101, 1, 0, 9999])
        m, d, h = rng.randint(1, 12), rng.choice([1, 15, 28, 29, 30, 31]), rng.randrange(24)
        cal = "lunar" if i % 3 else "solar"
        r = {"birth_time": f"{y:04d}-{m:02d}-{d:02d} {h:02d}:{rng.randrange(60):02d}", "gender": rng.choice(gioi),
             "calendar_type": cal}
        if cal == "lunar" and rng.random() < 0.3:
            r["is_leap_month"] = True
        if h == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        ca.append(them_nam_xem(tuy_chon(r), y))

    # Ranh lịch: cuối 2100, đầu 1968, giờ Tý muộn sang ngày.
    for bt, cal, lz in [("2100-12-31 23:30", "solar", "next_day"), ("2100-12-31 23:30", "solar", "same_day"),
                        ("1968-01-01 00:10", "solar", None), ("1967-12-31 23:59", "solar", "next_day"),
                        ("2100-12-29 23:00", "lunar", "next_day"), ("2100-12-01 10:00", "lunar", None),
                        ("2100-11-30 10:00", "lunar", None), ("1968-01-01 05:00", "lunar", None),
                        ("1967-12-30 23:00", "lunar", "next_day"), ("1967-12-30 23:00", "lunar", "same_day"),
                        ("2026-02-16 23:30", "solar", "next_day"), ("2023-02-29 12:00", "lunar", None)]:
        for g in ("nam", "nữ"):
            r = {"birth_time": bt, "gender": g, "calendar_type": cal, "query_year": 2026}
            if lz:
                r["late_zi_rule"] = lz
            ca.append(r)

    # Năm xem: trước năm sinh, đúng năm sinh, quanh tuổi bằng số Cục, quá 12 đại hạn, kiểu lạ.
    goc = {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar"}
    for q in [1989, 1990, 1991, 1992, 1993, 1994, 1995, 1996, 2108, 2109, 2110, 2114, 2115, 3000, -5, 0,
              "2026", " 2026 ", "2026.0", 2026.7, True, False, "abc", [2026], {"y": 2026}, "", None, 1e40, -1e40,
              "1_990", 10**20]:
        ca.append({**goc, "query_year": q})
    for g in ("nam", "nữ"):
        for y in range(1968, 1988):  # đủ 10 can, 12 chi; tứ hóa và dị bản Canh, Tân, Nhâm
            for q in (y + 1, y + 58):
                ca.append({"birth_time": f"{y}-08-08 08:08", "gender": g, "calendar_type": "solar", "query_year": q,
                           "secondary_aux_profiles": True, "vn_stars": True})

    # Đầu vào sai.
    sai = [
        {}, {"birth_time": ""}, {"birth_time": None, "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "1990-05-15 14:30"}, {"birth_time": "1990-05-15 14:30", "gender": "x", "calendar_type": "solar"},
        {"birth_time": "1990-05-15 14:30", "gender": 1, "calendar_type": "solar"},
        {"birth_time": "1990-05-15 14:30", "gender": None, "calendar_type": "solar"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "am"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": ["solar"]},
        {"birth_time": 1990, "gender": "nam", "calendar_type": "solar"},
        {"birth_time": True, "gender": "nam", "calendar_type": "solar"},
        {"birth_time": ["1990-05-15 14:30"], "gender": "nam", "calendar_type": "solar"},
        {"birth_time": 0, "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "is_leap_month": True},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "is_leap_month": "x"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "is_leap_month": 0},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "lunar", "is_leap_month": []},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "lunar", "is_leap_month": [1]},
        {"birth_time": "1990-05-15 23:30", "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "1990-05-15 23:30", "gender": "nam", "calendar_type": "solar", "late_zi_rule": ["next_day"]},
        {"birth_time": "1990-05-15 23:30", "gender": "nam", "calendar_type": "solar", "late_zi_rule": {"a": 1}},
        {"birth_time": "1990-05-15 23:30", "gender": "nam", "calendar_type": "solar", "late_zi_rule": 1},
        {"birth_time": "1990-05-15 22:30", "gender": "nam", "calendar_type": "solar", "late_zi_rule": ["x"]},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": True},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": "abc"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": [7]},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": 14.01},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": -12.5},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": "inf"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": "nan"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": " 8 "},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": "1_0"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": -0.0},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": 7.0083},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "utc_offset": -0.001},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "secondary_aux_profiles": 1},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "secondary_aux_profiles": None},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "vn_stars": "true"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "vn_stars": 0},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar",
         "birth_time_uncertainty_minutes": "abc", "secondary_aux_profiles": 1},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar",
         "birth_time_uncertainty_minutes": -5},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar",
         "birth_time_uncertainty_minutes": [5]},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar",
         "birth_time_uncertainty_minutes": []},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar",
         "birth_time_uncertainty_minutes": "0"},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "query_year": 2026,
         "birth_time_uncertainty_minutes": 2.5, "utc_offset": 8, "secondary_aux_profiles": True},
        {"birth_time": "1990-05-15 14:30", "gender": "nam", "calendar_type": "solar", "query_year": "abc",
         "birth_time_uncertainty_minutes": "abc"},
        {"birth_time": "1990-02-30 14:30", "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "1990-13-01 14:30", "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "0000-01-01 14:30", "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "1990-13-01 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "1990-00-01 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "1990-01-31 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "1990-01-00 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "1800-13-01 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "1800-02-30 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "1900-02-29 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "2400-02-29 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "0000-02-01 14:30", "gender": "nam", "calendar_type": "lunar"},
        {"birth_time": "2026-01-01 24:00", "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "2026-01-01 99:99", "gender": "nam", "calendar_type": "solar"},
        {"birth_time": "2026-01-01 12:60", "gender": "nam", "calendar_type": "solar"},
    ]
    for bt in ["1990-5-5 9:05", "1990-05-15T14:30", "  1990-05-15 14:30\t", "1990-05-15 14:30\n", "1990-05-15  14:30",
               "1990-05-15 14:3", "1990-05-15 14:305", "90-05-15 14:30", "1990/05/15 14:30", "1990-05-15",
               "1990-05-15 14:30:00", "1990-005-15 14:30", "19900-05-15 14:30", "1990-05-15 4:30",
               "1990-05-15\u00a014:30", "\u20031990-05-15 14:30\u3000", "\x1c1990-05-15 14:30", "1990-05-15 14:30\x1f",
               "1990-05-15 14:30 x", "x1990-05-15 14:30"]:
        sai.append({"birth_time": bt, "gender": "nam", "calendar_type": "solar"})
    for g in ["NAM", " f ", "Nữ", "nư", "mal", "\tmale\n", "\x1cnam\x1d", True]:
        sai.append({"birth_time": "1990-05-15 14:30", "gender": g, "calendar_type": "solar"})
    ca += sai
    ca += ["{", "null", "[]", "1", '"x"', "", '{"birth_time": "1990-05-15 14:30", "gender": "nam", '
           '"calendar_type": "solar", "utc_offset": NaN}', '{"a": 1,}', "[1, 2"]
    return ca


def _co_thang_nhuan(vn_lunar, y: int, m: int) -> bool:
    try:
        vn_lunar.lunar_to_solar(1, m, y, True)
    except ValueError:
        return False
    return True


CA_MAU["tu-vi"] = tu_vi
CA_MAU["tam-thuc"] = tam_thuc


def van_menh() -> list[dict | str]:
    """Sổ vận mệnh: sinh dương 1968-2100 (trước 1968 bị Tử Vi chặn), sinh âm có tháng nhuận, đủ 12 giờ,
    hai giới, năm xem, vượng nhược và hỷ kỵ khai tay, nhật ký (sát Lập Xuân, sát Tết, ngoài phạm vi lịch),
    nhãn, và đầu vào sai."""
    sys.path.insert(0, str(REPO / "skills/khk-tu-vi/scripts"))
    import vn_lunar  # noqa: E402  (chỉ để tìm tháng nhuận và ngày Tết có thật)

    rng = random.Random(HAT_GIONG + 11)
    ca: list[dict | str] = []
    gioi = ["nam", "nữ", "male", "female", "M", "F", " Nam ", "nu"]
    nhan = [None, None, None, "Quân", "  Mẫu  ", "", "   ", 5, 2.5, ["a", 1], {"k": "v"}, True, "A | B"]
    the_gan = [None, None, ["việc"], ["a", "b"], "ab", {"x": 1}, [], [1, 2.5, None, True, ["x"]], "", 0]
    xiji = [{"profile_id": "USER_TEACHER_A", "favorable_tokens": ["EARTH"], "unfavorable_tokens": ["FIRE"]},
            {"profile_id": "P", "favorable_tokens": "甲乙", "unfavorable_tokens": {"庚": 1}}]
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        lap_xuan = [datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ") for d in csv.DictReader(f)
                    if d["longitude_deg"] == "315"]

    def nhat_ky(nam_sinh: int, n: int) -> list[dict]:
        out = []
        for _ in range(n):
            k = rng.random()
            if k < 0.55:  # đủ lớn để đã có tiểu hạn (tuổi mụ từ số Cục trở đi)
                y = rng.randint(min(nam_sinh + 7, 2100), 2100)
                d = datetime(y, 1, 1) + timedelta(days=rng.randrange(365))
            elif k < 0.75:  # sát Lập Xuân của một năm sau khi sinh
                lx = rng.choice([t for t in lap_xuan if nam_sinh + 7 <= t.year <= 2100] or lap_xuan[-2:])
                d = lx + timedelta(hours=7) + timedelta(days=rng.choice([-1, 0, 1]))
            elif k < 0.85:  # sát Tết
                y = rng.randint(min(max(nam_sinh + 7, 1968), 2100), 2100)
                d0, m0, y0 = vn_lunar.lunar_to_solar(1, 1, y, False)
                d = datetime(y0, m0, d0) + timedelta(days=rng.choice([-1, 0, 1]))
            elif k < 0.92:  # trước khi sinh hoặc trước 1968
                d = datetime(rng.randint(1900, max(1900, nam_sinh - 1)), rng.randint(1, 12), rng.randint(1, 28))
            else:  # vài năm đầu đời (chưa có tiểu hạn: bản Python sập)
                d = datetime(min(nam_sinh + rng.randint(0, 6), 2100), rng.randint(1, 12), rng.randint(1, 28))
            e: dict = {"date": d.strftime("%Y-%m-%d"), "text": rng.choice(["Chuyển nhà", "Đổi việc", "Cưới", "x|y"])}
            t = rng.choice(the_gan)
            if t is not None:
                e["tags"] = t
            out.append(e)
        return out

    def them(r: dict, nam: int) -> dict:
        k = rng.random()
        if k < 0.12:
            r["query_year"] = rng.choice([2026, 2100, 1899, 2101, "2026", 2026.7, " 2030 ", None, nam - 1])
        elif k < 0.65:
            q = nam + rng.randint(0, 80)
            r["query_year"] = q if q <= 2100 or rng.random() < 0.1 else 2100
        if rng.random() < 0.3:
            r["label"] = rng.choice(nhan)
        if rng.random() < 0.08:
            r["strength_state"] = rng.choice(["STRONG", "WEAK", "EXTREME_STRONG", "EXTREME_WEAK", "AUTO", None])
        if rng.random() < 0.05:
            r["natal_xiji"] = rng.choice(xiji + [{"profile_id": ""}, None])
        if rng.random() < 0.05:
            r["birth_time_uncertainty_minutes"] = rng.choice([0, 15, "20", 1.9])
        if rng.random() < 0.35:
            r["journal"] = nhat_ky(nam, rng.choice([1, 1, 2, 3]))
        return r

    # Sinh dương lịch trong phạm vi lịch Tử Vi, đủ 12 giờ, hai giới.
    dau, cuoi = datetime(1968, 1, 1), datetime(2100, 12, 31, 23, 59)
    for i in range(1400):
        t = _ngau_nhien_gio(rng, dau, cuoi)
        if i < 240:
            t = t.replace(hour=i % 24, minute=rng.choice([0, 15, 30, 45, 59]))
        r: dict = {"calendar_type": "solar", "birth_time": _fmt(t), "gender": rng.choice(gioi)}
        if t.hour == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        o = rng.choice([None, None, 7, 7.0, "7", 8, -5, 5.75, 14, -12] if t.year >= 1976 else [7, 8, 7.0, None])
        if o is not None:
            r["utc_offset"] = o
        ca.append(them(r, t.year))

    # Sát giờ giao Lập Xuân và các tiết khác (Bát Tự đổi năm, đổi tháng).
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        tiet = [datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ") for d in csv.DictReader(f)]
    for utc in rng.sample([t for t in tiet if 1968 <= t.year <= 2100], 120):
        for d in (-1, 1):
            t = (utc + timedelta(hours=7)).replace(second=0) + timedelta(minutes=d)
            r = {"calendar_type": "solar", "birth_time": _fmt(t), "gender": rng.choice(["nam", "nữ"]),
                 "utc_offset": 7}
            if t.hour == 23:
                r["late_zi_rule"] = "next_day"
            ca.append(them(r, t.year))

    # Sinh âm lịch: tháng nhuận có thật, tháng nhuận không có, ngày 30.
    nhuan = [(y, m) for y in range(1968, 2101) for m in range(1, 13) if _co_thang_nhuan(vn_lunar, y, m)]
    for i in range(400):
        if i < 180:
            y, m = rng.choice(nhuan)
            leap = rng.random() < 0.8
        else:
            y, m, leap = rng.randint(1968, 2100), rng.randint(1, 12), rng.random() < 0.08
        d, h = rng.choice([1, 15, 29, 30, rng.randint(1, 30)]), rng.randrange(24)
        r = {"calendar_type": rng.choice(["lunar", "lunar", "lunar", " Lunar"]), "is_leap_month": leap,
             "birth_time": f"{y:04d}-{m:02d}-{d:02d} {h:02d}:{rng.randrange(60):02d}", "gender": rng.choice(gioi)}
        if h == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        if y < 1976 or rng.random() < 0.3:
            r["utc_offset"] = rng.choice([7, 8])
        ca.append(them(r, y))

    # Ngoài phạm vi: dương trước 1968 bị Tử Vi chặn; âm trước 1968 không đổi được sang dương cho Bát Tự.
    for _ in range(120):
        y = rng.choice([rng.randint(1900, 1967), 1967, 1900, rng.randint(1, 1899), 2101])
        cal = rng.choice(["solar", "lunar"])
        h = rng.randrange(24)
        r = {"calendar_type": cal, "birth_time": f"{y:04d}-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d} {h:02d}:30",
             "gender": rng.choice(gioi), "utc_offset": rng.choice([7, 8])}
        if h == 23:
            r["late_zi_rule"] = rng.choice(["next_day", "same_day"])
        ca.append(them(r, y))

    # Một lá số, đủ các kiểu nhật ký và năm xem.
    goc = {"label": "Mẫu", "calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": 7}
    for q in [1989, 1990, 1991, 1994, 1995, 1996, 2026, 2100, 2101, 1899, 3000, -5, 0, "2026", " 2026 ", "2026.0",
              2026.7, True, False, "abc", [2026], {"y": 2026}, "", None, 1e40]:
        ca.append({**goc, "query_year": q})
    nk_sai = [
        None, [], {}, "", 0, "x", 5, {"date": "2020-01-01", "text": "a"}, [None], ["x"], [{"date": "2020-01-01"}],
        [{"date": "2020-01-01", "text": ""}], [{"date": "2020-01-01", "text": 0}], [{"text": "a"}],
        [{"date": None, "text": "a"}], [{"date": 20200101, "text": "a"}], [{"date": "2020", "text": "a"}],
        [{"date": "2020-02-30", "text": "a"}], [{"date": "2021-02-29", "text": "a"}], [{"date": "2020-13-01", "text": "a"}],
        [{"date": "2020-1-5", "text": "a"}], [{"date": "2020-01- 5", "text": "a"}], [{"date": " 2020-01-05", "text": "a"}],
        [{"date": "2020-01-05 ", "text": "a"}], [{"date": "2020-01-05T10:00", "text": "a"}],
        [{"date": "0000-01-01", "text": "a"}], [{"date": "0001-01-01", "text": "a"}], [{"date": "1899-12-31", "text": "a"}],
        [{"date": "1900-01-15", "text": "a"}], [{"date": "1967-12-31", "text": "a"}], [{"date": "2101-01-15", "text": "a"}],
        [{"date": "2101-06-01", "text": "a"}], [{"date": "2102-01-01", "text": "a"}], [{"date": "9999-12-31", "text": "a"}],
        [{"date": "2020-01-01", "text": 5}], [{"date": "2020-01-01", "text": ["a", "b"]}],
        [{"date": "2020-01-01", "text": {"k": "v"}}], [{"date": "2020-01-01", "text": 2.50}],
        [{"date": "x", "text": 7}], [{"date": "x", "text": ["a"]}], [{"date": "x", "text": True}],
        [{"date": "2020-01-01", "text": "a", "tags": 5}], [{"date": "2020-01-01", "text": "a", "tags": True}],
        [{"date": "2020-01-01", "text": "a", "tags": "xyz"}], [{"date": "2020-01-01", "text": "a", "tags": {"k": 1}}],
        [{"date": "2020-01-01", "text": "a", "tags": [1, 2.0, None, False, {"a": "b"}, "it's"]}],
        [{"date": "2020-01-01", "text": "b"}, {"date": "2010-01-01", "text": "a"}, {"date": "2010-01-01", "text": "c"}],
        [{"date": "2020-01-01", "text": "a"}, {"date": "x", "text": "b"}],
        [{"date": "2020-01-01", "text": "a", "tags": 1}, {"date": "x", "text": "b"}],
        [{"date": "2020-01-01", "text": "a"}, 5], [{"date": "1991-03-01", "text": "nhỏ"}],
        [{"date": "1990-05-15", "text": "sinh"}], [{"date": "1985-01-01", "text": "trước"}],
        [{"date": "1996-02-03", "text": "a"}, {"date": "1996-02-04", "text": "b"}, {"date": "1996-02-05", "text": "c"}],
    ]
    for nk in nk_sai:
        ca.append({**goc, "journal": nk})
        ca.append({**goc, "query_year": 2026, "journal": nk, "birth_time": "1990-05-15T14:30"})

    # Đầu vào sai và các chỗ hai môn đọc khác nhau.
    sai = [
        {}, {"birth_time": "1990-05-15 14:30"}, {"birth_time": "1990-05-15 14:30", "gender": "nam"},
        {"calendar_type": "solar", "gender": "nam"}, {"calendar_type": "solar", "birth_time": "", "gender": "nam"},
        {"calendar_type": "am", "birth_time": "1990-05-15 14:30", "gender": "nam"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "x"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": None},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "sex": "nam"},
        {"calendar_type": "solar", "birth_time": "1970-05-15 10:00", "gender": "nam"},
        {"calendar_type": "solar", "birth_time": "1970-05-15 10:00", "gender": "nam", "utc_offset": None},
        {"calendar_type": "solar", "birth_time": "1990-05-15 10:00", "gender": "nam", "utc_offset": None},
        {"calendar_type": "lunar", "birth_time": "1970-05-15 10:00", "gender": "nam"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 23:30", "gender": "nam"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 23:30", "gender": "nam", "late_zi_rule": ["next_day"]},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": "abc"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": True},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": " 8 "},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": 15},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "is_leap_month": True},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "strength_state": ["WEAK"]},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "strength_state": "weak"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "natal_xiji": {"profile_id": "P",
                                                                                               "favorable_tokens": 5}},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "natal_xiji": "x"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam",
         "birth_time_uncertainty_minutes": "abc"},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam",
         "birth_time_uncertainty_minutes": [5]},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam",
         "birth_time_uncertainty_minutes": -5},
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "secondary_aux_profiles": True,
         "vn_stars": "x"},
        {"calendar_type": "lunar", "birth_time": "1990-13-01 14:30", "gender": "nam"},
        {"calendar_type": "lunar", "birth_time": "1990-01-30 14:30", "gender": "nam", "is_leap_month": True},
        {"calendar_type": "lunar", "birth_time": "1900-02-30 14:30", "gender": "nam", "utc_offset": 7},
        {"calendar_type": "lunar", "birth_time": "1960-02-10 14:30", "gender": "nam", "utc_offset": 7,
         "late_zi_rule": "next_day"},
        {"calendar_type": "lunar", "birth_time": "2100-12-29 10:00", "gender": "nữ", "query_year": 2100},
        {"calendar_type": "lunar", "birth_time": "2100-12-29 23:10", "gender": "nữ", "late_zi_rule": "next_day"},
        {"calendar_type": "solar", "birth_time": "2100-12-31 23:30", "gender": "nam", "late_zi_rule": "next_day"},
        {"calendar_type": "solar", "birth_time": "1968-01-01 00:10", "gender": "nam", "utc_offset": 7},
    ]
    for bt in ["1990-05-15T14:30", "1990-5-5 9:05", " 1990-05-15 14:30", "1990-05-15 14:30 ", "1990-05-15 14:30\n",
               "\t1990-05-15 14:30", "1990-05-15 14:30\t", "1990-05-15  14:30", "1990/05/15 14:30", "1990-05-15"]:
        for cal in ("solar", "lunar"):
            sai.append({"calendar_type": cal, "birth_time": bt, "gender": "nam", "utc_offset": 7,
                        "journal": [{"date": "2010-06-01", "text": "a"}]})
    ca += sai
    ca += ["{", "null", "[]", "1", '"x"', "", '{"a": 1,}', "[1, 2",
           '{"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": NaN}']
    return ca


def van_menh_md() -> list[dict | str]:
    """Bản Markdown: một phần ba bộ ca JSON (đủ các nhánh in), cộng các ô có dấu `|`."""
    ca = van_menh()
    chon = ca[::3] + ca[-120:]
    chon += [{"label": "A | B", "calendar_type": "solar", "birth_time": "1995-08-08 08:08", "gender": "nữ",
              "query_year": 2030, "journal": [{"date": "2020-01-01", "text": "a | b", "tags": ["x|y"]}]}]
    return chon


CA_MAU["van-menh"] = van_menh
CA_MAU["van-menh-md"] = van_menh_md


# ---------------- Tri thức: phong thủy, văn khấn, thẻ cổ thư (khk-tri-thuc) ----------------
_GUA8 = list("乾坎艮震巽離坤兌")


def _ma_muc(ten: str) -> list[str]:
    import json as _json
    d = _json.loads((REPO / "rust/crates/khk-tri-thuc/du_lieu/phong_thuy.json").read_text(encoding="utf-8"))
    return [m["id"] for m in d[ten]["muc"]]


def _tap_con(rng: random.Random, ids: list[str]) -> list[str]:
    k = rng.choice([0, 1, 1, 2, 3, 5, len(ids)])
    return rng.sample(ids, min(k, len(ids)))


def phong_thuy() -> list[dict | str]:
    """API /api/phong-thuy: 24 sơn, vận 1–9, năm 1504–2400, Huyền Không, Bát Trạch, Lỗ Ban, đầu vào sai."""
    rng = random.Random(HAT_GIONG + 11)
    ca: list[dict | str] = []
    td, nh, tn = _ma_muc("the_dat"), _ma_muc("noi_hinh"), _ma_muc("the_nuoc")
    # Hướng: tâm mỗi sơn, sát ranh, số lẻ cần làm tròn, số âm, lớn, kiểu sai.
    do = [15 * k for k in range(24)] + [15 * k + 7.5 for k in range(24)] + [15 * k + 7.49 for k in range(24)]
    do += [7.125, 172.625, 172.635, 0.005, -0.005, 359.995, 359.9999999999, -1e-20, 1e-20, 720.0, -10, -725.5,
           1e15, 1e300, -1e300, 2 ** 53, 172, 172.5, 352.49, 337.5, 337.49999999999994, 0, -0.0]
    do += [round(rng.uniform(-400, 800), rng.choice([0, 1, 2, 3, 6])) for _ in range(300)]
    for d in do:
        ca.append({"action": "toa_huong", "huong": d})
    for d in ["180", None, True, [180], {"do": 1}, ""]:
        ca.append({"action": "toa_huong", "huong": d})
    ca += [{"action": "toa_huong"}, {"action": "toa_huong", "huong": 10, "nam": 2026}]
    # Vận: mọi năm 1500–2405, kiểu sai.
    for y in range(1500, 2406, 3):
        ca.append({"action": "van", "nam": y})
    for y in [1503, 1504, 1505, 1863, 1864, 1883, 1884, 2003, 2004, 2023, 2024, 2043, 2044, 2399, 2400, 2401,
              "2026", 2026.0, True, None, -5, 0, 10 ** 15, 2 ** 63, 2 ** 64 - 1]:
        ca.append({"action": "van", "nam": y})
    ca += [{"action": "van"}, {"action": "son"}, {"action": "son", "x": 1}]
    # Bảng kiểm thế đất, trong nhà, thế nước, bồi mạch.
    for act, ids in (("the_dat", td), ("noi_hinh", nh), ("the_nuoc", tn)):
        for _ in range(40):
            ca.append({"action": act, "chon": _tap_con(rng, ids)})
        for chon in [None, [], "thanh_long", [1], ["khong_co"], [ids[0], ids[0]], [ids[0], "zz", "aa"], {"a": 1}]:
            ca.append({"action": act, "chon": chon})
        ca.append({"action": act})
    for _ in range(50):
        r = {"action": "boi_mach"}
        if rng.random() < 0.8:
            r["chon"] = _tap_con(rng, td)
        if rng.random() < 0.6:
            r["nuoc"] = _tap_con(rng, tn)
        ca.append(r)
    ca += [{"action": "boi_mach", "chon": ["x"]}, {"action": "boi_mach", "nuoc": "x"},
           {"action": "boi_mach", "chon": td[:2], "nuoc": ["x"]}, {"action": "boi_mach", "chon": None, "nuoc": None}]
    # Bố trí, ngũ hành: tám cung và đầu vào sai.
    for act in ("bo_tri", "ngu_hanh"):
        for g in _GUA8 + ["乾坎", "", None, 1, "X", "子", " 乾", ["乾"]]:
            ca.append({"action": act, "cung": g})
        ca.append({"action": act})
    # Thước Lỗ Ban.
    ca.append({"action": "thuoc_lo_ban"})
    tac = [0, 0.001, 0.004, 0.005, 0.006, 1, 1.8, 1.79, 1.795, 1.805, 2.1, 14.4, 28, 99.995, 999.99, 1000, 1000.001,
           -3, 1e-9, "28", " 28 ", "1_0", "abc", "inf", "nan", "-inf", True, False, None, [28], {"a": 1}, "", "1e2"]
    tac += [round(rng.uniform(0, 1000), rng.choice([0, 1, 2, 3])) for _ in range(120)]
    for t in tac:
        ca.append({"action": "thuoc_lo_ban", "tac": t})
    for _ in range(120):
        ca.append({"action": "thuoc_lo_ban", "cm": round(rng.uniform(0.1, 5000), rng.choice([0, 1, 2])),
                   "thuoc_tho_cm": rng.choice([20, 40, 29.8, 31.2, 30, round(rng.uniform(20, 40), 2)])})
    for cm, tho in [(87.5, None), (87.5, 19.99), (87.5, 40.01), (87.5, "31.2"), ("87.5", 31.2), (0, 30), (-1, 30),
                    (5000, 20), (5000.1, 40), (6000, 40), ("x", 30), (87.5, "x"), (87.5, True), (None, 30),
                    (87.5, [30]), (1e-9, 30), ("nan", 30), (87.5, "nan"), (2000, 20)]:
        r = {"action": "thuoc_lo_ban", "cm": cm}
        if tho is not None:
            r["thuoc_tho_cm"] = tho
        ca.append(r)
    ca += [{"action": "thuoc_lo_ban", "tac": 28, "cm": 87.5, "thuoc_tho_cm": 31.2},
           {"action": "thuoc_lo_ban", "cm": None, "tac": 28}, {"action": "thuoc_lo_ban", "x": 1}]
    # Huyền Không: 24 sơn × 9 vận, lệch khỏi tâm sơn, ba cách xét sao thế.
    for van in range(1, 10):
        for k in range(24):
            lech = rng.choice([0, 0.5, -1.25, 2.99, 3, -3, 4.5, -6.2, 7.4, -7.49, 2.995, 3.004])
            r = {"action": "phi_tinh", "huong": (15 * k + lech) % 360, "van": van}
            t = rng.choice([None, "tu_dong", "co", "khong"])
            if t:
                r["the"] = t
            ca.append(r)
    for _ in range(900):
        r = {"action": "phi_tinh", "huong": round(rng.uniform(0, 360), rng.choice([0, 1, 2]))}
        if rng.random() < 0.6:
            r["nam"] = rng.randint(1504, 2400)
        else:
            r["van"] = rng.randint(1, 9)
        if rng.random() < 0.6:
            r["nam_xem"] = rng.choice([rng.randint(1504, 2400), rng.randint(1899, 2102)])
            if rng.random() < 0.6:
                r["thang_xem"] = rng.randint(1, 12)
        if rng.random() < 0.4:
            r["the"] = rng.choice(["tu_dong", "co", "khong"])
        ca.append(r)
    for nx in (1900, 1901, 2100, 2101, 2026):
        for th in (1, 11, 12):
            ca.append({"action": "phi_tinh", "huong": 180, "nam": 2015, "nam_xem": nx, "thang_xem": th})
    sai = [{"huong": 180}, {"huong": 180, "nam": 2015, "van": 8}, {"huong": 180, "nam": None, "van": None},
           {"huong": 180, "van": 0}, {"huong": 180, "van": 10}, {"huong": 180, "van": "8"}, {"huong": 180, "van": True},
           {"huong": 180, "van": 8.0}, {"huong": 180, "nam": 1503}, {"huong": 180, "nam": "2015"},
           {"huong": "x", "van": 8}, {"van": 8}, {"huong": 180, "van": 8, "the": "x"}, {"huong": 180, "van": 8, "the": None},
           {"huong": 180, "van": 8, "thang_xem": 3}, {"huong": 180, "van": 8, "nam_xem": 2026, "thang_xem": 0},
           {"huong": 180, "van": 8, "nam_xem": 2026, "thang_xem": 13}, {"huong": 180, "van": 8, "nam_xem": 2026, "thang_xem": "3"},
           {"huong": 180, "van": 8, "nam_xem": 2026, "thang_xem": True}, {"huong": 180, "van": 8, "nam_xem": 1503},
           {"huong": 180, "van": 8, "nam_xem": "2026"}, {"huong": 180, "van": 8, "nam_xem": None, "thang_xem": 3},
           {"huong": 180, "van": 8, "nam_xem": 2026, "thang_xem": None}, {"huong": 180, "van": 8, "x": 1}]
    ca += [{"action": "phi_tinh", **r} for r in sai]
    # Xem nhà: một hoặc hai người, cửa, bếp, phòng, thế đất, trong nhà, thế nước, ban công.
    for _ in range(900):
        r: dict = {"action": "xem_nha", "nguoi": rng.sample(_GUA8, rng.choice([1, 1, 2]))}
        lay = rng.choice([None, None, "cua", "ban_cong"])
        if lay:
            r["lay"] = lay
        if lay == "ban_cong":
            r["ban_cong"] = round(rng.uniform(0, 360), 1)
            if rng.random() < 0.5:
                r["huong"] = round(rng.uniform(0, 360), 1)
        else:
            r["huong"] = round(rng.uniform(-30, 400), rng.choice([0, 1, 2]))
            if rng.random() < 0.3:
                r["ban_cong"] = round(rng.uniform(0, 360), 1)
            if rng.random() < 0.4:
                r["cua"] = rng.choice(_GUA8)
        for k in ("bep", "phong"):
            if rng.random() < 0.5:
                r[k] = rng.choice(_GUA8)
        for k, ids in (("the_dat", td), ("noi_hinh", nh), ("the_nuoc", tn)):
            if rng.random() < 0.5:
                r[k] = _tap_con(rng, ids)
        ca.append(r)
    sai = [{}, {"nguoi": []}, {"nguoi": ["坎", "離", "震"]}, {"nguoi": "坎"}, {"nguoi": ["子"]}, {"nguoi": ["坎", 1]},
           {"nguoi": ["坎"]}, {"nguoi": ["坎"], "huong": None}, {"nguoi": ["坎"], "huong": "180"},
           {"nguoi": ["坎"], "huong": 180, "lay": "x"}, {"nguoi": ["坎"], "huong": 180, "lay": None},
           {"nguoi": ["坎"], "huong": 180, "lay": ["cua"]}, {"nguoi": ["坎"], "huong": 180, "lay": "ban_cong"},
           {"nguoi": ["坎"], "lay": "ban_cong", "ban_cong": 90, "cua": "坎"}, {"nguoi": ["坎"], "lay": "ban_cong", "ban_cong": "x"},
           {"nguoi": ["坎"], "huong": 180, "ban_cong": "x"}, {"nguoi": ["坎"], "huong": 180, "cua": "子"},
           {"nguoi": ["坎"], "huong": 180, "bep": 1}, {"nguoi": ["坎"], "huong": 180, "phong": ""},
           {"nguoi": ["坎"], "huong": 180, "the_dat": ["x"]}, {"nguoi": ["坎"], "huong": 180, "noi_hinh": "x"},
           {"nguoi": ["坎"], "huong": 180, "the_nuoc": [1]}, {"nguoi": ["坎"], "huong": 180, "cua": None, "bep": None},
           {"nguoi": ["坎"], "huong": 180, "y": 2}, {"nguoi": ["坎"], "lay": "ban_cong", "ban_cong": 90, "huong": None},
           {"nguoi": None, "huong": 180}, {"nguoi": ["坎", "坎"], "huong": 180, "phong": "坎"}]
    ca += [{"action": "xem_nha", **r} for r in sai]
    # Gốc, action sai.
    ca += [{}, {"action": None}, {"action": "x"}, {"action": 1}, {"action": True}, {"action": ["van"]},
           {"action": {"a": 1}}, {"action": "VAN", "nam": 2026}, {"action": "van", "nam": 2026, "zz": 1, "aa": 2},
           "{", "null", "[]", "1", '"x"', "", '{"action": "toa_huong", "huong": NaN}',
           '{"action": "toa_huong", "huong": Infinity}', '{"a": 1,}']
    return ca


def van_khan() -> list[dict | str]:
    """API /api/van-khan: danh sách, 20 lễ × ngày 1968–2100 (Tết, tháng nhuận), ngày gợi ý từ `_today`, đầu vào sai."""
    import json as _json
    rng = random.Random(HAT_GIONG + 12)
    d = _json.loads((REPO / "rust/crates/khk-tri-thuc/du_lieu/van_khan.json").read_text(encoding="utf-8"))
    bai = [b["id"] for b in d["bai"]]
    ca: list[dict | str] = [{"action": "list"}, {"action": "list", "x": 1}, {"action": "list", "bai": "x"}]
    dau, cuoi = datetime(1968, 1, 1), datetime(2101, 1, 1)

    def ngay(t: datetime) -> str:
        return t.strftime("%Y-%m-%d")

    for b in bai:
        for _ in range(30):
            r: dict = {"bai": b, "ngay": ngay(_ngau_nhien_gio(rng, dau, cuoi))}
            p = rng.choice([None, True, False])
            if p is not None:
                r["phat"] = p
            ca.append(r)
        for _ in range(25):
            r = {"bai": b, "_today": ngay(_ngau_nhien_gio(rng, dau, cuoi))}
            if rng.random() < 0.3:
                r["phat"] = rng.choice([True, False])
            ca.append(r)
        # Cuối phạm vi lịch: gợi ý sang năm 2101 làm bản Python sập.
        for t in ("2100-12-31", "2100-06-01", "2100-01-01", "1968-01-01", "1968-01-30", "1968-02-15"):
            ca.append({"bai": b, "_today": t})
    # Quanh Tết, tháng nhuận, giao thừa.
    for y in range(1968, 2101, 3):
        for md in ("01-20", "01-28", "02-05", "02-12", "02-18", "06-15", "08-20", "12-31"):
            ca.append({"bai": rng.choice(["giao_thua", "mung_mot_tet", "tat_nien", "ong_tao"]), "ngay": f"{y}-{md}"})
    for y in range(1968, 2101, 2):
        ca.append({"bai": "giao_thua", "_today": f"{y}-{rng.choice(['01-25', '02-10', '12-28', '07-01'])}"})
        ca.append({"bai": "thanh_minh", "_today": f"{y}-{rng.choice(['04-03', '04-04', '04-05', '04-06', '12-30'])}"})
        ca.append({"bai": "mung_mot_ram", "_today": f"{y}-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"})
    sai = [{}, {"bai": ""}, {"bai": None}, {"bai": 1}, {"bai": ["giao_thua"]}, {"bai": "khong_co"},
           {"bai": "lễ 'x'"}, {"bai": "a\"b'c"}, {"bai": "tab\tline\n"}, {"bai": "GIAO_THUA"},
           {"bai": "giao_thua", "phat": "true"}, {"bai": "giao_thua", "phat": 1}, {"bai": "giao_thua", "phat": None},
           {"bai": "giao_thua", "ngay": None, "_today": "2026-12-19"}, {"bai": "giao_thua", "ngay": "2027-2-5"},
           {"bai": "giao_thua", "ngay": "2027-02-30"}, {"bai": "giao_thua", "ngay": "2027-W05-5"},
           {"bai": "giao_thua", "ngay": "2027W055xx"}, {"bai": "giao_thua", "ngay": "20270205ab"},
           {"bai": "giao_thua", "ngay": "2026-W53-1"}, {"bai": "giao_thua", "ngay": "2027-W53-1"},
           {"bai": "giao_thua", "ngay": "2027-W00-1"}, {"bai": "giao_thua", "ngay": "2027-W01-0"},
           {"bai": "giao_thua", "ngay": "2027-13-01"}, {"bai": "giao_thua", "ngay": "0000-01-01"},
           {"bai": "giao_thua", "ngay": "1967-12-31"}, {"bai": "giao_thua", "ngay": "2101-01-01"},
           {"bai": "giao_thua", "ngay": "9999-12-31"}, {"bai": "giao_thua", "ngay": "2027-02-05 "},
           {"bai": "giao_thua", "ngay": 20270205}, {"bai": "giao_thua", "ngay": "２０２７-02-05"},
           {"bai": "giao_thua", "ngay": "2027–02–05"}, {"bai": "giao_thua", "ngay": ""},
           {"bai": "giao_thua", "ngay": "2027-02-05", "tin_chu": "A"}, {"bai": "giao_thua", "action": "x"},
           {"bai": "giao_thua", "action": None}, {"bai": "giao_thua", "_today": "1967-06-01"},
           {"bai": "cai_tang", "_today": "2101-03-01"}, {"bai": "khong_co", "ngay": "x"},
           # 2100 không nhuận: 29/02 là ngày sai, 28/02 và 01/03 liền nhau.
           {"bai": "giao_thua", "ngay": "2100-02-28"}, {"bai": "giao_thua", "ngay": "2100-02-29"},
           {"bai": "giao_thua", "ngay": "2100-03-01"}]
    ca += sai
    ca += ["{", "null", "[]", "1", '"x"', "", '{"bai": "giao_thua", "phat": NaN}', '{"a": 1,}']
    return ca


def the_co_thu() -> list[dict | str]:
    """Thẻ cổ thư: mọi khóa của mọi thẻ, cặp khóa, khóa lạ, kiểm cấu trúc, đầu vào sai."""
    import json as _json
    rng = random.Random(HAT_GIONG + 13)
    d = _json.loads((REPO / "rust/crates/khk-tri-thuc/du_lieu/the_co_thu.json").read_text(encoding="utf-8"))
    keys = sorted({k for c in d["doc"]["cards"] for k in c["keys"]})
    ca: list[dict | str] = [{"key": [k]} for k in keys]
    for _ in range(80):
        ca.append({"key": rng.sample(keys, rng.randint(2, 4))})
    ca += [{"key": ["không có"]}, {"key": [""]}, {"key": ["紫微", "không có"]}, {"key": ["-x"]}, {"key": ["--check"]},
           {}, {"check": True}, {"check": False}, {"key": []}, {"key": [], "check": True}, {"key": ["紫微"], "check": True},
           {"key": "紫微"}, {"key": [1]}, {"key": None}, {"check": "yes"}, {"x": 1},
           "{", "null", "[]", "1", '"x"', ""]
    return ca


CA_MAU["phong-thuy"] = phong_thuy
CA_MAU["van-khan"] = van_khan
CA_MAU["the-co-thu"] = the_co_thu


# --- Trạch Nhật ----------------------------------------------------------------------------------

def _viec_trach_nhat() -> dict[str, str]:
    sys.path.insert(0, str(REPO / "skills/khk-trach-nhat/scripts"))
    import trach_nhat_cli  # noqa: PLC0415

    return dict(trach_nhat_cli.ACTION_VI)


def _tn_khoang(rng: random.Random, dau: datetime, so_ngay: int) -> dict:
    cuoi = min(dau + timedelta(days=so_ngay), datetime(2100, 12, 31))
    return {"start_date": dau.strftime("%Y-%m-%d"), "end_date": cuoi.strftime("%Y-%m-%d")}


def _tn_nguoi(rng: random.Random) -> list[dict]:
    ra = []
    for i in range(rng.choice([1, 1, 2, 3])):
        p: dict = {"year_ganzhi": rng.choice(_NGAY_60)}
        if rng.random() < 0.7:
            p["name"] = rng.choice(["Anh", "Chị", "Bố", f"Người {i}"])
        if rng.random() < 0.3:
            p["from_bat_tu"] = True
        ra.append(p)
    return ra


def _tn_tuy_chon(rng: random.Random, viec: str) -> dict:
    """Các tùy chọn ngẫu nhiên hợp lệ: người, tọa nhà, ràng buộc, top_n, múi giờ."""
    r: dict = {}
    if rng.random() < 0.4:
        r["people"] = _tn_nguoi(rng)
    if viec in ("修造動土", "興造動土", "安牀", "移徙") and rng.random() < 0.6 or rng.random() < 0.1:
        toa = rng.choice(_BRANCHES)
        r["site"] = {"sitting_branch": toa}
        if rng.random() < 0.5:
            r["site"]["facing_branch"] = _BRANCHES[(_BRANCHES.index(toa) + 6) % 12]
    if rng.random() < 0.15:
        r["allowed_weekdays"] = rng.sample(range(1, 8), rng.randint(1, 6))
    if rng.random() < 0.15:
        r["require_verified_hour_table"] = True
    if rng.random() < 0.4:
        r["top_n"] = rng.choice([0, 1, 3, 100, 400, -1, -3, "5", 2.9, True])
    if rng.random() < 0.4:
        r["include_rejected_rows"] = True
    if rng.random() < 0.05:
        r["timezone"] = rng.choice(["UTC", "Etc/GMT-8", "Asia/Ho_Chi_Minh", "Etc/GMT+5"])
    return r


def trach_nhat() -> list[dict | str]:
    """Trạch Nhật: mọi việc, 1901-2100, sát giao tiết, Tết, tháng nhuận, khoảng dài, mọi tùy chọn, đầu vào sai."""
    rng = random.Random(HAT_GIONG)
    viec = _viec_trach_nhat()
    han = list(viec)
    ca: list[dict | str] = []
    dau, cuoi = datetime(1901, 1, 1), datetime(2100, 12, 31)

    # Mọi việc, khoảng ngắn rải 1901-2100; một phần gọi bằng tên tiếng Việt.
    for a in han:
        for _ in range(10):
            t = dau + timedelta(days=rng.randrange((cuoi - dau).days + 1))
            ten = a
            if rng.random() < 0.2:
                ten = rng.choice([viec[a], viec[a].lower(), viec[a].upper(), f"  {viec[a]} "])
            ca.append({"action": ten, **_tn_khoang(rng, t, rng.randrange(15)), **_tn_tuy_chon(rng, a)})

    # Sát giao tiết (tháng tiết lúc 12:00 trưa đổi theo tiết, cả các tiết mốc 春分 夏至 秋分 của 伏, 社).
    with open(REPO / "skills/khk-lich/data/tiet_khi_utc.csv", encoding="utf-8") as f:
        bang = [datetime.strptime(d["utc"], "%Y-%m-%dT%H:%M:%SZ") for d in csv.DictReader(f)]
    bang = [u for u in bang if 1901 <= u.year <= 2100]
    for utc in rng.sample(bang, 520):
        d = (utc + timedelta(hours=7)).replace(hour=0, minute=0, second=0) - timedelta(days=1)
        if d.year < 1901:
            continue
        r = {"action": rng.choice(han), **_tn_khoang(rng, d, 2), "top_n": 10}
        if rng.random() < 0.15:
            r["timezone"] = rng.choice(["UTC", "Etc/GMT-8", "Etc/GMT-9", "Etc/GMT+12", "Etc/GMT-14"])
        ca.append(r)

    # Âm lịch: Tết, mùng 1 các tháng, tháng nhuận (1968-2100), và trước 1968 (không có âm lịch).
    sys.path.insert(0, str(REPO / "skills/khk-tu-vi/scripts"))
    import vn_lunar  # noqa: PLC0415

    for y in rng.sample(range(1968, 2101), 60):
        dd, mm, yy = vn_lunar.lunar_to_solar(1, 1, y)
        ca.append({"action": rng.choice(han), **_tn_khoang(rng, datetime(yy, mm, dd) - timedelta(days=2), 4)})
    for y in rng.sample(range(1968, 2100), 40):
        m = rng.randint(2, 12)
        dd, mm, yy = vn_lunar.lunar_to_solar(1, m, y)
        ca.append({"action": rng.choice(han), **_tn_khoang(rng, datetime(yy, mm, dd) - timedelta(days=1), 2)})
    for d in rng.sample(_ngay_nhuan(), 60):
        ca.append({"action": rng.choice(han), **_tn_khoang(rng, d - timedelta(days=rng.randrange(5)), 6),
                   "top_n": 20})
    for y in (1901, 1920, 1945, 1954, 1967):
        ca.append({"action": rng.choice(han), "start_date": f"{y}-01-28", "end_date": f"{y}-02-08"})

    # Khoảng dài (một năm và tối đa 400 ngày), đầu và cuối phạm vi.
    for s, e in [("1901-01-01", "1902-02-05"), ("2099-11-26", "2100-12-31"), ("2026-01-01", "2027-02-05"),
                 ("1944-06-01", "1945-07-06"), ("1975-01-01", "1975-12-31"), ("2026-12-01", "2026-12-31"),
                 ("2024-01-01", "2024-12-31")]:
        ca.append({"action": rng.choice(han), "start_date": s, "end_date": e, "top_n": rng.choice([5, 400]),
                   "include_rejected_rows": True, **({"people": _tn_nguoi(rng)} if rng.random() < 0.5 else {})})
    ca.append({"action": "嫁娶", "start_date": "2026-01-01", "end_date": "2027-02-05", "require_verified_hour_table": 1,
               "top_n": 400})

    base = {"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-10"}
    # Phạm vi ngày.
    for s, e in [("1900-12-31", "1901-01-02"), ("1901-01-01", "1901-01-01"), ("2100-12-31", "2100-12-31"),
                 ("2100-12-30", "2101-01-01"), ("2026-12-10", "2026-12-01"), ("2026-01-01", "2027-02-06"),
                 ("2026-01-01", "2027-02-05"), ("1800-01-01", "1800-01-02"), ("9999-12-31", "9999-12-31")]:
        ca.append({**base, "start_date": s, "end_date": e})
    # Dạng ngày mà date.fromisoformat của Python 3.13 nhận hoặc không.
    for v in ["20261201", 20261201, 20261201.0, "2026120199", "2026-W49", "2026-W49-3", "2026W493", "2026W49",
              "2026-W53", "2025-W53", "2026-W00", "2026-W49-8", "2026-13-01", "2026-02-30", "26-12-01",
              "2026/12/01", "2026-12-1", " 2026-12-01", "2026-12-01 ", "2026-12-01T00:00", 2026.5, True, None,
              "", "２０２６-12-01", "0000-01-01", "2026-W491"]:
        ca.append({**base, "start_date": v, "end_date": "2026-12-12"})
        ca.append({**base, "start_date": "2026-11-25", "end_date": v})
    ca.append({"action": "嫁娶", "end_date": "2026-12-12"})
    ca.append({"action": "嫁娶", "start_date": "2026-12-12"})
    # Việc.
    for a in [None, "", "  ", 0, False, 123, ["嫁娶"], {"a": 1}, True, "cưới gả", "CƯỚI GẢ", " Cưới gả ",
              "Cưới  gả", "đi chơi", "嫁", " 嫁娶\n", "\x1c嫁娶\x1f", "Cúng Tế", "nhậm chức", "入宅", "Xuất hành"]:
        ca.append({**base, "action": a})
    ca.append({k: v for k, v in base.items() if k != "action"})
    # Người.
    for p in ["abc", {"a": 1}, [1], 5, True, {}, "", [], [{"name": "A"}], [{"year_ganzhi": "庚"}],
              [{"year_ganzhi": " 庚午 "}], [{"benming_ganzhi": "庚午"}], [{"year_ganzhi": None, "benming_ganzhi": "庚午"}],
              [{"year_ganzhi": 12}], [{"year_ganzhi": "X子"}], [{"year_ganzhi": "子X"}], [{"year_ganzhi": "XX"}],
              [{"year_ganzhi": "甲子"}, {"year_ganzhi": "乙"}], [{"year_ganzhi": "甲子"}, "x"], ["x", {"year_ganzhi": "乙"}],
              [{"name": 5, "year_ganzhi": "甲子"}], [{"name": "", "year_ganzhi": "丙午"}],
              [{"name": ["x"], "year_ganzhi": "丙午"}], [{"name": None, "year_ganzhi": "庚子", "from_bat_tu": 1}],
              [{"year_ganzhi": "庚午庚"}], [{"year_ganzhi": ["庚", "午"]}], [{"year_ganzhi": "甲\u3000"}]]:
        ca.append({**base, "people": p})
    for gz in _NGAY_60:
        ca.append({**base, "start_date": "2026-11-01", "end_date": "2026-12-31", "top_n": 100,
                   "people": [{"name": "A", "year_ganzhi": gz}]})
    for gz in ["X午", "甲Y"]:
        ca.append({**base, "start_date": "2026-12-01", "end_date": "2026-12-01", "people": [{"year_ganzhi": gz}]})
    # Tọa nhà.
    for a in ["修造動土", "安牀", "移徙", "興造動土", "嫁娶", "開市", "祭祀", "出行"]:
        for s in [None, {"sitting_branch": "子"}, {"sitting_branch": "子", "facing_branch": "午"},
                  {"sitting_branch": "子", "facing_branch": "X"}, {"sitting_branch": "X"}, {"facing_branch": "午"},
                  {"sitting_branch": "子", "orientation_provenance": None},
                  {"sitting_branch": "子", "orientation_provenance": ""},
                  {"sitting_branch": "子", "orientation_provenance": "X"}, {}, [], 0, "", "abc", [1],
                  {"sitting_branch": ["子"]}, {"sitting_branch": "子", "facing_branch": ["午"]},
                  {"sitting_branch": "X", "facing_branch": ["午"]}, {"sitting_branch": 1},
                  {"sitting_branch": "子", "facing_branch": None}]:
            r = {**base, "action": a}
            if s is not None or rng.random() < 0.5:
                r["site"] = s
            ca.append(r)
    # Ràng buộc của người dùng.
    for f in [["2026-12-03", "2026-12-04"], "2026-12-03", {"2026-12-05": 1}, None, 5, [["x"]], [1, "2026-12-03"],
              [], [{"a": 1}], [True, None, 2.5, "2026-12-07"]]:
        ca.append({**base, "top_n": 20, "forbidden_dates": f})
    for w in [[1, 7], ["6", "7"], "67", "6x", [1.9], [True], [None], None, 5, {"3": 1}, [], [" 3 "], ["3.0"],
              [0, 8, -1], ["1_0"], [[1]], "", [6, "x", None], [None, "x"]]:
        ca.append({**base, "top_n": 20, "allowed_weekdays": w})
    for v in [True, 1, "x", 0, "", [], [0], None, False]:
        ca.append({**base, "start_date": "2026-11-01", "end_date": "2026-12-31", "require_verified_hour_table": v,
                   "top_n": 50})
    for v in ["abc", None, [1], "1_0", " 7 ", -100, 1e3, 0.5, "", "3.5", "+2", "-2", False, {}, 10**30]:
        ca.append({**base, "top_n": v})
    for v in [True, 1, "x", 0, "", None, [], {"a": 1}]:
        ca.append({**base, "include_rejected_rows": v})
    # Múi giờ.
    for tz in ["UTC", "GMT", "Etc/UTC", "Etc/GMT", "Etc/GMT0", "Etc/GMT+0", "Etc/GMT-0", "Etc/Zulu", "Etc/UCT",
               "Etc/Universal", "Etc/Greenwich", "Etc/GMT-7", "Etc/GMT-8", "Etc/GMT+12", "Etc/GMT-14", "Etc/GMT+13",
               "Etc/GMT-15", "Etc/GMT+07", "", "/etc/x", "../x", "a//b", "a/./b", "a/", ".", "..", "Foo/Bar",
               "asia/ho_chi_minh", "Asia/Ho_Chi_Minh ", None, 7, ["UTC"], {"a": 1}]:
        ca.append({**base, "start_date": "1945-02-01", "end_date": "1945-02-07", "timezone": tz})
        ca.append({**base, "start_date": "2026-02-01", "end_date": "2026-02-06", "timezone": tz,
                   "people": [{"year_ganzhi": "X子"}]})
    # Lịch sử múi giờ Asia/Ho_Chi_Minh: quanh các mốc 1906, 1911, 1942, 1945, 1947, 1955, 1959, 1975.
    for s in ["1906-06-25", "1911-04-25", "1942-12-26", "1945-03-10", "1945-08-28", "1947-03-28", "1955-06-26",
              "1959-12-27", "1975-06-08"]:
        ca.append({"action": rng.choice(han), "start_date": s, "end_date": (datetime.strptime(s, "%Y-%m-%d")
                   + timedelta(days=10)).strftime("%Y-%m-%d"), "top_n": 20})
    # Đầu vào không phải object, JSON hỏng.
    ca += ["{", "", "null", "[]", "1", '"x"', "true", "{}", "[1, 2", '{"action":',
           '{"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-03", "top_n": NaN}']
    return ca


CA_MAU["trach-nhat"] = trach_nhat


def trach_nhat_text() -> list[dict | str]:
    """Bản chữ (`--format text`) và `--list-actions` của Trạch Nhật: stdout phải giống từng byte."""
    import json  # noqa: PLC0415

    rng = random.Random(HAT_GIONG + 1)
    han = list(_viec_trach_nhat())
    ca: list[dict | str] = [{"argv": ["--list-actions"], "stdin": ""}, {"argv": [], "stdin": ""},
                            {"argv": ["--input", "-", "--format", "xml"], "stdin": "{}"}]
    text = ["--input", "-", "--format", "text"]
    vao: list[dict | str] = []
    for a in han:
        t = datetime(1901, 1, 1) + timedelta(days=rng.randrange(73000))
        vao.append({"action": a, **_tn_khoang(rng, t, rng.randrange(40)), **_tn_tuy_chon(rng, a)})
    for s, e in [("2026-12-01", "2026-12-31"), ("1960-02-01", "1960-03-15"), ("2025-07-20", "2025-08-31"),
                 ("2023-03-15", "2023-04-30")]:
        vao.append({"action": "嫁娶", "start_date": s, "end_date": e, "top_n": 100,
                    "people": [{"name": "A", "year_ganzhi": "庚午"}, {"year_ganzhi": "甲子"}]})
        vao.append({"action": "祭祀", "start_date": s, "end_date": e, "require_verified_hour_table": True,
                    "top_n": 100})
        vao.append({"action": "修造動土", "start_date": s, "end_date": e, "allowed_weekdays": [6, 7],
                    "forbidden_dates": [s]})
    vao += [{"action": "", "start_date": "2026-12-01", "end_date": "2026-12-31"},
            {"action": "đi chơi", "start_date": "2026-12-01", "end_date": "2026-12-31"},
            {"action": "嫁娶", "start_date": "x", "end_date": "2026-12-31"},
            {"action": "嫁娶", "start_date": "2026-12-31", "end_date": "2026-12-01"},
            {"action": "嫁娶", "start_date": "1900-12-31", "end_date": "1901-01-02"},
            {"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-31", "people": [{"name": "A"}]},
            "[]", "null"]
    for v in vao:
        ca.append({"argv": text, "stdin": v if isinstance(v, str) else json.dumps(v, ensure_ascii=False)})
    return ca


CA_MAU["trach-nhat-text"] = trach_nhat_text
