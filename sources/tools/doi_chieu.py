"""Bảng đối chiếu chéo giữa các sách: kiểm cấu trúc, kiểm câu trích, sinh docs/DOI_CHIEU_SACH.md.

    python sources/tools/doi_chieu.py            # kiểm doi_chieu.yaml và file docs còn khớp (thoát 1 nếu lệch)
    python sources/tools/doi_chieu.py --write    # sinh lại docs/DOI_CHIEU_SACH.md
    python sources/tools/doi_chieu.py --online   # tải lại zh.wikisource, kiểm từng câu trích còn đúng nguyên văn

Cách chọn (chủ nhà dặn ngày 2026-11-26): lấy cách nhiều sách trùng nhất; khi lệch nhiều thì suy luận và ghi lý do.
Mỗi sách một phiếu cho một cách. Không import gì từ artifact/.
"""
from __future__ import annotations

import re
import subprocess
import sys
import time
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "sources" / "doi_chieu.yaml"
WORKS = ROOT / "sources" / "works.yaml"
THU_MUC = ROOT / "sources" / "thu_muc.yaml"
OUT = ROOT / "docs" / "DOI_CHIEU_SACH.md"
MON = [("bat_tu", "Bát Tự"), ("tu_vi", "Tử Vi"), ("luc_hao", "Lục Hào"), ("mai_hoa", "Mai Hoa"), ("trach_nhat", "Chọn ngày"),
       ("ky_mon", "Kỳ Môn"), ("luc_nham", "Lục Nhâm"), ("thai_at", "Thái Ất"), ("that_chinh", "Thất Chính Tứ Dư"), ("phong_thuy", "Hướng nhà")]
ANH = "archive.org/"  # trang của phiếu đọc trên ảnh bản khắc (archive.org/<mã mục>, tờ ...)
CHANGE = {"none": "Giữ nguyên", "note": "Giữ phép tính, thêm ghi chú trong kết quả", "added": "Thêm mới vào phép tính",
          "changed": "Đổi phép tính", "open": "Chưa làm, chờ thêm nguồn"}


def load() -> dict:
    return yaml.safe_load(DATA.read_text(encoding="utf-8"))


def works() -> dict[str, dict]:
    return {w["id"]: w for w in yaml.safe_load(WORKS.read_text(encoding="utf-8"))["works"]}


def validate(doc: dict) -> list[str]:
    errs: list[str] = []
    known, seen = works(), set()
    mons = {k for k, _ in MON}
    for it in doc.get("items", []):
        iid = it.get("id", "?")
        if iid in seen:
            errs.append(f"{iid}: id trùng")
        seen.add(iid)
        errs += [f"{iid}: thiếu {k}" for k in ("mon", "ten", "hoi", "readings", "chon", "khk", "change", "ly_do") if not it.get(k)]
        if it.get("mon") not in mons:
            errs.append(f"{iid}: mon lạ")
        if it.get("change") not in CHANGE:
            errs.append(f"{iid}: change phải là {sorted(CHANGE)}")
        keys = [r.get("key") for r in it.get("readings", [])]
        if len(keys) != len(set(keys)):
            errs.append(f"{iid}: key của readings trùng")
        if it.get("chon") not in keys:
            errs.append(f"{iid}: chon không phải một key")
        if it.get("khk") not in keys + ["none"]:
            errs.append(f"{iid}: khk không phải một key")
        if it.get("change") in ("none", "note", "added", "changed") and it.get("khk") != it.get("chon"):
            errs.append(f"{iid}: KHK chưa theo cách đã chọn mà change không phải 'open'")
        if it.get("chon") in keys and all(r.get("votes") for r in it["readings"]):
            t = tally(it)
            clear = t[it["chon"]] == max(t.values()) and list(t.values()).count(max(t.values())) == 1
            if not clear and it.get("suy_luan") is not True:
                errs.append(f"{iid}: cách chọn không phải đa số rõ ràng, phải ghi suy_luan: true và nêu lý do")
        for r in it.get("readings", []):
            if not r.get("value") or not r.get("votes"):
                errs.append(f"{iid}/{r.get('key')}: thiếu value hoặc votes")
            for v in r.get("votes", []):
                if v.get("source_id") not in known:
                    errs.append(f"{iid}/{r.get('key')}: source_id {v.get('source_id')} không có trong works.yaml")
                elif not known[v["source_id"]]["status"].startswith("PUBLIC_"):
                    errs.append(f"{iid}/{r.get('key')}: {v['source_id']} chưa có bản công khai, không được tính phiếu")
                if not v.get("page") or not v.get("quote"):
                    errs.append(f"{iid}/{r.get('key')}: phiếu thiếu page hoặc quote")
                elif str(v["page"]).startswith(ANH) and not v.get("note"):
                    errs.append(f"{iid}/{r.get('key')}: phiếu đọc trên ảnh ({v['page']}) phải có note nói tờ nào, chép thế nào")
    for row in doc.get("not_used", []) + doc.get("single_source", []):
        if row.get("source_id") not in known or not row.get("ly_do"):
            errs.append(f"not_used/single_source: {row.get('source_id')} không có trong works.yaml hoặc thiếu ly_do")
        elif not known[row["source_id"]]["status"].startswith("PUBLIC_"):
            errs.append(f"not_used/single_source: {row['source_id']} chưa có bản công khai")
    listed = {w["han"] for w in yaml.safe_load(THU_MUC.read_text(encoding="utf-8"))["works"]}
    for row in doc.get("thu_muc_da_doc", []):
        if row.get("han") not in listed or not row.get("ly_do"):
            errs.append(f"thu_muc_da_doc: {row.get('han')} không có trong thu_muc.yaml hoặc thiếu ly_do")
    for iid, titles in (doc.get("wikisource_khac") or {}).items():
        if iid not in seen or not titles:
            errs.append(f"wikisource_khac: {iid} không phải id của một điểm đối chiếu, hoặc rỗng")
    voted = {v["source_id"] for it in doc.get("items", []) for r in it.get("readings", []) for v in r.get("votes", [])}
    both = voted & {r["source_id"] for r in doc.get("not_used", [])}
    if both:
        errs.append(f"not_used: {sorted(both)} đã có phiếu ở trên")
    return errs


