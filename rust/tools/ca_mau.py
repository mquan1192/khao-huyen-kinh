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
