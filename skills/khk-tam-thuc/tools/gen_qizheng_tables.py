"""Sinh hai bảng cho Thất Chính (chỉ chạy khi cần tạo lại; skill và test KHÔNG cần công cụ này).

1. data/qizheng_daily_lon.csv.gz: kinh độ hoàng đạo biểu kiến địa tâm (hoàng đạo và xuân phân thực
   của ngày) của 日 月 水 金 火 木 土 lúc 00:00 UT mỗi ngày 1920-01-01..2080-12-31, từ JPL DE440s (Skyfield 1.55).
2. data/juxing_lon.csv: kinh độ hoàng đạo biểu kiến của 28 距星 mỗi 10 năm 1900..2100, tính bằng
   pyswisseph 2.10 với file sefstars.txt của Swiss Ephemeris (vị trí ICRS J2000 + chuyển động riêng);
   35 Ari và θ Cnc không có trong file nên thêm từ infobox Wikipedia (Hipparcos van Leeuwen 2007 / Gaia DR3).

    /tmp/v/bin/pip install skyfield==1.55 pyswisseph==2.10.3.2
    /tmp/v/bin/python tools/gen_qizheng_tables.py de440s.bsp stars_dir data/
"""
import csv
import gzip
import sys
from datetime import date, timedelta

FIRST, LAST = date(1920, 1, 1), date(2080, 12, 31)
BODIES = [("SUN", "sun"), ("MOON", "moon"), ("MERCURY", "mercury"), ("VENUS", "venus"),
          ("MARS", "mars barycenter"), ("JUPITER", "jupiter barycenter"), ("SATURN", "saturn barycenter")]
JUXING = [("角", "alVir"), ("亢", "kaVir"), ("氐", "al-2Lib"), ("房", "piSco"), ("心", "siSco"), ("尾", "mu-1Sco"),
          ("箕", "gaSgr"), ("斗", "phSgr"), ("牛", "beCap"), ("女", "epAqr"), ("虛", "beAqr"), ("危", "alAqr"),
          ("室", "alPeg"), ("壁", "gaPeg"), ("奎", "zeAnd"), ("婁", "beAri"), ("胃", "35Ari"), ("昴", "17Tau"),
          ("畢", "epTau"), ("觜", "ph-1Ori"), ("參", "deOri"), ("井", "muGem"), ("鬼", "thCnc"), ("柳", "deHya"),
          ("星", "alHya"), ("張", "up-1Hya"), ("翼", "alCrt"), ("軫", "gaCrv")]
EXTRA_STARS = (
    "Weisu        ,35Ari,ICRS,02,43,27.11185,+27,42,25.7233,2.06,-10.37,0,9.51,4.66,+27, 0\n"
    "Guisu        ,thCnc,ICRS,08,31,35.730,+18,05,39.91,-59.639,-56.615,0,7.5577,5.35,+18, 0\n"
)


def planets(eph_path: str, out_path: str) -> None:
    from skyfield.api import load
    from skyfield.framelib import ecliptic_frame
    ts = load.timescale()
    eph = load(eph_path)
    earth = eph["earth"]
    days = (LAST - FIRST).days + 1
    t = ts.utc(FIRST.year, FIRST.month, [FIRST.day + i for i in range(days)])
    cols = []
    for _, key in BODIES:
        _, lon, _ = earth.at(t).observe(eph[key]).apparent().frame_latlon(ecliptic_frame)
        cols.append(lon.degrees)
    with gzip.open(out_path, "wt", newline="", compresslevel=9) as f:
        w = csv.writer(f)
        w.writerow(["date"] + [b for b, _ in BODIES])
        for i in range(days):
            w.writerow([(FIRST + timedelta(days=i)).isoformat()] + [f"{c[i] % 360:.5f}" for c in cols])


def juxing(stars_dir: str, out_path: str) -> None:
    import os
    import swisseph as swe
    path = os.path.join(stars_dir, "sefstars.txt")
    with open(path, encoding="latin-1") as f:
        text = f.read()
    if ",35Ari," not in text:
        with open(path, "a", encoding="latin-1") as f:
            f.write(EXTRA_STARS)
    swe.set_ephe_path(stars_dir)
    with open(out_path, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["year"] + [h for h, _ in JUXING])
        for y in range(1900, 2101, 10):
            jd = swe.julday(y, 1, 1, 0.0)
            w.writerow([y] + [f"{swe.fixstar2_ut(',' + n, jd)[0][0]:.5f}" for _, n in JUXING])


if __name__ == "__main__":
    eph, stars, out = sys.argv[1:4]
    planets(eph, f"{out}/qizheng_daily_lon.csv.gz")
    juxing(stars, f"{out}/juxing_lon.csv")
