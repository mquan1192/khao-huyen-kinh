"""Phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) theo 遁甲演義 卷一."""
import sys
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import khk_qimen_ju as J  # noqa: E402
import tam_thuc_cli as C  # noqa: E402

NAMES = ["芒種", "夏至", "小暑", "大暑", "立秋", "處暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪"]
JIMAO = date(2026, 12, 31)  # một ngày 己卯, mở thượng nguyên


def _fake(first_lead: int, names=NAMES, step=15):
    """Bảng tiết giả: tiết đầu rơi sau ngày mở khối `first_lead` ngày, các tiết sau cách đều `step` ngày. Ba năm đệm ở đầu."""
    t0 = datetime(JIMAO.year, JIMAO.month, JIMAO.day, 10, tzinfo=timezone.utc) + timedelta(days=first_lead)
    pad = [SimpleNamespace(name_han="小滿", utc=t0 - timedelta(days=1500))]
    return pad + [SimpleNamespace(name_han=n, utc=t0 + timedelta(days=step * i)) for i, n in enumerate(names)]


def _seq(terms, n, min_days=J.ZHIRUN_MIN_DAYS):
    out = []
    for k in range(n):
        b = J.block_for(JIMAO + timedelta(days=15 * k), terms, 0, min_days)
        out.append((b["term"].name_han, b["kind"], b["lead_days"]))
    return out


def test_ngay_mo_khoi_la_bon_ngay_thuong_nguyen():
    assert J._idx60(JIMAO) == 15 and C.L._ganzhi(15)["han"] == "己卯"


def test_vi_du_binh_tuat_sieu_chin_ngay_thi_dat_nhuan():
    # 遁甲演義 卷一 超接引例: 己卯 mồng 1, 芒種 mồng 9 「竒超九日則當置閏」; 甲午 ngày 16 làm 芒種閏竒;
    # 夏至 ngày 24 nhưng tới 己酉 mồng 2 tháng sau mới dùng 夏至上局 (tiết tới trước phù đầu 7 ngày).
    terms = _fake(8)
    terms[2].utc = terms[1].utc + timedelta(days=15)  # 夏至 ngày 24
    assert _seq(terms, 3) == [("芒種", "超", 8), ("芒種", "閏", -7), ("夏至", "接", -7)]
    b = J.block_for(JIMAO + timedelta(days=20), terms, 0)
    assert (b["term"].name_han, b["kind"], b["yuan"], b["block_start"]) == ("芒種", "閏", "MIDDLE", JIMAO + timedelta(days=15))


def test_sieu_duoi_nguong_thi_khong_dat_nhuan_va_ba_nguyen_nam_ngay():
    terms = _fake(7)
    assert _seq(terms, 3) == [("芒種", "超", 7), ("夏至", "超", 7), ("小暑", "超", 7)]
    assert [J.block_for(JIMAO + timedelta(days=d), terms, 0)["yuan"] for d in (0, 4, 5, 9, 10, 14)] == \
        ["UPPER", "UPPER", "MIDDLE", "MIDDLE", "LOWER", "LOWER"]


def test_chinh_thu_khi_phu_dau_trung_ngay_giao_tiet():
    assert _seq(_fake(0), 2) == [("芒種", "正授", 0), ("夏至", "正授", 0)]


def test_chi_dat_nhuan_o_mang_chung_va_dai_tuyet():
    # 「設遇小滿小雪二氣之交雖超九日十日不可置閏」: 小雪 siêu 10 ngày vẫn không đặt nhuận, tới 大雪 mới đặt.
    terms = _fake(0, step=16)  # mỗi tiết siêu thêm 1 ngày: 小雪 (thứ 12) siêu 11, 大雪 siêu 12
    seq = _seq(terms, 14)
    assert seq[11] == ("小雪", "超", 11) and seq[12] == ("大雪", "超", 12) and seq[13] == ("大雪", "閏", -3)
    assert all(k != "閏" for _, k, _ in seq[:12])


def test_nguong_di_ban_chin_muoi_ngay():
    assert _seq(_fake(8), 2, 9) == [("芒種", "超", 8), ("夏至", "超", 8)]
    assert _seq(_fake(9), 2, 9)[1] == ("芒種", "閏", -6)
    assert _seq(_fake(9), 2, 10)[1][0] == "夏至"


def test_bang_that_1968_2060_lech_trong_bien_va_nhuan_dung_cho():
    terms = C.L.all_terms()
    starts, info = J._blocks(tuple((t.name_han, t.utc) for t in terms), 7.0, J.ZHIRUN_MIN_DAYS)
    rows = [(s, terms[i].name_han, k, d) for s, (i, k, d) in zip(starts, info) if 1968 <= s.year <= 2060]
    assert all(J._idx60(s) % 15 == 0 for s, *_ in rows)
    assert all(-9 <= d <= 12 for *_, d in rows)  # tiếp không quá 9 ngày, siêu không quá 12 ngày
    runs = [(s.year, n) for s, n, k, _ in rows if k == "閏"]
    assert all(n in J.ZHIRUN_TERMS for _, n in runs) and 30 <= len(runs) <= 36  # khoảng 5,24 ngày dư mỗi năm
    assert [y for y, _ in runs if 2018 <= y <= 2031] == [2018, 2021, 2024, 2027, 2030]
    # Từ 26/06/2019 tới 11/06/2033, ba ngưỡng 8, 9, 10 ngày cho cùng một bảng.
    def table(md):
        st, inf = J._blocks(tuple((t.name_han, t.utc) for t in terms), 7.0, md)
        return [(s, x[0], x[1]) for s, x in zip(st, inf) if date(2019, 6, 26) <= s <= date(2033, 5, 28)]
    assert table(8) == table(9) == table(10)


