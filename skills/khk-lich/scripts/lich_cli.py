"""CLI JSON cho skill lịch KHK.

    echo '{"action":"pillars","birth_time":"1990-05-15 14:30","utc_offset":7}' | python lich_cli.py --input -
    echo '{"action":"terms","year":2026}' | python lich_cli.py --input -
    echo '{"action":"dayun_jie","birth_time":"1990-05-15 14:30","sex":"male"}' | python lich_cli.py --input -

Lỗi trả {"ok": false, "error": {"code", "message"}} và mã thoát 2, không đoán thay người dùng.
"""
from __future__ import annotations

import argparse
import json
import sys
from datetime import datetime

sys.dont_write_bytecode = True
import khk_lich as K  # noqa: E402


def _dt(raw: dict) -> datetime:
    try:
        return datetime.strptime(str(raw["birth_time"]), "%Y-%m-%d %H:%M")
    except (KeyError, ValueError):
        raise K.LichError("BIRTH_TIME_INVALID", "cần birth_time dạng YYYY-MM-DD HH:MM (giờ địa phương)")


def run(raw: dict) -> dict:
    action = raw.get("action")
    offset = raw.get("utc_offset")
    offset = float(offset) if offset is not None else None
    if action == "pillars":
        return K.four_pillars(_dt(raw), offset, raw.get("late_zi_rule"))
    if action == "dayun_jie":
        return K.days_to_relevant_jie(_dt(raw), str(raw.get("sex", "")), offset)
    if action == "terms":
        tz = offset if offset is not None else K.DEFAULT_UTC_OFFSET
        return {"profile": K.PROFILE_ID, "year": raw.get("year"), "utc_offset": tz,
                "terms": [t.to_dict(tz) for t in K.terms_in_year(int(raw.get("year", 0)))]}
    raise K.LichError("ACTION_INVALID", "action là pillars, dayun_jie hoặc terms")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--input", required=True, help="file JSON hoặc - để đọc stdin")
    a = ap.parse_args()
    try:
        raw = json.load(sys.stdin if a.input == "-" else open(a.input, encoding="utf-8"))
        out, code = {"ok": True, **run(raw)}, 0
    except K.LichError as e:
        out, code = {"ok": False, "error": {"code": e.code, "message": str(e)}}, 2
    except (json.JSONDecodeError, TypeError, ValueError) as e:
        out, code = {"ok": False, "error": {"code": "INPUT_INVALID", "message": str(e)}}, 2
    json.dump(out, sys.stdout, ensure_ascii=False, indent=2)
    print()
    return code


if __name__ == "__main__":
    sys.exit(main())