def tally(it: dict) -> dict[str, int]:
    """Số sách (không trùng) đứng về mỗi cách."""
    return {r["key"]: len({v["source_id"] for v in r["votes"]}) for r in it["readings"]}


def render(doc: dict) -> str:
    known = works()
    name = lambda sid: f"{known[sid]['vi']} ({known[sid]['han']})"  # noqa: E731
    items = doc["items"]
    books = sorted({v["source_id"] for it in items for r in it["readings"] for v in r["votes"]})
    out = ["# Đối chiếu chéo giữa các sách", "",
           "File này sinh tự động từ `sources/doi_chieu.yaml` bằng `python sources/tools/doi_chieu.py --write`. Đừng sửa tay.", "",
           f"Ngày đọc các bản chép: {doc['access_date']}. Mọi câu trích chép đúng từng chữ từ bản chép trên zh.wikisource, "
           "kể cả chữ giản thể và chữ bản chép viết nhầm; kiểm lại bằng `--online`. Câu trích từ một hàng bảng của "
           "Wikisource bỏ ký hiệu bảng `|`. Phiếu có trang bắt đầu bằng `archive.org/` là chép tay từ ảnh bản khắc "
           "(không có bản chữ để máy kiểm); ghi chú của phiếu nói tờ nào.", "",
           "**Cách chọn.** " + " ".join(doc["rule"].split()), "",
           f"Đã đối chiếu {len(items)} điểm trên {len(books)} bộ sách. "
           f"{sum(len(tally(it)) > 1 for it in items)} điểm có sách chép khác nhau; "
           f"{sum(bool(it.get('suy_luan')) for it in items)} điểm số sách không phân định được, phải quyết bằng suy luận; "
           f"{sum(it['change'] in ('added', 'changed') for it in items)} điểm làm thay đổi phép tính của KHK.", "",
           "## Tóm tắt", "", "| Môn | Điểm đối chiếu | Số sách theo từng cách | KHK dùng | Kết quả |", "|---|---|---|---|---|"]
    for mk, mv in MON:
        for it in (i for i in items if i["mon"] == mk):
            t = tally(it)
            votes = ", ".join(f"{k}: {n}" for k, n in t.items())
            out.append(f"| {mv} | [{it['ten']}](#{it['id']}) | {votes} | {it['khk'] if it['khk'] != 'none' else 'chưa có'} | {CHANGE[it['change']]} |")
    for mk, mv in MON:
        sub = [i for i in items if i["mon"] == mk]
        if not sub:
            continue
        out += ["", f"## {mv}"]
        for it in sub:
            out += ["", f'<a id="{it["id"]}"></a>', f"### {it['ten']}", "", f"Câu hỏi: {it['hoi']}", ""]
            if it.get("khk_ref"):
                out += [f"Chỗ tính trong KHK: `{it['khk_ref']}`", ""]
            for r in it["readings"]:
                mark = " (KHK chọn)" if r["key"] == it["chon"] else ""
                out += [f"**Cách {r['key']}{mark}: {r['value']}.** {tally(it)[r['key']]} sách.", ""]
                for v in r["votes"]:
                    line = f"- {name(v['source_id'])}, trang `{v['page']}`: 「{v['quote']}」"
                    if v.get("note"):
                        line += f" {v['note']}"
                    out.append(line)
                out.append("")
            how = "quyết bằng suy luận, " if it.get("suy_luan") else ""
            out += [f"**Kết luận ({how}{CHANGE[it['change']].lower()}).** " + " ".join(it["ly_do"].split())]
            other = (doc.get("wikisource_khac") or {}).get(it["id"])
            if other:
                out += ["", "Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên "
                        "chưa tính phiếu): " + "; ".join(other) + "."]
    out += ["", "## Sách đã dùng để đối chiếu", ""]
    out += [f"- {name(b)}: {sum(any(v['source_id'] == b for r in it['readings'] for v in r['votes']) for it in items)} điểm" for b in books]
    mon_vi = dict(MON)
    if doc.get("single_source"):
        out += ["", "## Môn chưa đối chiếu chéo được", "", "Các môn dưới đây mới có một sách có bản công khai, nên chưa có gì để so.", ""]
        out += [f"- {mon_vi[r['mon']]}: chỉ có {name(r['source_id'])}. {r['ly_do']}" for r in doc["single_source"]]
    if doc.get("not_used"):
        out += ["", "## Sách có bản công khai nhưng chưa góp được vào phép tính", ""]
        out += [f"- {name(r['source_id'])}: " + " ".join(r["ly_do"].split()) for r in doc["not_used"]]
    if doc.get("thu_muc_da_doc"):
        out += ["", "## Sách nền đã đọc mà chưa có điểm chung với phép tính", ""]
        out += [f"- {r['han']}: {r['ly_do']}" for r in doc["thu_muc_da_doc"]]
        if doc.get("thu_muc_con_lai"):
            out += ["", " ".join(doc["thu_muc_con_lai"].split())]
    rest = [w for w in known.values() if not w["status"].startswith("PUBLIC_")]
    if rest:
        out += ["", "## Sách chưa có bản công khai", "", "Chưa đọc được nên không tính phiếu, chỉ giữ tên trong sổ nguồn.", ""]
        out += [f"- {w['vi']} ({w['han']})" for w in rest]
    return "\n".join(out) + "\n"


