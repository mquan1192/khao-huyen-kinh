"""Chạy web/server.py với đồng hồ thử, chỉ cho rust/tools/golden_web.py (không dùng khi chạy thật).

    python3 -B rust/tools/may_chu_gio_thu.py

"Bây giờ" của máy chủ lấy từ header `X-KHK-Test-Now` của yêu cầu, rồi từ biến `KHK_TEST_NOW`, dạng giờ
Việt Nam `YYYY-MM-DD HH:MM[:SS]`; không có cả hai thì dùng đồng hồ máy. Bản Rust làm giống vậy khi đặt
`KHK_DEBUG_CLOCK=1`. Các chỗ được thay (không sửa tệp nào trong web/):

- `datetime.now` của web/hom_nay.py (thẻ "Hôm nay") và web/lich_ngay.py (lịch ngày, Cache-Control);
- `date.today()` của knowledge/tools/van_khan.py (ngày gợi ý khi lễ không kèm `ngay`), lấy theo giờ
  Việt Nam như bản Rust (KHAC_BIET.md, Máy chủ web).

Yêu cầu được trả lời trên nhiều luồng; golden_web.py gửi tuần tự nên một biến chung là đủ.
"""
from __future__ import annotations

import os
import sys
from datetime import date, datetime, timedelta, timezone
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "web"))

import server as S  # noqa: E402

VN = timezone(timedelta(hours=7))
_gio: list[datetime | None] = [None]


def _doc(s: str | None) -> datetime | None:
    if not s:
        return None
    s = s.strip()
    if len(s) not in (16, 19) or s[10] != " ":
        return None
    try:
        return datetime.fromisoformat(s).replace(tzinfo=VN)
    except ValueError:
        return None


_MAC_DINH = _doc(os.environ.get("KHK_TEST_NOW"))


class GioThu(datetime):
    @classmethod
    def now(cls, tz=None):
        t = _gio[0]
        if t is None:
            return super().now(tz)
        t = t.astimezone(tz) if tz is not None else t.astimezone().replace(tzinfo=None)
        return cls(t.year, t.month, t.day, t.hour, t.minute, t.second, t.microsecond, t.tzinfo)


class NgayThu(date):
    @classmethod
    def today(cls):
        t = _gio[0]
        return super().today() if t is None else t.astimezone(VN).date()


S.H.datetime = GioThu
S.LN.datetime = GioThu
S.VKA.VK.date = NgayThu


def _boc(ham):
    def xu_ly(self) -> None:
        _gio[0] = _doc(self.headers.get("X-KHK-Test-Now")) or _MAC_DINH
        return ham(self)
    return xu_ly


for _ten in ("do_GET", "do_HEAD", "do_POST", "do_OPTIONS"):
    setattr(S.Handler, _ten, _boc(getattr(S.Handler, _ten)))

if __name__ == "__main__":
    sys.exit(S.main())
