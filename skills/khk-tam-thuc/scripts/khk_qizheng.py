"""KHK Thất Chính Tứ Dư: vị trí 七政 và 羅 計 孛 trên hoàng đạo, 二十八宿 và 十二次.

Không có trong engine KHK; engine chặn vì thiếu hệ tọa độ truyền thống. Phần này dựng một hệ cụ thể,
ghi rõ từng lựa chọn (profile) để không lẫn với "Thất Chính truyền thống" nói chung:

- 七政: kinh độ hoàng đạo biểu kiến địa tâm, hoàng đạo và xuân phân thực của ngày, bảng hằng ngày 00:00 UT
  1920–2080 sinh từ JPL DE440s (tools/gen_qizheng_tables.py), nội suy Lagrange 4 điểm.
- 羅睺, 計都: giao điểm trung bình của quỹ đạo Mặt Trăng (Meeus, Astronomical Algorithms ch. 47).
  Tên gọi theo hai quy ước (钮卫星 qua Wikipedia 七政四餘/計都): từ cuối Đường–Tống 羅=降交 計=升交;
  từ 湯若望 (Thanh) 羅=升交 計=降交. Mặc định TANG_SONG_MING (quy ước của sách luận đời Minh trở về trước).
- 月孛: viễn điểm trung bình của quỹ đạo Mặt Trăng (Meeus ch. 47, cận điểm + 180°).
- 紫氣: chặn. Chỉ biết chu kỳ ~28 năm; chưa có điểm gốc kiểm được trong hệ tọa độ này.
- 二十八宿: theo 距星 đời Minh–Thanh (奎宿二 觜宿二 參宿三, Wikipedia 二十八宿 dẫn 冯时 2013), kinh độ
  hoàng đạo của ngày (bảng 10 năm 1900–2100). Mỗi tú tính từ 距星 của nó tới 距星 kế tiếp theo kinh độ.
- 十二次: chia hoàng đạo nhiệt đới 30°, 星紀 = 丑 = 摩羯 bắt đầu ở Đông chí 270° (Wikipedia 十二次).
- Cung theo độ tú của sách (cung_sach): 張果星宗, 星學大成, 星命總括 đều chia mười hai cung theo độ của hai mươi
  tám tú; con số gốc là bảng 黃道十二次宿度 của Thụ Thời lịch (元史 卷五十四: 斗三度七十六分八十五秒 入星紀 辰在丑 …).
  Ranh gắn với sao nên trôi theo tuế sai; xem CUNG_SACH và tools/gen_cung_do.py (sources/doi_chieu.yaml, tc_cung_do).
"""
from __future__ import annotations

import csv
import gzip
import io
import math
from bisect import bisect_right
from datetime import date, datetime, timedelta, timezone
from functools import lru_cache
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "data"
DAILY = DATA / "qizheng_daily_lon.csv.gz"
JUXING = DATA / "juxing_lon.csv"
FIRST_DAY, LAST_DAY = date(1920, 1, 1), date(2080, 12, 31)

BODIES = ("SUN", "MOON", "MERCURY", "VENUS", "MARS", "JUPITER", "SATURN")
BODY_HAN = {"SUN": "太陽", "MOON": "太陰", "MERCURY": "水星", "VENUS": "金星", "MARS": "火星", "JUPITER": "木星",
            "SATURN": "土星", "ASC_NODE": "升交點", "DESC_NODE": "降交點", "APOGEE": "月孛"}
BODY_VI = {"SUN": "Thái Dương", "MOON": "Thái Âm", "MERCURY": "Thủy tinh", "VENUS": "Kim tinh", "MARS": "Hỏa tinh",
           "JUPITER": "Mộc tinh", "SATURN": "Thổ tinh"}
LUOJI_PROFILES = {
    "TANG_SONG_MING": {"羅睺": "DESC_NODE", "計都": "ASC_NODE",
                       "note": "từ cuối Đường–Tống: 羅睺 = giao điểm giáng (交初), 計都 = giao điểm thăng (交中)"},
    "QING_SHIXIAN": {"羅睺": "ASC_NODE", "計都": "DESC_NODE",
                     "note": "theo 湯若望 (Thanh): 羅睺 = giao điểm thăng, 計都 = giao điểm giáng"},
}
DEFAULT_LUOJI_PROFILE = "TANG_SONG_MING"
CI = [("星紀", "丑", "摩羯"), ("玄枵", "子", "寶瓶"), ("娵訾", "亥", "雙魚"), ("降婁", "戌", "白羊"), ("大梁", "酉", "金牛"),
      ("實沈", "申", "雙子"), ("鶉首", "未", "巨蟹"), ("鶉火", "午", "獅子"), ("鶉尾", "巳", "室女"), ("壽星", "辰", "天秤"),
      ("大火", "卯", "天蠍"), ("析木", "寅", "人馬")]
