"""Thẻ tri thức cổ thư KHK: tra cứu, kiểm, đối chiếu nguyên văn.

    python knowledge/tools/cards.py --key 紫微 --key 七殺      # tra thẻ theo sao/thập thần
    python knowledge/tools/cards.py --check                    # kiểm cấu trúc (offline)
    python knowledge/tools/cards.py --verify-online            # hỏi lại Wikisource: quote còn đúng nguyên văn

Mỗi thẻ: nguyên văn Hán chép từ bản Wikisource (không sửa chữ), bản dịch Việt, nguồn (source_id trong
sources/works.yaml) và vị trí. Thẻ là lời sách, không phải kết luận của KHK.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
CARDS = ROOT / "knowledge" / "cards.yaml"
WORKS = ROOT / "sources" / "works.yaml"
REQUIRED = ("id", "mon", "keys", "kind", "source_id", "page", "locator", "quote", "vi")


def load() -> dict:
    return yaml.safe_load(CARDS.read_text(encoding="utf-8"))


def validate(doc: dict) -> list[str]:
    errs = []
    works = {w["id"] for w in yaml.safe_load(WORKS.read_text(encoding="utf-8"))["works"]}
    seen = set()
    for c in doc["cards"]:
        cid = c.get("id", "?")
        if cid in seen:
            errs.append(f"{cid}: id trùng")
        seen.add(cid)
        errs += [f"{cid}: thiếu {k}" for k in REQUIRED if not c.get(k)]
        if c.get("source_id") not in works:
            errs.append(f"{cid}: source_id không có trong sources/works.yaml")
        if c.get("mon") not in {"tu_vi", "bat_tu"}:
            errs.append(f"{cid}: mon lạ")
        if c.get("unpunctuated"):
            if "四庫全書本" not in str(c.get("page", "")):
                errs.append(f"{cid}: unpunctuated chỉ dùng cho bản Tứ Khố không chấm câu")
        elif not str(c.get("quote", "")).endswith("。"):
            errs.append(f"{cid}: quote phải là câu trọn vẹn")
    if doc.get("translation", {}).get("reviewed") is not True and "chưa" not in doc.get("translation", {}).get("note", ""):
        errs.append("translation: thiếu ghi chú trạng thái hiệu đính")
    return errs


def lookup(doc: dict, keys: list[str]) -> list[dict]:
    ks = set(keys)
    return [c for c in doc["cards"] if ks & set(c["keys"])]


def _raw(page: str) -> str:
    args = ["curl", "-s", "-A", "khk-source-check/0.1 (research)", "-G", "https://zh.wikisource.org/w/index.php",
            "--data-urlencode", f"title={page}", "--data-urlencode", "action=raw"]
    for attempt in range(5):
        out = subprocess.run(args, capture_output=True, text=True).stdout
        if out and not out.lstrip().startswith("<!DOCTYPE"):  # trang Tứ Khố mở đầu bằng chú thích <!-- -->
            return out
        time.sleep(3 * (attempt + 1))
    raise RuntimeError(f"không tải được {page}")


def verify_online(doc: dict) -> list[str]:
    pages: dict[str, str] = {}
    errs = []
    for c in doc["cards"]:
        if c["page"] not in pages:
            pages[c["page"]] = re.sub(r"\s+", "", _raw(c["page"])).replace("'''", "")  # bỏ dấu in đậm của wiki
            time.sleep(1.5)
        if re.sub(r"\s+", "", c["quote"]) not in pages[c["page"]]:
            errs.append(f"{c['id']}: không thấy nguyên văn trong {c['page']}")
    return errs


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--key", action="append", default=[])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--verify-online", action="store_true")
    a = ap.parse_args()
    doc = load()
    if a.key:
        print(json.dumps({"translation": doc["translation"], "cards": lookup(doc, a.key)}, ensure_ascii=False, indent=1))
        return 0
    errs = validate(doc)
    if a.verify_online:
        errs += verify_online(doc)
    print(json.dumps({"ok": not errs, "cards": len(doc["cards"]), "errors": errs}, ensure_ascii=False, indent=1))
    return 0 if not errs else 1


if __name__ == "__main__":
    sys.exit(main())
