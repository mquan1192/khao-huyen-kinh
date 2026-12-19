"""Sinh web/static/nguon.json cho trang "Về KHK" từ sources/works.yaml, sources/thu_muc.yaml, web/nguon_khac.yaml,
sổ sách đã đọc sources/doc_sach_tong_hop.json, sổ phụ sách đọc tay sources/doc_sach_bo_sung.yaml
và số điểm trong sources/doi_chieu.yaml.

    python web/tools/gen_nguon.py           # kiểm file đang có còn khớp (thoát 1 nếu lệch)
    python web/tools/gen_nguon.py --write   # ghi lại

Máy chủ web không cần pyyaml: nó chỉ phát file JSON đã sinh. Test web/tests/test_nguon.py giữ cho hai bên khớp.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
WORKS = ROOT / "sources" / "works.yaml"
THU_MUC = ROOT / "sources" / "thu_muc.yaml"
KHAC = ROOT / "web" / "nguon_khac.yaml"
DOC = ROOT / "sources" / "doc_sach_tong_hop.json"
DOC_TAY = ROOT / "sources" / "doc_sach_bo_sung.yaml"
DOI_CHIEU = ROOT / "sources" / "doi_chieu.yaml"
CACH_DOC = {"toan_bo": "toan_bo", "doan_tim_trung": "doan"}  # chua_doc: không ghi
OUT = ROOT / "web" / "static" / "nguon.json"

# Thứ tự và tên môn trên trang (môn hay dùng đứng trước).
MON = [("tu_vi", "Tử Vi"), ("bat_tu", "Bát Tự"), ("trach_nhat", "Chọn ngày và lịch"), ("phong_thuy", "Phong thủy, hướng nhà"),
       ("mai_hoa", "Mai Hoa"), ("luc_hao", "Lục Hào"), ("ky_mon", "Kỳ Môn"), ("luc_nham", "Lục Nhâm"), ("thai_at", "Thái Ất"),
       ("that_chinh", "Thất Chính, thiên văn"), ("nen_tang", "Dịch học, tượng số"),
       ("kinh_su", "Kinh sử, loại thư, bút ký")]
WIKI = {"ws": "https://zh.wikisource.org/wiki/", "wp": "https://zh.wikipedia.org/wiki/"}
LOP = ["trich", "so", "thu_muc"]  # đang trích trực tiếp; đã vào sổ nguồn; thư mục kinh điển của môn
# Trạng thái bản công khai, nói bằng lời thường.
BAN = {
    "PUBLIC_TRANSCRIPTION_LOCATED": "co",
    "PUBLIC_FACSIMILE_LOCATED": "co",
    "PUBLIC_TRANSCRIPTION_PARTIAL": "mot_phan",
    "SOURCE_LOCATED_ACCESS_RESTRICTED": "chua_lay_duoc",
    "SOURCE_NOT_LOCATED_PUBLIC": "chua_tim_duoc",
}


def build() -> dict:
    works = yaml.safe_load(WORKS.read_text(encoding="utf-8"))
    khac = yaml.safe_load(KHAC.read_text(encoding="utf-8"))
    dung = khac["dang_dung"]
    known = {w["id"] for w in works["works"]}
    lost = sorted(set(dung) - known)
    if lost:
        raise SystemExit(f"dang_dung có id không nằm trong works.yaml: {lost}")
    mon_keys = [k for k, _ in MON]
    sach = []
    for w in works["works"]:
        eds = [e["url"] for e in w.get("editions") or [] if e.get("url")]
        sach.append({"han": w["han"], "vi": w["vi"], "mon": w["mon"], "soan": w["attribution"]["text"],
                     "lop": "trich" if w["id"] in dung else "so", "ban": BAN[w["status"]],
                     "url": eds[0] if eds else None,
                     "noi": None if not eds else "ws" if eds[0].startswith("https://zh.wikisource") else "khac"})
    seen = {s["han"] for s in sach}
    thu_muc = yaml.safe_load(THU_MUC.read_text(encoding="utf-8"))
    for w in thu_muc["works"]:
        if w["han"] in seen:
            raise SystemExit(f"thu_muc.yaml trùng sách: {w['han']}")
        seen.add(w["han"])
        noi = "ws" if w.get("ws") else "wp" if w.get("wp") else "khac"
        sach.append({"han": w["han"], "vi": w["vi"], "mon": w["mon"], "soan": w["soan"], "lop": "thu_muc", "ban": None,
                     "url": w["url"] if noi == "khac" else WIKI[noi] + w[noi].replace(" ", "_"), "noi": noi})
    so_doc = json.loads(DOC.read_text(encoding="utf-8"))
    read = {b["han"]: b for b in so_doc["bo"]}
    lost = sorted(read.keys() - seen)
    if lost:
        raise SystemExit(f"doc_sach_tong_hop.json có sách không nằm trong thư tịch: {lost}")
    for s in sach:
        b = read.get(s["han"])
        s["doc"] = {"cach": CACH_DOC[b["cach_doc"]], "chu": b["chu_da_doc"], "phieu": b["so_phieu"]} if b and b["cach_doc"] in CACH_DOC else None
    # Sổ phụ: sách đọc tay phần dùng tới, không có phiếu. Không được trùng sách đã có trong sổ chính.
    tay = yaml.safe_load(DOC_TAY.read_text(encoding="utf-8"))["bo"]
    ngay = [so_doc["ngay_doc"]]
    for b in tay:
        s = next((s for s in sach if s["han"] == b["han"]), None)
        if s is None:
            raise SystemExit(f"doc_sach_bo_sung.yaml có sách không nằm trong thư tịch: {b['han']}")
        if s["doc"]:
            raise SystemExit(f"doc_sach_bo_sung.yaml trùng sổ chính: {b['han']}")
        s["doc"] = {"cach": "tay", "chu": 0, "phieu": 0, "phan": b["phan"]}
        ngay.append(str(b["ngay_doc"]))
    t = so_doc["tong"]
    diem = len(yaml.safe_load(DOI_CHIEU.read_text(encoding="utf-8"))["items"])
    da_doc = sum(1 for s in sach if s["doc"])
    toan_bo = sum(1 for s in sach if s["doc"] and s["doc"]["cach"] == "toan_bo")
    doc = {"ngay": max(ngay), "bo": da_doc, "toan_bo": toan_bo, "mot_phan": da_doc - toan_bo, "chua_doc": len(sach) - da_doc,
           "chu": sum(s["doc"]["chu"] for s in sach if s["doc"]), "phieu": t["so_phieu"], "ty_le_khop": t["ty_le_khop"], "diem": diem}
    sach.sort(key=lambda s: (mon_keys.index(s["mon"]), LOP.index(s["lop"])))
    nhom = [{"key": g["key"], "ten": g["ten"], "glyph": g["glyph"], "ghi": g.get("ghi"),
             "muc": [{"ten": m["ten"], "phu": m.get("phu"), "ghi": m.get("ghi"), "url": m.get("url")} for m in g["muc"]]}
            for g in khac["nhom"]]
    return {"cap_nhat": max(str(works["access_date"]), str(thu_muc["access_date"])), "mon": [{"key": k, "ten": t} for k, t in MON if any(s["mon"] == k for s in sach)],
            "doc": doc, "sach": sach, "nhom": nhom}


def dumps(doc: dict) -> str:
    return json.dumps(doc, ensure_ascii=False, indent=1) + "\n"


def main() -> int:
    text = dumps(build())
    if "--write" in sys.argv:
        OUT.write_text(text, encoding="utf-8")
        return 0
    if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
        print("nguon.json lệch với sổ nguồn hoặc sổ sách đã đọc; chạy lại với --write", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
