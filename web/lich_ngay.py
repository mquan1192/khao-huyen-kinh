"""Lịch một ngày cho thẻ "Lịch" của dashboard (QHome): âm lịch, can chi, hoàng đạo hay hắc đạo, trực, việc nên làm
và kiêng theo sách, hướng Hỷ thần, Tài thần, Phúc thần, nạp âm, kèm hoàng đạo hay hắc đạo của ngày mai.

Không có dữ liệu cá nhân, nên GET /api/lich-ngay không cần mã truy cập. Mô-đun không tự đặt quy tắc chọn ngày:
- âm lịch, can chi, nạp âm, trực, thần hoàng đạo hay hắc đạo của ngày: lấy nguyên từ Lịch vạn niên (lich_thang.py),
  cùng một nguồn với trang Lịch của KHK;
- việc nên làm (Hợp) và kiêng (Kỵ): engine Trạch Nhật (Hiệp Kỷ quyển 11 用事) chạy cho từng việc trong VIEC; Hợp là
  việc có nghi khớp mà không có kỵ khớp (action_state YI), Kỵ là việc chỉ có kỵ khớp (JI). Việc vừa nghi vừa kỵ
  (BOTH) engine để "cần xem lại", nên không xếp vào bên nào;
- hướng Hỷ thần: Hiệp Kỷ quyển 7 (喜神) và Ngọc Hạp Ký (喜神方位歌), hai sách chép như nhau;
- hướng Tài thần, Phúc thần: Ngọc Hạp Ký (財神方位歌, 福神方位歌); Hiệp Kỷ không chép, nên ghi là tục lịch (FOLK_CUSTOM);
- nghĩa của trực: Hiệp Kỷ quyển 4 (建除十二神, lời 考原); nghĩa của hoàng đạo, hắc đạo: Hiệp Kỷ quyển 7 (神樞經).

Kết quả không đổi trong một ngày (giờ Việt Nam), nên máy chủ nhớ theo ngày; mỗi tháng engine chạy một lần cho mỗi việc.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import threading
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timedelta, timezone
from typing import Any, Callable

import khk_api as A
import lich_thang as L

SCHEMA = "KHK_LICH_NGAY_V1"
UTC_OFFSET = 7.0
STEMS = "甲乙丙丁戊己庚辛壬癸"
CACHE_DAYS = 4
CACHE_MONTHS = 3
WORKERS = 4

# Việc thường ngày, theo thứ tự hiện trên thẻ (Hợp, Kỵ lấy theo thứ tự này). Tên Hán đúng như 卷11 用事 của engine;
# tên Việt là tên ngắn cho thẻ nhỏ (tên đầy đủ ở --list-actions của Trạch Nhật).
VIEC: tuple[tuple[str, str], ...] = (
    ("祭祀", "Cúng tế"), ("祈福", "Cầu phúc"), ("出行", "Xuất hành"), ("會親友", "Gặp họ hàng"),
    ("嫁娶", "Cưới gả"), ("納采問名", "Dạm hỏi"), ("移徙", "Chuyển nhà"), ("開市", "Khai trương"),
    ("交易", "Giao dịch"), ("立券", "Ký kết"), ("納財", "Thu tiền"), ("修造動土", "Sửa nhà"),
    ("興造動土", "Động thổ"), ("豎柱上梁", "Cất nóc"), ("安牀", "Kê giường"), ("入學", "Nhập học"),
    ("求醫療病", "Chữa bệnh"), ("裁衣", "Cắt may"), ("剃頭", "Cắt tóc"), ("掃舍宇", "Dọn nhà"),
    ("栽種", "Trồng trọt"), ("納畜", "Mua gia súc"), ("求嗣", "Cầu con"), ("上官赴任", "Nhậm chức"),
    ("破土", "Phá thổ"), ("安葬", "An táng"),
)

# Tám quẻ chỉ phương (Hậu thiên), tên Việt như lịch in.
HUONG_VI = {"坎": "Bắc (Khảm)", "艮": "Đông Bắc (Cấn)", "震": "Đông (Chấn)", "巽": "Đông Nam (Tốn)",
            "離": "Nam (Ly)", "坤": "Tây Nam (Khôn)", "兌": "Tây (Đoài)", "乾": "Tây Bắc (Càn)"}
# Theo can ngày 甲…癸.
HY_THAN = "艮乾坤離巽艮乾坤離巽"   # 甲己艮 乙庚乾 丙辛坤 丁壬離 戊癸巽
TAI_THAN = "艮艮坤坤坎坎震震離離"  # 甲乙東北 丙丁西南 戊己正北 庚辛正東 壬癸正南
PHUC_THAN = "巽巽震震坎離坤坤乾兌"  # 甲乙東南 丙丁正東 戊北 己南 庚辛坤 壬乾 癸西
SOURCE_HUONG = {
    "hy_than": [
        {"work": "欽定協紀辨方書", "section": "卷七 義例五 · 喜神",
         "text": "甲巳日艮方寅時乙庚日乾方戌時丙辛日坤方申時丁壬日離方午時戊癸日巽方辰時"},
        {"work": "玉匣記", "section": "民俗吉凶日篇 · 喜神方位歌",
         "text": "甲己在艮乙庚乾，丙辛坤位喜神安，丁壬只在離宮坐，戊癸遊來在巽間。"},
    ],
    "tai_than": [{"work": "玉匣記", "section": "民俗吉凶日篇 · 財神方位歌",
                  "text": "甲乙東北是財神，丙丁向在西南尋，戊己正北坐方位，庚辛正東去安身，壬癸原來正南坐，便是財神方位真。"}],
    "phuc_than": [{"work": "玉匣記", "section": "民俗吉凶日篇 · 福神方位歌",
                   "text": "甲乙東南是福神，丙丁正東是堪宜，戊北己南庚辛坤，壬在乾方癸在西。"}],
    "rule_type": {"hy_than": "TRADITIONAL_RULE", "tai_than": "FOLK_CUSTOM", "phuc_than": "FOLK_CUSTOM"},
    "note": "Hiệp Kỷ chỉ chép Hỷ thần; Tài thần, Phúc thần theo Ngọc Hạp Ký (sách lịch tục), nên ghi là tục lịch.",
}

# Nghĩa của 12 trực, rút từ lời 考原 trong Hiệp Kỷ quyển 4; "tot" theo câu 歴書 mà 考原 dẫn:
# "除危定執成開為吉建破平收滿閉為凶 … 建滿平收黑除危定執黄成開皆可用閉破不相當".
TRUC_NGHIA = {
    "建": ("đứng đầu tháng", False), "除": ("trừ cũ, đón mới", True), "滿": ("đầy, đầy thì tràn", False),
    "平": ("san bằng chỗ đầy", False), "定": ("yên định, hợp với tháng", True), "執": ("giữ cái đã thành", True),
    "破": ("xung với tháng", False), "危": ("biết nguy mà giữ", True), "成": ("thành, đủ tam hợp", True),
    "收": ("thu về", False), "開": ("mở, sinh khí", True), "閉": ("đóng lại", False),
}
SOURCE_TRUC = {
    "work": "欽定協紀辨方書", "section": "卷四 義例二 · 建除十二神",
    "text": "考原曰按月建十二神除危定執成開為吉建破平收滿閉為凶歴書所謂建滿平收黑除危定執黄成開皆可用閉破不相當者也 … "
            "按建者一月之主 … 建次為除除舊布新 … 故曰滿滿則必溢矣 … 平概滿則平繼滿 … 建前四位則三合合亦定也 … "
            "執者守其成也 … 對七為衝衝則破也 … 救破以危 … 繼危者成何以成建三合備也既成必收 … 故開為生氣也 … "
            "故受之以閉終焉",
}
SOURCE_HOANG_DAO = {
    "work": "欽定協紀辨方書", "section": "卷七 義例五 · 黄道黒道",
    "text": "神樞經曰青龍明堂金匱天德玉堂司命皆月内天黄道之神也所值之日皆宜興衆務 … "
            "天刑朱雀白虎天牢元武勾陳者月中黑道也所理之方所值之日皆不可興土功營屋舍移徙逺行嫁娶出軍",
}
Y_NGHIA = {
    True: "Ngày có thần hoàng đạo: sách cho là hợp làm nhiều việc (宜興衆務).",
    False: "Ngày có thần hắc đạo: sách dặn tránh động thổ, làm nhà, chuyển nhà, đi xa, cưới gả.",
}
NOTE = "Theo Hiệp Kỷ Biện Phương Thư và Ngọc Hạp Ký; chỉ để tham khảo văn hóa, không phán việc thành bại."

Run = Callable[[str, dict[str, Any]], dict[str, Any]]


def today_local(now: datetime | None = None) -> date:
    now = now or datetime.now(timezone.utc)
    if now.tzinfo is None:
        now = now.replace(tzinfo=timezone.utc)
    return (now.astimezone(timezone(timedelta(hours=UTC_OFFSET)))).date()


def _default_run(key: str, payload: dict[str, Any]) -> dict[str, Any]:
    return A.run_mon(key, payload, "json")


def huong(day_ganzhi: str) -> dict[str, dict[str, str]]:
    i = STEMS.index(day_ganzhi[0])
    return {k: {"han": t[i], "vi": HUONG_VI[t[i]]}
            for k, t in (("hy_than", HY_THAN), ("tai_than", TAI_THAN), ("phuc_than", PHUC_THAN))}


def quality(than: dict[str, Any]) -> dict[str, str]:
    return {"key": "hoang-dao", "vi": "Hoàng đạo"} if than["hoang_dao"] else {"key": "hac-dao", "vi": "Hắc đạo"}


_months: dict[tuple[int, int], dict[str, Any]] = {}
_yiji: dict[tuple[int, int], dict[str, tuple[list[str], list[str]]] | None] = {}
_lock = threading.Lock()


def _month(year: int, month: int, run: Run) -> dict[str, dict[str, Any]]:
    with _lock:
        hit = _months.get((year, month))
    if hit is None:
        hit = {d["date"]: d for d in L.build({"year": year, "month": month}, run)["days"]}
        with _lock:
            if len(_months) >= CACHE_MONTHS:
                _months.pop(next(iter(_months)))
            _months[(year, month)] = hit
    return hit


def _one_action(action: str, first: date, last: date, run: Run) -> dict[str, str]:
    r = run("trach-nhat", {"action": action, "start_date": first.isoformat(), "end_date": last.isoformat(),
                           "people": [], "top_n": 400, "include_rejected_rows": True})
    if not r.get("ok"):
        raise A.ApiError(500, "LICH_NGAY_FAILED", f"Trạch Nhật ({action}) không tính được")
    return {x["date"]: x["action_state"] for x in r["strict_candidates"] + r["review_required"] + r["rejected_rows"]}


def _month_yiji(year: int, month: int, run: Run) -> dict[str, tuple[list[str], list[str]]] | None:
    """Mỗi ngày của tháng: (Hợp, Kỵ) theo thứ tự VIEC. None nếu engine lỗi (thẻ vẫn có phần lịch)."""
    with _lock:
        if (year, month) in _yiji:
            return _yiji[(year, month)]
    first = date(year, month, 1)
    last = date(year + (month == 12), month % 12 + 1, 1) - timedelta(days=1)
    try:
        with ThreadPoolExecutor(max_workers=WORKERS) as pool:
            states = list(pool.map(lambda v: _one_action(v[0], first, last, run), VIEC))
    except (A.ApiError, KeyError, TypeError):
        return None  # không nhớ lỗi: lần hỏi sau tính lại
    out: dict[str, tuple[list[str], list[str]]] = {}
    for n in range((last - first).days + 1):
        iso = (first + timedelta(days=n)).isoformat()
        hop = [vi for (_, vi), s in zip(VIEC, states) if s.get(iso) == "YI"]
        ky = [vi for (_, vi), s in zip(VIEC, states) if s.get(iso) == "JI"]
        out[iso] = (hop, ky)
    with _lock:
        if len(_yiji) >= CACHE_MONTHS:
            _yiji.pop(next(iter(_yiji)))
        _yiji[(year, month)] = out
    return out


def build(d: date, run: Run | None = None) -> dict[str, Any]:
    run = run or _default_run
    if not L.MIN_YEAR <= d.year <= L.MAX_YEAR or d >= date(L.MAX_YEAR, 12, 31):
        raise A.ApiError(422, "DATE_OUT_OF_RANGE", f"chỉ tính được từ {L.MIN_YEAR} đến {L.MAX_YEAR}")
    iso = d.isoformat()
    row = _month(d.year, d.month, run)[iso]
    nxt_d = d + timedelta(days=1)
    nxt = _month(nxt_d.year, nxt_d.month, run)[nxt_d.isoformat()]
    yiji = _month_yiji(d.year, d.month, run)
    warnings = []
    if yiji is None:
        hop = ky = None
        warnings.append("YIJI_UNAVAILABLE: chưa tính được việc nên làm, kiêng; phần lịch vẫn đúng")
    else:
        hop, ky = yiji[iso]
    truc = row["truc"]
    nghia, tot = TRUC_NGHIA[truc["han"]] if truc else (None, None)
    return {
        "ok": True, "schema": SCHEMA, "date": iso, "weekday": row["weekday"], "utc_offset": UTC_OFFSET,
        "lunar": row["lunar"],
        "ganzhi": row["ganzhi"],
        "nap_am": row["nap_am"],
        "truc": dict(truc, nghia=nghia, tot=tot) if truc else None,
        "than": row["than"],
        "quality": quality(row["than"]),
        "y_nghia": Y_NGHIA[row["than"]["hoang_dao"]],
        "hop": hop, "ky": ky,
        "huong": huong(row["ganzhi"]["day"]["han"]),
        "folk": row["folk"],
        "alt": row["alt"],
        "ngay_mai": {"date": nxt["date"], "than": nxt["than"], "quality": quality(nxt["than"])},
        "note": NOTE,
        "ruleset": {
            "calendar": "như Lịch vạn niên KHK (lich_thang.py): âm lịch Việt UTC+7, trực và thần theo engine Trạch Nhật",
            "yiji": "engine Trạch Nhật, 欽定協紀辨方書 卷11 用事: Hợp = chỉ nghi khớp (YI), Kỵ = chỉ kỵ khớp (JI); "
                    "vừa nghi vừa kỵ (BOTH) không xếp bên nào",
            "viec": [{"han": h, "vi": v} for h, v in VIEC],
            "hoang_dao": SOURCE_HOANG_DAO, "truc": SOURCE_TRUC, "huong": SOURCE_HUONG,
        },
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "folk_rule_type": "FOLK_CUSTOM", "predictive_claim": False,
                       "personal_data": False},
        "warnings": warnings,
    }


class Cache:
    """Giữ kết quả theo ngày (giờ Việt Nam). Chỉ một luồng tính một lúc; luồng khác chờ rồi dùng kết quả đó."""

    def __init__(self, run: Run | None = None):
        self.run = run
        self.lock = threading.Lock()
        self.values: dict[str, dict[str, Any]] = {}

    def get(self, d: date | None = None) -> dict[str, Any]:
        d = d or today_local()
        key = d.isoformat()
        with self.lock:
            hit = self.values.get(key)
            if hit is None:
                hit = build(d, self.run)
                if not hit["warnings"]:  # bản thiếu Hợp/Kỵ không nhớ, lần sau tính lại
                    if len(self.values) >= CACHE_DAYS:
                        self.values.pop(next(iter(self.values)))
                    self.values[key] = hit
            return hit


def seconds_to_midnight(now: datetime | None = None) -> int:
    now = (now or datetime.now(timezone.utc)).astimezone(timezone(timedelta(hours=UTC_OFFSET)))
    nxt = (now + timedelta(days=1)).replace(hour=0, minute=0, second=0, microsecond=0)
    return max(1, int((nxt - now).total_seconds()))
