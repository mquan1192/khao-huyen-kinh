"""Thay thế tối thiểu cho `swisseph` mà engine Trạch Nhật (CURRENT_RUN4204/CALENDAR) cần, dựa trên bảng
tiết khí JPL DE440s của skills/khk-lich.

Engine chỉ dùng kinh độ Mặt Trời để (1) biết đang ở tháng tiết nào lúc 12:00 và (2) tìm thời điểm
Mặt Trời qua 0°, 45°, 90°… bằng chia đôi. Cả hai chỉ phụ thuộc thời điểm qua các mốc 15°, nên nội suy
tuyến tính giữa hai mốc liên tiếp cho đúng tháng và đúng thời điểm giao tiết như bảng JPL (sai số giữa
hai mốc ~0.01°, không ảnh hưởng hai việc trên). Không dùng cho mục đích khác.
"""
from __future__ import annotations

import sys
from bisect import bisect_right
from datetime import datetime, timedelta, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "khk-lich" / "scripts"))
import khk_lich as L  # noqa: E402

SUN = 0
GREG_CAL = 1
version = "KHK_LICH_JPL_DE440S_SHIM_V1"
_JD_UNIX = 2440587.5


def julday(year: int, month: int, day: int, hour: float = 0.0, cal: int = GREG_CAL) -> float:
    base = datetime(year, month, day, tzinfo=timezone.utc) + timedelta(hours=hour)
    return base.timestamp() / 86400 + _JD_UNIX


def _longitude(utc: datetime) -> float:
    terms = L.all_terms()
    stamps = [t.utc for t in terms]
    i = bisect_right(stamps, utc)
    if i == 0 or i >= len(terms):
        raise L.LichError("YEAR_OUT_OF_RANGE", "ngoài bảng tiết khí 1900-2101")
    a, b = terms[i - 1], terms[i]
    frac = (utc - a.utc).total_seconds() / (b.utc - a.utc).total_seconds()
    return (a.longitude + 15.0 * frac) % 360.0


def calc_ut(jd: float, body: int, flags: int = 0):
    if body != SUN:
        raise NotImplementedError("shim chỉ hỗ trợ Mặt Trời")
    utc = datetime.fromtimestamp((jd - _JD_UNIX) * 86400, tz=timezone.utc)
    return (_longitude(utc), 0.0, 1.0, 0.0, 0.0, 0.0), flags