# Ranh mười hai cung theo sách: (chi, tú, độ cổ trong tú theo 元史 卷五十四 黃道十二次宿度, kinh độ hoàng đạo năm 1281).
# Cột cuối sinh bằng tools/gen_cung_do.py: lấy 距星 của tú ở xích đạo năm 1281, hạ theo vòng giờ xuống hoàng đạo
# (cách đo 黃道宿度 của Thụ Thời lịch), cộng độ cổ × 360/365,25. Mười hai ranh này cách đều nhau 30° ± 0,2° theo
# xích kinh năm 1281, đúng như sách chia đều mười hai thứ trên xích đạo (test kiểm).
CUNG_SACH_EPOCH = 1281.0
CUNG_SACH = [("丑", "斗", 3.7685, 273.856), ("子", "女", 2.0638, 301.946), ("亥", "危", 12.6491, 332.201),
             ("戌", "奎", 1.7363, 4.390), ("酉", "胃", 3.7456, 36.438), ("申", "畢", 6.8805, 65.797),
             ("未", "井", 8.3494, 93.530), ("午", "柳", 3.8680, 121.557), ("巳", "張", 15.2606, 151.804),
             ("辰", "軫", 10.0797, 184.271), ("卯", "氐", 1.1452, 216.350), ("寅", "尾", 3.0115, 245.996)]
BRANCH_VI = dict(zip("子丑寅卯辰巳午未申酉戌亥", ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]))
NEAR_BOUNDARY_DEG = 0.8  # các sách chép tròn độ, lệch nhau tới gần một độ cổ (斗三 và 斗四)

XIU_VI = {"角": "Giác", "亢": "Cang", "氐": "Đê", "房": "Phòng", "心": "Tâm", "尾": "Vĩ", "箕": "Cơ", "斗": "Đẩu",
          "牛": "Ngưu", "女": "Nữ", "虛": "Hư", "危": "Nguy", "室": "Thất", "壁": "Bích", "奎": "Khuê", "婁": "Lâu",
          "胃": "Vị", "昴": "Mão", "畢": "Tất", "觜": "Chủy", "參": "Sâm", "井": "Tỉnh", "鬼": "Quỷ", "柳": "Liễu",
          "星": "Tinh", "張": "Trương", "翼": "Dực", "軫": "Chẩn"}


class QizhengError(Exception):
    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code, self.message = code, message


@lru_cache(maxsize=1)
def _daily() -> list[list[float]]:
    with gzip.open(DAILY, "rt", newline="") as f:
        r = csv.reader(f)
        head = next(r)
        if head[1:] != list(BODIES):
            raise QizhengError("TABLE_HEADER_INVALID", "bảng thất chính sai cột")
        return [[float(x) for x in row[1:]] for row in r]


@lru_cache(maxsize=1)
def _juxing() -> tuple[list[int], list[str], list[list[float]]]:
    with open(JUXING, newline="", encoding="utf-8") as f:
        r = csv.reader(f)
        head = next(r)
        rows = [[float(x) for x in row] for row in r]
    return [int(x[0]) for x in rows], head[1:], [x[1:] for x in rows]


def _unwrap(vals: list[float]) -> list[float]:
    out = [vals[0]]
    for v in vals[1:]:
        d = (v - out[-1] + 180) % 360 - 180
        out.append(out[-1] + d)
    return out


def body_longitudes(utc: datetime) -> dict[str, float]:
    if utc.tzinfo is None:
        raise QizhengError("UTC_REQUIRED", "cần thời điểm có múi giờ")
    u = utc.astimezone(timezone.utc)
    day0 = datetime(FIRST_DAY.year, FIRST_DAY.month, FIRST_DAY.day, tzinfo=timezone.utc)
    x = (u - day0).total_seconds() / 86400.0
    tab = _daily()
    i = int(math.floor(x))
    if i < 1 or i + 2 >= len(tab):
        raise QizhengError("DATE_OUT_OF_RANGE", f"Thất Chính chỉ có bảng {FIRST_DAY.year + 0}–{LAST_DAY.year} (bỏ ngày đầu/cuối)")
    f = x - i
    out = {}
    for k, name in enumerate(BODIES):
        p = _unwrap([tab[i + j][k] for j in (-1, 0, 1, 2)])
        # Lagrange 4 điểm tại t = -1, 0, 1, 2
        t = f
        v = (p[0] * (-(t) * (t - 1) * (t - 2) / 6) + p[1] * ((t + 1) * (t - 1) * (t - 2) / 2)
             + p[2] * (-(t + 1) * t * (t - 2) / 2) + p[3] * ((t + 1) * t * (t - 1) / 6))
        out[name] = v % 360
    # tốc độ (độ/ngày) để biết thuận/nghịch hành
    return out


def body_speeds(utc: datetime) -> dict[str, float]:
    a = body_longitudes(utc - timedelta(hours=6))
    b = body_longitudes(utc + timedelta(hours=6))
    return {k: ((b[k] - a[k] + 180) % 360 - 180) * 2 for k in BODIES}


def _jc(utc: datetime) -> float:
    jd = utc.astimezone(timezone.utc).timestamp() / 86400.0 + 2440587.5
    return (jd + 69.0 / 86400.0 - 2451545.0) / 36525.0  # ΔT ~69 s, ảnh hưởng < 0,0001°


