"""Kiểm thư mục kinh điển (sources/thu_muc.yaml).

    python sources/tools/check_thu_muc.py           # kiểm cấu trúc, không cần mạng
    python sources/tools/check_thu_muc.py --online  # thêm: mở từng trang ws / wp xem còn tồn tại

Quy ước: mỗi sách phải có ít nhất một trang công khai đã kiểm (ws = zh.wikisource, wp = zh.wikipedia;
sách không có ở hai nơi đó thì `url` https của bản gõ lại đã đọc).
Sách chưa kiểm được trang nào thì KHÔNG ghi vào, dù có tiếng. Thư mục không nói KHK đã dùng sách.
"""
from __future__ import annotations

import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
THU_MUC = ROOT / "sources" / "thu_muc.yaml"
WORKS = ROOT / "sources" / "works.yaml"
MON = {"bat_tu", "tu_vi", "luc_hao", "mai_hoa", "trach_nhat", "phong_thuy", "ky_mon", "luc_nham", "thai_at", "that_chinh", "nen_tang", "kinh_su"}
HOST = {"ws": "zh.wikisource.org", "wp": "zh.wikipedia.org"}


def load() -> dict:
    return yaml.safe_load(THU_MUC.read_text(encoding="utf-8"))


def validate(doc: dict) -> list[str]:
    errs: list[str] = []
    ledger = {w["han"] for w in yaml.safe_load(WORKS.read_text(encoding="utf-8"))["works"]}
    seen: set[str] = set()
    for w in doc.get("works", []):
        han = w.get("han", "?")
        for key in ("han", "vi", "mon", "soan"):
            if not (isinstance(w.get(key), str) and w[key].strip()):
                errs.append(f"{han}: thiếu {key}")
        if w.get("mon") not in MON:
            errs.append(f"{han}: mon lạ {w.get('mon')}")
        if han in seen:
            errs.append(f"{han}: trùng trong thư mục")
        if han in ledger:
            errs.append(f"{han}: đã có trong works.yaml")
        seen.add(han)
        url = w.get("url")
        if url is not None and not (isinstance(url, str) and url.startswith("https://")):
            errs.append(f"{han}: url phải là đường dẫn https")
        if not (w.get("ws") or w.get("wp") or url):
            errs.append(f"{han}: chưa có trang công khai nào đã kiểm")
        for k in ("ws", "wp"):
            v = w.get(k)
            if v is not None and (not isinstance(v, str) or ":" in v.split("/")[0] or "//" in v):
                errs.append(f"{han}: {k} phải là tên trang ở không gian chính, không phải URL")
    return errs


def page_exists(kind: str, title: str) -> bool:
    url = f"https://{HOST[kind]}/wiki/" + urllib.parse.quote(title.replace(" ", "_"))
    req = urllib.request.Request(url, headers={"User-Agent": "source-ledger-check/1.0"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=30):
                return True
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return False
            time.sleep(30 * (attempt + 1))
    raise RuntimeError(f"không hỏi được {url}")


def main() -> int:
    doc = load()
    errs = validate(doc)
    if "--online" in sys.argv:
        for w in doc["works"]:
            for k in ("ws", "wp"):
                if w.get(k) and not page_exists(k, w[k]):
                    errs.append(f"{w['han']}: trang {k} «{w[k]}» không còn")
                time.sleep(1.5)
    for e in errs:
        print(e, file=sys.stderr)
    print(f"{len(doc['works'])} sách, {len(errs)} lỗi")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
