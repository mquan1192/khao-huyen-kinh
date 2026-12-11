"""KHK Kỳ Môn: định tiết cho từng khối 15 ngày theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏).

Nguồn: 遁甲演義 卷一 (四庫全書本, Wikisource), mục 超神接氣置閏訣 và 超接引例; cùng phép ở 奇門遁甲統宗,
欽定協紀辨方書 卷35, 煙波釣叟歌, 易林補遺 (sources/doi_chieu.yaml, mục km_sieu_than).

Quy tắc đã dựng:
- 「甲己二日號符頭子午夘酉為上列」: ngày 甲子 己卯 甲午 己酉 mở thượng nguyên; mỗi khối 15 ngày (thượng, trung, hạ) dùng một tiết.
- 「節未至而日辰符頭先到則以符頭為主而超用未來之節氣」: phù đầu tới trước tiết thì dùng luôn tiết sắp tới (超, siêu).
- 「正值節與日辰同到…謂之正授」: cùng ngày là chính thụ.
- 「前局週完方接所到之節為接氣」: tiết tới trước phù đầu thì dùng hết khối cũ rồi mới nhận tiết mới (接, tiếp).
- 「置閏定在芒種大雪之後設遇小滿小雪二氣之交雖超九日十日不可置閏」: chỉ đặt nhuận ở 芒種 và 大雪, lặp lại cả ba nguyên của tiết đó.
- 「凡換竒皆子時換也」: đổi nguyên vào giờ Tý, tính theo ngày (trụ ngày).

Ngưỡng đặt nhuận (ZHIRUN_MIN_DAYS = 8, một lựa chọn của KHK): sách viết 「超過九日即置閏」 và đếm cả ngày phù đầu.
Ví dụ 丙戌年: phù đầu 己卯 mồng 1, 芒種 mồng 9 (cách 8 ngày) 「竒超九日則當置閏」. Ví dụ 淳祐六年: 甲子 mồng 5,
立夏 ngày 13 (cách 8 ngày) sách gọi là 「立夏前九日」. Vậy "chín ngày" của sách là cách 8 ngày lịch. Các ví dụ cách 10, 11 ngày
(萬厯二十九年 芒種, 庚寅 大雪) cũng đặt nhuận. Cách đếm phổ biến ngày nay (cách 9 hoặc 10 ngày mới đặt nhuận) là dị bản;
truyền `min_days` khác để tính theo cách đó.
"""
from __future__ import annotations

from bisect import bisect_right
from datetime import date, timedelta
from functools import lru_cache

ZHIRUN_MIN_DAYS = 8
ZHIRUN_TERMS = ("芒種", "大雪")
KIND_VI = {"超": "siêu thần (phù đầu tới trước tiết)", "正授": "chính thụ (phù đầu trùng ngày giao tiết)",
           "接": "tiếp khí (tiết tới trước phù đầu)", "閏": "đặt nhuận (lặp lại tiết)"}
KIND_SHORT_VI = {"超": "siêu thần", "正授": "chính thụ", "接": "tiếp khí", "閏": "đặt nhuận"}


def _idx60(d: date) -> int:
    return (d.toordinal() + 1721425 + 49) % 60


@lru_cache(maxsize=8)
def _blocks(terms_key: tuple, offset: float, min_days: int) -> tuple[list[date], list[tuple]]:
    """terms_key: ((tên Hán, utc), …) xếp theo thời gian. Trả (danh sách ngày mở khối, danh sách (chỉ số tiết, loại, số ngày lệch))."""
    tdate = [(u + timedelta(hours=offset)).date() for _, u in terms_key]
    i = next(k for k, (n, _) in enumerate(terms_key) if n in ZHIRUN_TERMS)
    start = tdate[i] - timedelta(days=_idx60(tdate[i]) % 15)
    starts, info = [], []
    while i < len(terms_key):
        d = (tdate[i] - start).days
        starts.append(start)
        info.append((i, "超" if d > 0 else ("正授" if d == 0 else "接"), d))
        start += timedelta(days=15)
        if terms_key[i][0] in ZHIRUN_TERMS and d >= min_days:
            starts.append(start)
            info.append((i, "閏", d - 15))
            start += timedelta(days=15)
        i += 1
    return starts, info


def block_for(day: date, terms: list, offset: float, min_days: int = ZHIRUN_MIN_DAYS) -> dict:
    """Khối 15 ngày chứa `day` (ngày của trụ ngày, giờ địa phương). `terms`: list SolarTerm của khk_lich."""
    key = tuple((t.name_han, t.utc) for t in terms)
    starts, info = _blocks(key, float(offset), int(min_days))
    k = bisect_right(starts, day) - 1
    # Ba năm đầu bảng dùng để chuỗi khối ổn định (khối đầu có thể đọc nhầm tiếp thành siêu).
    if k < 0 or day >= starts[-1] + timedelta(days=15) or day.year < terms[0].utc.year + 3:
        raise ValueError("ngoài phạm vi bảng khối siêu tiếp")
    ti, kind, lead = info[k]
    return {"term": terms[ti], "kind": kind, "lead_days": lead, "block_start": starts[k],
            "yuan": ("UPPER", "MIDDLE", "LOWER")[(day - starts[k]).days // 5]}