def mean_node(utc: datetime) -> float:
    T = _jc(utc)
    return (125.0445479 - 1934.1362891 * T + 0.0020754 * T ** 2 + T ** 3 / 467441 - T ** 4 / 60616000) % 360


def mean_apogee(utc: datetime) -> float:
    T = _jc(utc)
    perigee = 83.3532465 + 4069.0137287 * T - 0.0103200 * T ** 2 - T ** 3 / 80053 + T ** 4 / 18999000
    return (perigee + 180.0) % 360


def juxing_of_year(year_float: float) -> dict[str, float]:
    years, names, rows = _juxing()
    if not (years[0] <= year_float <= years[-1]):
        raise QizhengError("DATE_OUT_OF_RANGE", "ngoài bảng 距星")
    i = min(bisect_right(years, year_float) - 1, len(years) - 2)
    f = (year_float - years[i]) / (years[i + 1] - years[i])
    return {n: (a + ((b - a + 180) % 360 - 180) * f) % 360 for n, a, b in zip(names, rows[i], rows[i + 1])}


def mansion(lon: float, jx: dict[str, float]) -> dict:
    order = sorted(jx.items(), key=lambda kv: kv[1])
    lons = [v for _, v in order]
    i = bisect_right(lons, lon) - 1  # -1 → tú cuối cùng (vượt 0°)
    name, start = order[i]
    nxt = order[(i + 1) % len(order)][1]
    width = (nxt - start) % 360
    return {"xiu": name, "vi": XIU_VI[name], "degree_in": round((lon - start) % 360, 2), "width": round(width, 2)}


def ci_of(lon: float) -> dict:
    k = int(((lon - 270) % 360) // 30)
    c, br, sign = CI[k]
    return {"ci": c, "branch": br, "sign": sign + "宮", "degree_in": round((lon - 270) % 30, 2)}


def _precession_deg(year_float: float) -> float:
    """Tuế sai chung theo kinh độ (IAU 2006), tính từ J2000, đơn vị độ."""
    t = (year_float - 2000.0) / 100.0
    return (5028.796195 * t + 1.1054348 * t * t) / 3600.0


def cung_sach(lon: float, year_float: float) -> dict:
    """Cung theo độ tú của sách. lon: kinh độ hoàng đạo của ngày; ranh trôi theo tuế sai từ năm 1281."""
    shift = _precession_deg(year_float) - _precession_deg(CUNG_SACH_EPOCH)
    starts = [(b, x, d, (l0 + shift) % 360) for b, x, d, l0 in CUNG_SACH]
    k = max(range(12), key=lambda i: -((lon - starts[i][3]) % 360))  # ranh gần nhất phía sau
    b, x, d, start = starts[k]
    into = (lon - start) % 360
    left = (starts[(k + 1) % 12][3] - lon) % 360
    return {"branch": b, "branch_vi": BRANCH_VI[b], "from_xiu": x, "from_xiu_vi": XIU_VI[x], "from_degree_co": d,
            "degree_in": round(into, 2), "near_boundary": min(into, left) < NEAR_BOUNDARY_DEG,
            "basis": "SIDEREAL_SHOUSHI_HUANGDAO_XIUDU_1281"}


def chart(utc: datetime, luoji_profile: str) -> dict:
    if luoji_profile not in LUOJI_PROFILES:
        raise QizhengError("LUOJI_PROFILE_REQUIRED", "cần chọn quy ước tên 羅睺/計都")
    lon = body_longitudes(utc)
    spd = body_speeds(utc)
    asc = mean_node(utc)
    pts = {**lon, "ASC_NODE": asc, "DESC_NODE": (asc + 180) % 360, "APOGEE": mean_apogee(utc)}
    year_f = utc.year + (utc.timetuple().tm_yday - 1) / 365.25
    jx = juxing_of_year(year_f)
    prof = LUOJI_PROFILES[luoji_profile]
    names = {**{b: BODY_HAN[b] for b in BODIES}, prof["羅睺"]: "羅睺", prof["計都"]: "計都", "APOGEE": "月孛"}
    rows = []
    for key in (*BODIES, "ASC_NODE", "DESC_NODE", "APOGEE"):
        L = pts[key]
        row = {"key": key, "han": names[key], "longitude": round(L, 4), "ci": ci_of(L), "cung_sach": cung_sach(L, year_f),
               "mansion": mansion(L, jx)}
        if key in BODIES:
            row["vi"] = BODY_VI[key]
            row["speed_deg_per_day"] = round(spd[key], 4)
            row["retrograde"] = spd[key] < 0
        else:
            row["astronomy"] = BODY_HAN[key] + (" trung bình" if key != "APOGEE" else " (viễn điểm trung bình)")
        rows.append(row)
    order = [n for n, _ in sorted(jx.items(), key=lambda kv: kv[1])]
    canon = list(XIU_VI)
    start = order.index("角")
    seq = order[start:] + order[:start]
    return {"bodies": rows, "luoji_profile": luoji_profile, "luoji_note": prof["note"],
            "mansion_order_of_date": seq, "mansion_order_matches_canon": seq == canon}
