"""KHK lịch dùng chung: 24 tiết khí, tháng tiết, tứ trụ (Bát Tự) và khoảng cách tới tiết.

Profile: KHK_LICH_TIET_KHI_JPL_V1.

- Tiết khí đọc từ `data/tiet_khi_utc.csv` (JPL DE440s, xem data/PROVENANCE.md). Không tính
  xấp xỉ lúc chạy, nên kết quả lặp lại được và kiểm được bằng checksum.
- Mọi phép so sánh với tiết làm trên giờ UTC tuyệt đối; múi giờ chỉ dùng để đổi giờ sinh.
- Fail-closed: ngoài 1900-2101, thiếu múi giờ cho năm trước 1976, sinh 23:xx mà chưa
  chọn quy tắc giờ Tý muộn, đều trả lỗi chứ không đoán.

Chỉ thư viện chuẩn Python 3.10+.
"""
from __future__ import annotations

import csv
import hashlib
from bisect import bisect_right
from dataclasses import dataclass
from datetime import date, datetime, timedelta, timezone
from functools import lru_cache
from pathlib import Path

PROFILE_ID = "KHK_LICH_TIET_KHI_JPL_V1"
DATA_FILE = Path(__file__).resolve().parents[1] / "data" / "tiet_khi_utc.csv"
DATA_SHA256 = "2036ee093727af6377925cb7db5d958b36021ae4f7d4efa3d2fa32889773e518"
MIN_YEAR, MAX_YEAR = 1900, 2101
# Trước mốc này múi giờ dân sự Việt Nam từng khác UTC+7 theo vùng và giai đoạn
# (miền Nam dùng UTC+8 tới 1975). Người dùng phải nói rõ múi giờ. (Giả định cần xác nhận
# chi tiết từng giai đoạn; module chỉ đòi khai báo, không tự suy.)
DEFAULT_TZ_FROM_YEAR = 1976
DEFAULT_UTC_OFFSET = 7.0

STEMS = "甲乙丙丁戊己庚辛壬癸"
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
STEMS_VI = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"]
BRANCHES_VI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]

# Kinh độ hoàng đạo -> (Hán, Việt). 12 "tiết" (節) ở 315, 345, 15, ... ; 12 "khí" (中氣) xen giữa.
TERMS = {
    315: ("立春", "Lập Xuân"), 330: ("雨水", "Vũ Thủy"), 345: ("驚蟄", "Kinh Trập"),
    0: ("春分", "Xuân Phân"), 15: ("清明", "Thanh Minh"), 30: ("穀雨", "Cốc Vũ"),
    45: ("立夏", "Lập Hạ"), 60: ("小滿", "Tiểu Mãn"), 75: ("芒種", "Mang Chủng"),
    90: ("夏至", "Hạ Chí"), 105: ("小暑", "Tiểu Thử"), 120: ("大暑", "Đại Thử"),
    135: ("立秋", "Lập Thu"), 150: ("處暑", "Xử Thử"), 165: ("白露", "Bạch Lộ"),
    180: ("秋分", "Thu Phân"), 195: ("寒露", "Hàn Lộ"), 210: ("霜降", "Sương Giáng"),
    225: ("立冬", "Lập Đông"), 240: ("小雪", "Tiểu Tuyết"), 255: ("大雪", "Đại Tuyết"),
    270: ("冬至", "Đông Chí"), 285: ("小寒", "Tiểu Hàn"), 300: ("大寒", "Đại Hàn"),
}
JIE_LONGITUDES = frozenset((315 + 30 * i) % 360 for i in range(12))


class LichError(ValueError):
    """Lỗi có mã, để skill báo lại cho người dùng thay vì đoán."""

    def __init__(self, code: str, message: str):
        super().__init__(f"{code}: {message}")
        self.code = code


@dataclass(frozen=True)
class SolarTerm:
    longitude: int
    utc: datetime

    @property
    def name_han(self) -> str:
        return TERMS[self.longitude][0]

    @property
    def name_vi(self) -> str:
        return TERMS[self.longitude][1]

    @property
    def is_jie(self) -> bool:
        return self.longitude in JIE_LONGITUDES

    def local(self, utc_offset: float) -> datetime:
        return self.utc.astimezone(timezone(timedelta(hours=utc_offset)))

    def to_dict(self, utc_offset: float) -> dict:
        return {"longitude_deg": self.longitude, "han": self.name_han, "vi": self.name_vi,
                "is_jie": self.is_jie, "utc": self.utc.strftime("%Y-%m-%dT%H:%M:%SZ"),
                "local": self.local(utc_offset).strftime("%Y-%m-%d %H:%M:%S")}


