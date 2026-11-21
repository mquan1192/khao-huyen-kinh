"""Sinh bảng 24 tiết khí 1900-2101 (UTC) từ lịch thiên văn JPL DE440s.

Chỉ chạy khi cần tạo lại `data/tiet_khi_utc.csv`; skill và test KHÔNG cần công cụ này.

    python -m venv /tmp/v && /tmp/v/bin/pip install skyfield==1.55
    curl -O https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/de440s.bsp
    /tmp/v/bin/python tools/gen_tiet_khi.py de440s.bsp data/tiet_khi_utc.csv

Định nghĩa: thời điểm kinh độ hoàng đạo biểu kiến địa tâm của Mặt Trời (hoàng đạo và
xuân phân thực của ngày, có quang sai và chương động) vượt qua bội số của 15°.
ΔT lấy theo bảng mặc định của Skyfield.
"""
import csv
import sys

from skyfield.api import load
from skyfield.framelib import ecliptic_frame
from skyfield.searchlib import find_discrete

FIRST_YEAR, LAST_YEAR = 1900, 2101


def main(eph_path: str, out_path: str) -> int:
    ts = load.timescale()
    eph = load(eph_path)
    earth, sun = eph["earth"], eph["sun"]

    def sector(t):
        _, lon, _ = earth.at(t).observe(sun).apparent().frame_latlon(ecliptic_frame)
        return (lon.degrees // 15).astype(int) % 24

    sector.step_days = 7
    times, values = find_discrete(ts.utc(FIRST_YEAR - 1, 12, 1), ts.utc(LAST_YEAR + 1, 1, 31), sector)
    rows = 0
    with open(out_path, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["longitude_deg", "utc"])
        for t, v in zip(times, values):
            stamp = t.utc_strftime("%Y-%m-%dT%H:%M:%SZ")
            if FIRST_YEAR <= int(stamp[:4]) <= LAST_YEAR:
                w.writerow([int(v) * 15, stamp])
                rows += 1
    return rows


if __name__ == "__main__":
    print(main(sys.argv[1], sys.argv[2]))