def _raw(page: str) -> str:
    args = ["curl", "-s", "-A", "khk-source-check/0.1 (research)", "-G", "https://zh.wikisource.org/w/index.php",
            "--data-urlencode", f"title={page}", "--data-urlencode", "action=raw"]
    for attempt in range(5):
        text = subprocess.run(args, capture_output=True, text=True).stdout
        if text and not text.lstrip().startswith("<!DOCTYPE"):
            m = re.match(r"\s*#(?:REDIRECT|重定向)\s*\[\[([^\]|]+)", text, re.I)
            if "<pages index=" in text and "action=raw" in args:    # trang ghép từ ảnh: chữ chỉ có ở bản dựng
                args[-1] = "action=render"
                html = subprocess.run(args, capture_output=True, text=True).stdout
                return re.sub(r"<[^>]+>", "", html)
            return _raw(m.group(1).strip()) if m else text
        time.sleep(3 * (attempt + 1))
    raise RuntimeError(f"không tải được {page}")


def _wiki(text: str) -> str:
    """Đưa mã wiki về dạng câu trích: chú nhỏ {{SKnotes|x}}, {{YL|x}} thành 〔x〕, bỏ -{x}- và dấu thụt dòng."""
    text = re.sub(r"\{\{\s*(?:SK\s*notes?|SK\s*comment|YL)\s*\|\s*([^{}|]*)\}\}", r"〔\1〕", text)
    text = re.sub(r"-\{([^{}]*)\}-", r"\1", text)
    return re.sub(r"^[:;]+", "", text, flags=re.M)


def _flat(text: str) -> str:
    """Bỏ khoảng trắng và ký hiệu bảng wiki (|) để so câu trích."""
    return re.sub(r"[\s|]+", "", text)


def verify_online(doc: dict) -> list[str]:
    pages: dict[str, str] = {}
    errs = []
    for it in doc["items"]:
        for r in it["readings"]:
            for v in r["votes"]:
                if str(v["page"]).startswith(ANH):
                    continue  # chép tay từ ảnh bản khắc, không có bản chữ để tải về so
                if v["page"] not in pages:
                    pages[v["page"]] = _flat(_wiki(_raw(v["page"])))
                    time.sleep(1.5)
                if _flat(v["quote"]) not in pages[v["page"]]:
                    errs.append(f"{it['id']}/{r['key']}: không thấy nguyên văn trong {v['page']}: {v['quote'][:30]}")
    return errs


def main() -> int:
    doc = load()
    errs = validate(doc)
    if "--online" in sys.argv and not errs:
        errs = verify_online(doc)
    for e in errs:
        print(e, file=sys.stderr)
    if errs:
        return 1
    text = render(doc)
    if "--write" in sys.argv:
        OUT.write_text(text, encoding="utf-8")
    elif not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
        print("docs/DOI_CHIEU_SACH.md lệch với doi_chieu.yaml; chạy lại với --write", file=sys.stderr)
        return 1
    print(f"ok: {len(doc['items'])} điểm đối chiếu")
    return 0


if __name__ == "__main__":
    sys.exit(main())