@lru_cache(maxsize=1)
def _table() -> tuple[tuple[SolarTerm, ...], tuple[datetime, ...]]:
    raw = DATA_FILE.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != DATA_SHA256:
        raise LichError("DATA_CHECKSUM_MISMATCH", f"{DATA_FILE.name} sha256={digest}")
    rows = list(csv.DictReader(raw.decode("utf-8").splitlines()))
    terms = tuple(SolarTerm(int(r["longitude_deg"]),
                            datetime.strptime(r["utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc))
                  for r in rows)
    return terms, tuple(t.utc for t in terms)


def all_terms() -> tuple[SolarTerm, ...]:
    return _table()[0]


def terms_in_year(year: int) -> list[SolarTerm]:
    """24 tiết khí có thời điểm UTC rơi vào năm dương lịch `year`."""
    if not MIN_YEAR <= year <= MAX_YEAR:
        raise LichError("YEAR_OUT_OF_RANGE", f"{year} ngoài {MIN_YEAR}-{MAX_YEAR}")
    return [t for t in all_terms() if t.utc.year == year]


def to_utc(local: datetime, utc_offset: float | None) -> tuple[datetime, float]:
    """Đổi giờ địa phương (naive) sang UTC. Năm trước 1976 bắt buộc khai múi giờ."""
    if local.tzinfo is not None:
        raise LichError("NAIVE_LOCAL_TIME_REQUIRED", "truyền giờ địa phương không kèm tzinfo, cùng utc_offset")
    if utc_offset is None:
        if local.year < DEFAULT_TZ_FROM_YEAR:
            raise LichError("UTC_OFFSET_REQUIRED",
                            f"sinh trước {DEFAULT_TZ_FROM_YEAR}: múi giờ Việt Nam từng khác UTC+7, cần khai rõ")
        utc_offset = DEFAULT_UTC_OFFSET
    if not -12 <= utc_offset <= 14:
        raise LichError("UTC_OFFSET_INVALID", str(utc_offset))
    utc = (local - timedelta(hours=utc_offset)).replace(tzinfo=timezone.utc)
    if not (datetime(MIN_YEAR, 2, 20, tzinfo=timezone.utc) <= utc <= datetime(MAX_YEAR, 12, 1, tzinfo=timezone.utc)):
        raise LichError("YEAR_OUT_OF_RANGE", f"chỉ hỗ trợ khoảng {MIN_YEAR}-02-20 tới {MAX_YEAR}-12-01")
    return utc, utc_offset


def jie_around(utc: datetime) -> tuple[SolarTerm, SolarTerm]:
    """(tiết gần nhất đã qua, tiết kế tiếp) — chỉ 12 tiết 節, không tính trung khí."""
    jie = [t for t in all_terms() if t.is_jie]
    stamps = [t.utc for t in jie]
    i = bisect_right(stamps, utc)
    if i == 0 or i >= len(jie):
        raise LichError("YEAR_OUT_OF_RANGE", "không có tiết bao quanh thời điểm này trong bảng")
    return jie[i - 1], jie[i]


def _ganzhi(index: int) -> dict:
    s, b = index % 10, index % 12
    return {"han": STEMS[s] + BRANCHES[b], "vi": f"{STEMS_VI[s]} {BRANCHES_VI[b]}",
            "stem": STEMS[s], "branch": BRANCHES[b], "index60": index % 60}


def _cycle_index(stem: int, branch: int) -> int:
    return next(i for i in range(60) if i % 10 == stem and i % 12 == branch)


def _jdn(d: date) -> int:
    return d.toordinal() + 1721425


def four_pillars(local: datetime, utc_offset: float | None = None, late_zi_rule: str | None = None) -> dict:
    """Tứ trụ theo tiết khí.

    - Trụ năm đổi tại Lập Xuân; trụ tháng đổi tại mỗi tiết 節 (Ngũ Hổ Độn);
      trụ giờ theo Ngũ Thử Độn; trụ ngày theo ngày dân sự địa phương (JDN+49) mod 60.
    - Sinh 23:00-23:59 phải chọn `late_zi_rule`:
        "next_day": trụ ngày tính sang ngày hôm sau (Tý giờ mở đầu ngày mới).
        "same_day": trụ ngày giữ ngày dân sự (phái 早晚子時); can giờ Tý vẫn theo can ngày hôm sau.
    - Giờ là giờ đồng hồ, chưa hiệu chỉnh giờ Mặt Trời thực (chưa hỗ trợ, ghi trong output).
    """
    utc, offset = to_utc(local, utc_offset)
    if local.hour == 23 and late_zi_rule not in ("next_day", "same_day"):
        raise LichError("LATE_ZI_RULE_REQUIRED", "giờ từ 23:00 tới 23:59: cần chọn tính sang hôm sau (next_day) hoặc giữ ngày cũ (same_day)")

    # Năm: số Lập Xuân đã qua.
    prev_jie, next_jie = jie_around(utc)
    lichun = [t for t in all_terms() if t.longitude == 315 and t.utc <= utc][-1]
    year_num = lichun.utc.year
    year_idx = (year_num - 4) % 60

    # Tháng: tiết 315 = tháng Dần (寅) ... ; can tháng theo can năm (Ngũ Hổ Độn).
    month_branch = (2 + ((prev_jie.longitude - 315) % 360) // 30) % 12
    first_month_stem = ((year_idx % 10) % 5 * 2 + 2) % 10  # 甲己->丙, 乙庚->戊, ...
    month_stem = (first_month_stem + (month_branch - 2) % 12) % 10
    month_idx = _cycle_index(month_stem, month_branch)

    # Ngày và giờ.
    civil = local.date()
    hour_branch = ((local.hour + 1) // 2) % 12
    late_zi = local.hour == 23
    day_date = civil + timedelta(days=1) if (late_zi and late_zi_rule == "next_day") else civil
    day_idx = (_jdn(day_date) + 49) % 60
    stem_day_for_hour = (_jdn(civil + timedelta(days=1)) + 49) % 10 if late_zi else day_idx % 10
    hour_stem = (stem_day_for_hour % 5 * 2 + hour_branch) % 10
    hour_idx = _cycle_index(hour_stem, hour_branch)

    return {
        "profile": PROFILE_ID,
        "input": {"local": local.strftime("%Y-%m-%d %H:%M"), "utc_offset": offset,
                  "late_zi_rule": late_zi_rule if late_zi else None},
        "utc": utc.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "pillars": {"year": _ganzhi(year_idx), "month": _ganzhi(month_idx),
                    "day": _ganzhi(day_idx), "hour": _ganzhi(hour_idx)},
        "year_polarity": "YANG" if year_idx % 2 == 0 else "YIN",
        "jie": {"previous": prev_jie.to_dict(offset), "next": next_jie.to_dict(offset)},
        "boundaries": {"true_solar_time": "NOT_APPLIED", "data_sha256": DATA_SHA256,
                       "rule_type": "TRADITIONAL_RULE", "predictive_claim": False},
    }


def days_to_relevant_jie(local: datetime, sex: str, utc_offset: float | None = None) -> dict:
    """Số ngày (có phần lẻ) từ giờ sinh tới tiết liên quan để khởi đại vận.

    Thuận (dương nam, âm nữ) đếm tới tiết kế tiếp; nghịch đếm lùi về tiết vừa qua.
    Kết quả cấp đúng đầu vào `days_to_relevant_jie` của engine
    YUANHAI_DAYUN_START_K2 (dayun_start_k2.start_age). Không làm tròn.
    """
    sx = sex.upper()
    if sx not in ("MALE", "FEMALE"):
        raise LichError("SEX_INVALID", "MALE hoặc FEMALE")
    utc, offset = to_utc(local, utc_offset)
    prev_jie, next_jie = jie_around(utc)
    lichun = [t for t in all_terms() if t.longitude == 315 and t.utc <= utc][-1]
    yang = (lichun.utc.year - 4) % 2 == 0
    forward = (yang and sx == "MALE") or (not yang and sx == "FEMALE")
    target = next_jie if forward else prev_jie
    days = abs((target.utc - utc).total_seconds()) / 86400.0
    return {"profile": PROFILE_ID, "direction": "FORWARD" if forward else "REVERSE",
            "year_polarity": "YANG" if yang else "YIN", "days_to_relevant_jie": days,
            "relevant_jie": target.to_dict(offset)}
