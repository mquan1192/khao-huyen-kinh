#!/usr/bin/env python3
""""Hôm nay theo KHK": thông tin chung của canh giờ hiện tại cho thẻ trên dashboard.

Không có dữ liệu cá nhân, nên endpoint /api/hom-nay không cần mã truy cập. Mọi con số đều do các CLI
của skills/ tính (qua khk_api), file này chỉ gom lại:
- can chi năm, tháng, ngày, giờ (khk-lich);
- tiết khí đang ở và tiết kế tiếp, kèm phần đã đi được (khk-lich, JPL DE440s);
- bàn Kỳ Môn của canh giờ (khk-tam-thuc);
- quẻ Mai Hoa khởi theo năm tháng ngày giờ (khk-mai-hoa), cố định trong cả canh giờ.

Kết quả không đổi trong một canh giờ, nên có thể tính sẵn:

    python web/hom_nay.py --output /var/lib/khk/hom-nay.json     # chạy bằng cron đầu mỗi canh giờ

và đặt KHK_HOM_NAY_FILE cho máy chủ đọc file đó thay vì tự tính.
Giờ 23:00–23:59 tính theo quy ước giờ Tý sang ngày mới (late_zi_rule = next_day).
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import argparse
import json
import os
import threading
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import han_viet as V  # noqa: E402
import khk_api as A  # noqa: E402
import xem_ngay as X  # noqa: E402  (âm lịch Việt, dùng chung với Lịch và Trạch Nhật)

SCHEMA = "KHK_HOM_NAY_V1"
UTC_OFFSET = 7.0
LATE_ZI = "next_day"
CHI = "子丑寅卯辰巳午未申酉戌亥"
STEMS = "甲乙丙丁戊己庚辛壬癸"
CHI_VI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]


def now_local() -> datetime:
    return datetime.now(timezone(timedelta(hours=UTC_OFFSET))).replace(tzinfo=None, second=0, microsecond=0)


def slot_of(t: datetime) -> tuple[str, int]:
    """Canh giờ: Tý 23:00–00:59 (tính sang ngày mới), Sửu 01:00–02:59, …"""
    day = t.date() + timedelta(days=1) if t.hour == 23 else t.date()
    return day.isoformat(), ((t.hour + 1) // 2) % 12


def slot_window(t: datetime) -> tuple[datetime, datetime]:
    start_hour = (((t.hour + 1) // 2) % 12) * 2 - 1
    start = t.replace(minute=0)
    if start_hour < 0:  # giờ Tý
        start = (t if t.hour == 23 else t - timedelta(days=1)).replace(hour=23, minute=0)
    else:
        start = start.replace(hour=start_hour)
    return start, start + timedelta(hours=2)


def _ok(r: dict[str, Any], what: str) -> dict[str, Any]:
    if not r.get("ok"):
        raise A.ApiError(500, "HOM_NAY_FAILED", f"{what}: {r.get('error', {}).get('message', 'lỗi')}")
    return r


def _terms_around(t: datetime) -> tuple[dict, dict]:
    terms = []
    for y in (t.year - 1, t.year, t.year + 1):
        r = _ok(A.run_mon("lich", {"action": "terms", "year": y, "utc_offset": UTC_OFFSET}), "tiết khí")
        terms += r["terms"]
    terms.sort(key=lambda x: x["local"])
    stamp = t.strftime("%Y-%m-%d %H:%M:%S")
    prev = [x for x in terms if x["local"] <= stamp][-1]
    nxt = [x for x in terms if x["local"] > stamp][0]
    return prev, nxt


def lunar_of(iso: str) -> dict[str, Any] | None:
    """Ngày âm lịch Việt (UTC+7) của ngày dương `iso`, kèm tên năm âm lịch (đổi ở Tết).

    KA-02: can chi năm trong "ganzhi" đổi ở Lập Xuân; đầu trang dùng tên năm âm lịch ở đây để khớp với lịch in.
    """
    y, m, d = map(int, iso.split("-"))
    try:
        ld = X.vn_lunar.solar_to_lunar(d, m, y)
    except X.vn_lunar.CalendarRangeError:
        return None
    gz = STEMS[(ld.year - 4) % 10] + X.year_branch(ld.year)
    return {"day": ld.day, "month": ld.month, "is_leap": ld.is_leap, "year": ld.year,
            "year_ganzhi": gz, "year_vi": V.read(gz)}


def build(t: datetime | None = None) -> dict[str, Any]:
    t = t or now_local()
    stamp = t.strftime("%Y-%m-%d %H:%M")
    pillars = _ok(A.run_mon("lich", {"action": "pillars", "birth_time": stamp, "utc_offset": UTC_OFFSET,
                                      "late_zi_rule": LATE_ZI}), "tứ trụ")["pillars"]
    prev, nxt = _terms_around(t)
    p0 = datetime.strptime(prev["local"], "%Y-%m-%d %H:%M:%S")
    p1 = datetime.strptime(nxt["local"], "%Y-%m-%d %H:%M:%S")
    qimen = _ok(A.run_mon("tam-thuc", {"system": "qimen", "time": stamp, "utc_offset": UTC_OFFSET,
                                        "late_zi_rule": LATE_ZI}), "Kỳ Môn")
    mh = _ok(A.run_mon("mai-hoa", {"question": "Quẻ của canh giờ", "method": "time", "cast_time": stamp,
                                    "utc_offset": UTC_OFFSET, "late_zi_rule": LATE_ZI}), "Mai Hoa")
    day, idx = slot_of(t)
    start, end = slot_window(t)
    rel = mh.get("relations", {})
    return {
        "ok": True, "schema": SCHEMA,
        "slot": {"date": day, "index": idx, "branch": CHI[idx], "branch_vi": CHI_VI[idx],
                 "start": start.strftime("%Y-%m-%d %H:%M"), "end": end.strftime("%Y-%m-%d %H:%M")},
        "computed_at": stamp, "utc_offset": UTC_OFFSET, "late_zi_rule": LATE_ZI,
        "ganzhi": {k: {"han": v["han"], "vi": v["vi"]} for k, v in pillars.items()},
        "lunar": lunar_of(day),
        "solar_term": {
            "current": {"han": prev["han"], "vi": prev["vi"], "since": prev["local"][:16]},
            "next": {"han": nxt["han"], "vi": nxt["vi"], "at": nxt["local"][:16],
                     "days_left": round((p1 - t).total_seconds() / 86400, 1)},
            "progress": round((t - p0).total_seconds() / (p1 - p0).total_seconds(), 3),
        },
        "qimen": {
            "summary_vi": qimen["summary_vi"], "dun_vi": qimen["dun_vi"], "ju": qimen["ju"],
            "yuan_vi": qimen["yuan_vi"], "zhifu_vi": qimen["zhifu"]["vi"], "zhishi_vi": qimen["zhishi"]["vi"],
            "palaces": [{"palace": p["palace"], "palace_vi": p["palace_vi"], "door_vi": p.get("door_vi"),
                         "stars_vi": p.get("stars_vi", []), "spirit_vi": p.get("spirit_vi")}
                        for p in qimen["palaces"]],
        },
        "mai_hoa": {
            "main": {"han": mh["main"]["name"], "vi": mh["main"]["name_vi"], "bits": mh["main"]["bits"]},
            "changed": {"han": mh["changed"]["name"], "vi": mh["changed"]["name_vi"], "bits": mh["changed"]["bits"]},
            "mutual": mh["mutual"]["name"], "moving_line": mh["moving_line"],
            "body": {"vi": mh["body"]["vi"], "han": mh["body"]["han"], "element_vi": mh["body"]["element_vi"]},
            "use": {"vi": mh["use"]["vi"], "han": mh["use"]["han"], "element_vi": mh["use"]["element_vi"]},
            "relations_vi": {k: v.get("relation_vi") for k, v in rel.items() if isinstance(v, dict)},
            "season_vi": mh.get("season", {}).get("season_vi"),
        },
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": False, "personal_data": False,
                       "note": "Chỉ an theo sách cho canh giờ hiện tại, không phán cát hung."},
    }


class Cache:
    """Giữ kết quả theo canh giờ; ưu tiên file tính sẵn (KHK_HOM_NAY_FILE) nếu đúng canh giờ."""

    def __init__(self, path: str | None = None):
        self.path = Path(path) if path else None
        self.lock = threading.Lock()
        self.key: tuple[str, int] | None = None
        self.value: dict[str, Any] | None = None

    def get(self, t: datetime | None = None) -> dict[str, Any]:
        t = t or now_local()
        key = slot_of(t)
        with self.lock:
            if self.key == key and self.value:
                return self.value
            value = self._from_file(key) or build(t)
            self.key, self.value = key, value
            return value

    def _from_file(self, key: tuple[str, int]) -> dict[str, Any] | None:
        if not self.path:
            return None
        try:
            data = json.loads(self.path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None
        s = data.get("slot") or {}
        return data if data.get("ok") and (s.get("date"), s.get("index")) == key else None


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Tính sẵn dữ liệu thẻ Hôm nay theo KHK")
    ap.add_argument("--time", help="YYYY-MM-DD HH:MM giờ Việt Nam (mặc định: bây giờ)")
    ap.add_argument("--output", help="ghi ra file (ghi tạm rồi đổi tên, không để file dở)")
    a = ap.parse_args(argv)
    t = datetime.strptime(a.time, "%Y-%m-%d %H:%M") if a.time else None
    data = build(t)
    text = json.dumps(data, ensure_ascii=False, indent=1)
    if a.output:
        out = Path(a.output)
        tmp = out.with_suffix(out.suffix + ".tmp")
        tmp.write_text(text + "\n", encoding="utf-8")
        os.replace(tmp, out)
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