def test_chuoi_khoi_khong_phu_thuoc_moc_bat_dau():
    terms = C.L.all_terms()
    a = J.block_for(date(2026, 11, 22), terms, 7)
    b = J.block_for(date(2026, 11, 22), terms[24 * 40:], 7)
    assert (a["term"].name_han, a["kind"], a["block_start"]) == (b["term"].name_han, b["kind"], b["block_start"])


def test_cli_mac_dinh_sieu_tiep_va_ghi_di_ban_sach_bo():
    # 2026-11-22 09:30: 甲午 16/11 tới trước 小雪 (chiều 22/11) 6 ngày → dùng 小雪 từ 16/11; ngày 庚子 thuộc 己亥 trung nguyên → âm 8 cục.
    r = C.run({"system": "qimen", "time": "2026-11-22 09:30"})
    assert r["ok"] and r["arrangement_profile"] == "CHAOJIE" and r["solar_term"]["han"] == "小雪"
    assert r["solar_term_current"]["han"] == "立冬" and (r["dun"], r["yuan"], r["ju"]) == ("YIN", "MIDDLE", 8)
    assert r["ju_block"] == {"start": "2026-11-16", "kind": "超", "kind_vi": J.KIND_VI["超"], "lead_days": 6, "zhirun_min_days": 8}
    assert r["futou"]["relation"] == "超"
    o = r["other_arrangement"]
    assert (o["profile"], o["dun"], o["ju"], o["same_ju"]) == ("CHAIBU", "YIN", 9, False)
    assert any(w.startswith("ARRANGEMENT_VARIANT:") for w in r["warnings"])
    first = next(x for x in r["earth_plate"] if x["stem"] == "戊")
    assert first["palace"] == 8
    back = C.run({"system": "qimen", "time": "2026-11-22 09:30", "profile": "CHAIBU"})
    assert back["ju"] == 9 and back["ju_block"] is None and back["other_arrangement"]["ju"] == 8


def test_cli_dat_nhuan_dai_tuyet_2027():
    # 己酉 26/11/2027 tới trước 大雪 (07/12) 11 ngày → 大雪 siêu rồi đặt nhuận 11–25/12; 冬至 22/12 chưa dùng.
    r = C.run({"system": "qimen", "time": "2027-12-23 10:00"})
    assert r["solar_term"]["han"] == "大雪" and r["solar_term_current"]["han"] == "冬至"
    assert r["ju_block"]["kind"] == "閏" and r["dun"] == "YIN" and r["other_arrangement"]["dun"] == "YANG"
    after = C.run({"system": "qimen", "time": "2027-12-26 10:00"})
    assert after["solar_term"]["han"] == "冬至" and after["ju_block"]["kind"] == "接" and after["dun"] == "YANG"


def test_so_ngay_hai_phep_khac_cuc_1968_2060():
    # Số ghi trong docs/KIEM_CHUNG.md và sources/doi_chieu.yaml: 10.716 trên 33.969 ngày (giờ Việt Nam).
    # Một ngày tính là khác khi cục sách bổ lúc 00:00 hoặc 23:00 khác cục siêu tiếp của ngày đó.
    from bisect import bisect_right
    terms = C.L.all_terms()
    utcs = [t.utc for t in terms]
    table = C.load_engine()["qimen_router"].JU_TABLE
    col = {"UPPER": 1, "MIDDLE": 2, "LOWER": 3}
    tz = timezone(timedelta(hours=7))
    d, total, diff = date(1968, 1, 1), 0, 0
    while d <= date(2060, 12, 31):
        b = J.block_for(d, terms, 7)
        new = (table[b["term"].name_han][0], table[b["term"].name_han][col[b["yuan"]]])
        yuan = ("UPPER", "MIDDLE", "LOWER")[J._idx60(d) % 15 // 5]
        assert yuan == b["yuan"]
        for hour in (0, 23):
            t = terms[bisect_right(utcs, datetime(d.year, d.month, d.day, hour, tzinfo=tz)) - 1]
            if (table[t.name_han][0], table[t.name_han][col[yuan]]) != new:
                diff += 1
                break
        total += 1
        d += timedelta(days=1)
    assert (total, diff) == (33969, 10716)


def test_ghi_chu_nguong_chi_hien_khi_nguong_doi_ket_qua():
    quiet = C.run({"system": "qimen", "time": "2026-12-11 14:00"})
    assert not quiet["zhirun_threshold_matters"] and not any(w.startswith("ZHIRUN_THRESHOLD:") for w in quiet["warnings"])
    # 12/06/2033 tới 23/12/2033: ngưỡng 8 đặt nhuận ở 芒種 2033, ngưỡng 9 và 10 thì chưa.
    loud = C.run({"system": "qimen", "time": "2033-07-01 10:00"})
    assert loud["zhirun_threshold_matters"] and any(w.startswith("ZHIRUN_THRESHOLD:") for w in loud["warnings"])
    assert C.run({"system": "qimen", "time": "2033-07-01 10:00", "zhirun_min_days": 9})["solar_term"]["han"] != loud["solar_term"]["han"]


def test_cli_hai_phep_trung_nhau_thi_khong_ghi_di_ban():
    r = C.run({"system": "qimen", "time": "2026-12-11 14:00"})
    assert r["other_arrangement"]["same_ju"] and not any(w.startswith("ARRANGEMENT_VARIANT:") for w in r["warnings"])
