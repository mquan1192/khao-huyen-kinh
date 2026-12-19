"""Kiểm sổ nguồn cổ thư và dựng chỉ mục engine.

    python sources/tools/check_sources.py           # kiểm works.yaml, so engine_index.json với engine
    python sources/tools/check_sources.py --write   # ghi lại engine_index.json
    python sources/tools/check_sources.py --online  # thêm: hỏi zh.wikisource xem từng trang còn tồn tại

Chỉ đọc artifact/ (không import gì từ đó), nên không làm hỏng niêm phong.
"""
from __future__ import annotations

import json
import subprocess
import sys
import time
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
WORKS = ROOT / "sources" / "works.yaml"
INDEX = ROOT / "sources" / "engine_index.json"
ENGINE = ROOT / "artifact" / "ENGINE"
SCAN_SUFFIXES = {".yaml", ".yml", ".json", ".md", ".py"}
STATUSES = {"PUBLIC_TRANSCRIPTION_LOCATED", "PUBLIC_TRANSCRIPTION_PARTIAL", "PUBLIC_FACSIMILE_LOCATED",
            "SOURCE_LOCATED_ACCESS_RESTRICTED", "SOURCE_NOT_LOCATED_PUBLIC"}
MON = {"bat_tu", "tu_vi", "luc_hao", "mai_hoa", "trach_nhat", "phong_thuy", "ky_mon", "luc_nham", "thai_at", "that_chinh"}
CONFIDENCE = {"established", "traditional", "uncertain"}
ROADMAP = {"GD1", "GD2", "GD3", "GD5", "GD6"}
KINDS = {"transcription", "facsimile"}


def load() -> dict:
    return yaml.safe_load(WORKS.read_text(encoding="utf-8"))


def validate(doc: dict) -> list[str]:
    errs: list[str] = []
    ids = set()
    for w in doc.get("works", []):
        wid = w.get("id", "?")
        if wid in ids:
            errs.append(f"{wid}: id trùng")
        ids.add(wid)
        for key in ("han", "vi", "mon", "attribution", "roadmap", "match", "editions", "status"):
            if key not in w:
                errs.append(f"{wid}: thiếu {key}")
        if w.get("status") not in STATUSES:
            errs.append(f"{wid}: status lạ {w.get('status')}")
        if w.get("mon") not in MON:
            errs.append(f"{wid}: mon lạ {w.get('mon')}")
        if w.get("roadmap") not in ROADMAP:
            errs.append(f"{wid}: roadmap lạ {w.get('roadmap')}")
        if (w.get("attribution") or {}).get("confidence") not in CONFIDENCE:
            errs.append(f"{wid}: attribution.confidence phải là {sorted(CONFIDENCE)}")
        eds = w.get("editions") or []
        located = w.get("status", "").startswith("PUBLIC_")
        if located and not eds:
            errs.append(f"{wid}: status {w['status']} mà không có bản nào")
        if not located and any(e.get("url") for e in eds):
            errs.append(f"{wid}: có url nhưng status chưa ghi đã định vị")
        for e in eds:
            if e.get("kind") not in KINDS:
                errs.append(f"{wid}: kind lạ {e.get('kind')}")
            if e.get("site") == "zh.wikisource":
                expect = "https://zh.wikisource.org/wiki/" + e["title"].replace(" ", "_")
                if e.get("url") != expect:
                    errs.append(f"{wid}: url không khớp title ({e.get('url')} != {expect})")
        if not w.get("match"):
            errs.append(f"{wid}: match rỗng")
    return errs


def build_index(doc: dict) -> dict:
    files = sorted(p for p in ENGINE.rglob("*") if p.is_file() and p.suffix in SCAN_SUFFIXES
                   and "__pycache__" not in p.parts and ".pytest_cache" not in p.parts)
    texts = {p: p.read_text(encoding="utf-8", errors="ignore") for p in files}
    out = {}
    for w in doc["works"]:
        hits = [str(p.relative_to(ROOT)) for p, t in texts.items() if any(m in t for m in w["match"])]
        out[w["id"]] = {"han": w["han"], "count": len(hits), "files": hits}
    return out


def check_online(doc: dict) -> list[str]:
    titles = [e["title"] for w in doc["works"] for e in w["editions"] if e.get("site") == "zh.wikisource"]
    args = ["curl", "-s", "-A", "khk-source-check/0.1 (research)", "-G", "https://zh.wikisource.org/w/api.php",
            "--data-urlencode", "action=query", "--data-urlencode", "format=json",
            "--data-urlencode", "titles=" + "|".join(titles)]
    for attempt in range(5):  # wikisource hay trả 429, thử lại có giãn cách
        out = subprocess.run(args, capture_output=True, text=True).stdout
        try:
            r = json.loads(out)
            break
        except json.JSONDecodeError:
            time.sleep(3 * (attempt + 1))
    else:
        return ["không hỏi được zh.wikisource (bị giới hạn tần suất?), thử lại sau"]
    return [f"không còn trên wikisource: {p['title']}" for p in r["query"]["pages"].values() if "missing" in p]


def main() -> int:
    doc = load()
    errs = validate(doc)
    index = build_index(doc)
    if "--write" in sys.argv:
        INDEX.write_text(json.dumps(index, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    elif not INDEX.exists() or json.loads(INDEX.read_text(encoding="utf-8")) != index:
        errs.append("engine_index.json lệch với engine: chạy --write")
    if "--online" in sys.argv:
        errs += check_online(doc)
    summary = {w: v["count"] for w, v in index.items()}
    print(json.dumps({"ok": not errs, "works": len(doc["works"]), "errors": errs, "engine_refs": summary},
                     ensure_ascii=False, indent=1))
    return 0 if not errs else 1


if __name__ == "__main__":
    sys.exit(main())
