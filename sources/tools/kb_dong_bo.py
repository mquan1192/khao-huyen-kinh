#!/usr/bin/env python3
"""Giữ KB của dự án (kb/khk/du-an/) khớp với repo.

KB có hai loại trang:
  - Trang sinh tự động: INDEX.md, _sources.md, modules/*.md. Script này dựng lại từ file trong repo
    (SKILL.md, script, sổ nguồn, bảng đối chiếu, thẻ tri thức, văn khấn, phong thủy, web, docs).
  - Trang viết tay: notes.md, topics/*.md. Script không sửa, chỉ liệt kê vào INDEX.md.

Dùng:
  python sources/tools/kb_dong_bo.py            kiểm: KB còn khớp repo không (mã thoát 1 nếu lệch)
  python sources/tools/kb_dong_bo.py --write    sinh lại trang tự động, tăng kb/VERSION, ghi kb/CHANGELOG.md
  python sources/tools/kb_dong_bo.py --hook     dùng cho hook mở phiên: cập nhật chỉ mục tìm kiếm, báo một dòng nếu KB lệch

Chỉ đọc file trong repo, không gọi mạng. Không import mã của engine niêm phong trong artifact/.
"""
from __future__ import annotations

import argparse
import ast
import datetime as _dt
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
import yaml  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
KB = ROOT / "kb" / "khk" / "du-an"
MODULES = KB / "modules"
VERSION = ROOT / "kb" / "VERSION"
CHANGELOG = ROOT / "kb" / "CHANGELOG.md"
QKB = ROOT / ".qkb" / "engine" / "scripts" / "qkb.py"
TAG = "[khk/du-an]"
AUTO = "<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->"
TEXT_EXT = {".md", ".py", ".yaml", ".yml", ".json", ".js", ".cjs", ".css", ".html", ".txt", ".sh", ".service", ".conf", ""}
SKIP_DIRS = {"__pycache__", ".pytest_cache", "node_modules"}

MON_TEN = {
    "bat_tu": "Bát Tự", "tu_vi": "Tử Vi", "luc_hao": "Lục Hào", "mai_hoa": "Mai Hoa", "trach_nhat": "Trạch Nhật",
    "ky_mon": "Kỳ Môn", "luc_nham": "Lục Nhâm", "thai_at": "Thái Ất", "that_chinh": "Thất Chính", "phong_thuy": "Phong thủy",
    "kinh_su": "Kinh sử", "nen_tang": "Sách nền",
}
SKILL_MON = {
    "khk-bat-tu": ["bat_tu"], "khk-tu-vi": ["tu_vi"], "khk-luc-hao": ["luc_hao"], "khk-mai-hoa": ["mai_hoa"],
    "khk-trach-nhat": ["trach_nhat"], "khk-tam-thuc": ["ky_mon", "thai_at", "that_chinh"],
}


# ---------------------------------------------------------------- đọc file

def rel(p: Path) -> str:
    return p.relative_to(ROOT).as_posix()


def files_under(*paths: str) -> list[Path]:
    """Mọi file dưới các đường dẫn (file hoặc thư mục), bỏ cache; thứ tự cố định."""
    out: list[Path] = []
    for s in paths:
        p = ROOT / s
        if p.is_file():
            out.append(p)
        elif p.is_dir():
            for d, dirs, names in os.walk(p):
                dirs[:] = sorted(x for x in dirs if x not in SKIP_DIRS)
                out.extend(Path(d) / n for n in sorted(names) if not n.endswith(".pyc"))
    return sorted(set(out), key=rel)


def digest_file(p: Path) -> str:
    data = p.read_bytes()
    if p.suffix.lower() in TEXT_EXT:
        data = data.replace(b"\r\n", b"\n")  # cùng kết quả trên Windows và Linux
    return hashlib.sha256(data).hexdigest()


def digest_many(ps: list[Path]) -> str:
    h = hashlib.sha256()
    for p in ps:
        h.update(rel(p).encode() + b"\0" + digest_file(p).encode() + b"\n")
    return h.hexdigest()[:12]


def text(p: Path) -> str:
    return p.read_text(encoding="utf-8").replace("\r\n", "\n")


def load_yaml(s: str):
    return yaml.safe_load(text(ROOT / s))


def cell(s) -> str:
    return re.sub(r"\s+", " ", str(s if s is not None else "")).replace("|", "\\|").strip()


def headings(p: Path, levels=(2, 3)) -> list[tuple[int, str, int]]:
    out, fence = [], False
    for i, line in enumerate(text(p).split("\n"), 1):
        if line.lstrip().startswith("```"):
            fence = not fence
        m = None if fence else re.match(r"^(#{1,6})\s+(.*\S)", line)
        if m and len(m.group(1)) in levels:
            out.append((len(m.group(1)), m.group(2), i))
    return out


def first_title(p: Path) -> str:
    for line in text(p).split("\n"):
        if line.startswith("# "):
            return line[2:].strip()
    return p.stem


def frontmatter(p: Path) -> dict:
    t = text(p)
    if not t.startswith("---\n"):
        return {}
    end = t.find("\n---", 4)
    try:
        return yaml.safe_load(t[4:end]) or {}
    except yaml.YAMLError:
        return {}


def py_doc(p: Path) -> str:
    """Dòng đầu docstring của file .py (đọc bằng ast, không chạy mã)."""
    try:
        doc = ast.get_docstring(ast.parse(text(p))) or ""
    except SyntaxError:
        return ""
    return doc.strip().split("\n")[0] if doc else ""


def count_tests(ps: list[Path]) -> int:
    return sum(len(re.findall(r"^\s*def test_", text(p), flags=re.M)) for p in ps if p.suffix == ".py" and "/tests/" in rel(p))


# ---------------------------------------------------------------- từng trang

def head(title: str, src: list[str], fs: list[Path]) -> list[str]:
    return [f"# {title}", "", AUTO, "",
            f"- Nguồn: {', '.join('`' + s + '`' for s in src)} · Số file: {len(fs)} · Dấu nguồn: `{digest_many(fs)}` · State: current", ""]


def outline(p: Path, levels=(2, 3), limit=60) -> list[str]:
    hs = headings(p, levels)
    out = [f"{'  ' * (lv - levels[0])}- {t} (`{rel(p)}:{n}`)" for lv, t, n in hs[:limit]]
    if len(hs) > limit:
        out.append(f"- … còn {len(hs) - limit} mục, xem `{rel(p)}`")
    return out or ["- (không có mục con)"]


def file_table(fs: list[Path], limit=40) -> list[str]:
    rows = ["| File | Dòng | Nội dung |", "|---|---|---|"]
    shown = [p for p in fs if "/tests/" not in rel(p)]
    for p in shown[:limit]:
        if p.suffix.lower() in TEXT_EXT:
            n = text(p).count("\n")
            what = py_doc(p) if p.suffix == ".py" else (first_title(p) if p.suffix == ".md" else "")
        else:
            n, what = "—", "file nhị phân"
        rows.append(f"| `{rel(p)}` | {n} | {cell(what)[:160]} |")
    if len(shown) > limit:
        rows.append(f"| … | | còn {len(shown) - limit} file |")
    return rows


def page_skill(name: str, ctx: dict) -> tuple[str, str, list[Path]]:
    base = f"skills/{name}"
    fs = files_under(base)
    sk = ROOT / base / "SKILL.md"
    fm = frontmatter(sk)
    L = head(f"{name}: {first_title(sk)}", [base + "/"], fs)
    L += ["## Dùng khi nào", "", cell(fm.get("description", "")), "", "## Các mục của SKILL.md", ""] + outline(sk)
    L += ["", "## File", ""] + file_table(fs)
    L += ["", f"Test: {count_tests(fs)} hàm `test_` trong `{base}/`."]
    mons = SKILL_MON.get(name, [])
    if mons:
        books = [w for w in ctx["works"] if w["mon"] in mons]
        L += ["", "## Sách trong sổ nguồn", "", "| Sách | Chữ Hán | Trạng thái |", "|---|---|---|"]
        L += [f"| {cell(w.get('vi'))} | {cell(w.get('han'))} | {cell(w.get('status'))} |" for w in books]
        L += ["", "Chi tiết: `sources/works.yaml`.", "", "## Điểm đối chiếu sách", "",
              "| Mã | Bảng | KHK chọn | Suy luận |", "|---|---|---|---|"]
        L += [f"| `{i['id']}` | {cell(i['ten'])} | {cell(i.get('khk'))} | {'có' if i.get('suy_luan') else ''} |"
              for i in ctx["dc"] if i["mon"] in mons]
        L += ["", "Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `sources/doi_chieu.yaml`."]
    return f"modules/{name}.md", "\n".join(L) + "\n", fs


def page_so_nguon(ctx: dict):
    src = ["sources/works.yaml", "sources/thu_muc.yaml", "sources/doc_sach_tong_hop.json", "sources/engine_index.json",
           "sources/README.md", "web/nguon_khac.yaml"]
    fs = files_under(*src)
    tong = ctx["doc_sach"].get("tong", {})
    L = head("Sổ nguồn cổ thư", src, fs)
    L += ["## Tổng số", "",
          f"- `sources/works.yaml`: {len(ctx['works'])} bộ KHK đã dùng hoặc đã tìm bản chép.",
          f"- `sources/thu_muc.yaml`: {len(ctx['thu_muc'])} bộ sách nền và sách hay dẫn, chưa đưa vào phép tính.",
          "- Sổ sách đã đọc (`sources/doc_sach_tong_hop.json`): " + ", ".join(f"{k} = {v}" for k, v in tong.items()) + ".",
          "", "## Số bộ theo môn", "", "| Môn | works.yaml | thu_muc.yaml |", "|---|---|---|"]
    for m in sorted({w["mon"] for w in ctx["works"]} | {w["mon"] for w in ctx["thu_muc"]}):
        L.append(f"| {MON_TEN.get(m, m)} (`{m}`) | {sum(w['mon'] == m for w in ctx['works'])} | {sum(w['mon'] == m for w in ctx['thu_muc'])} |")
    L += ["", "## Sách trong works.yaml", "", "| Mã | Sách | Chữ Hán | Môn | Trạng thái |", "|---|---|---|---|---|"]
    L += [f"| `{w['id']}` | {cell(w.get('vi'))} | {cell(w.get('han'))} | `{w['mon']}` | {cell(w.get('status'))} |" for w in ctx["works"]]
    L += ["", "## Quy ước", ""] + outline(ROOT / "sources/README.md")
    L += ["", "Kiểm: `python sources/tools/check_sources.py`, `python sources/tools/check_thu_muc.py`."]
    return "modules/so-nguon.md", "\n".join(L) + "\n", fs


def page_doi_chieu(ctx: dict):
    src = ["sources/doi_chieu.yaml", "docs/DOI_CHIEU_SACH.md", "sources/tools/doi_chieu.py"]
    fs = files_under(*src)
    doc = ctx["dc_doc"]
    L = head("Đối chiếu chéo giữa các sách", src, fs)
    L += ["## Quy tắc chọn", "", cell(doc.get("rule", "")), "",
          f"## {len(ctx['dc'])} điểm đối chiếu", "", "| Mã | Môn | Bảng | Câu hỏi | KHK chọn | Suy luận | Mã nguồn |", "|---|---|---|---|---|---|---|"]
    for i in ctx["dc"]:
        L.append(f"| `{i['id']}` | {MON_TEN.get(i['mon'], i['mon'])} | {cell(i['ten'])} | {cell(i.get('hoi'))} | {cell(i.get('khk'))} | "
                 f"{'có' if i.get('suy_luan') else ''} | {cell(i.get('khk_ref'))} |")
    L += ["", "Câu trích và lý do từng điểm: `docs/DOI_CHIEU_SACH.md`. Sinh lại: `python sources/tools/doi_chieu.py --write`."]
    return "modules/doi-chieu-sach.md", "\n".join(L) + "\n", fs


def page_the(ctx: dict):
    src = ["knowledge/cards.yaml", "knowledge/README.md", "knowledge/tools/cards.py"]
    fs = files_under(*src)
    cards = ctx["cards"]
    L = head("Thẻ tri thức cổ thư", src, fs)
    L += [f"## {len(cards)} thẻ", "", "| Môn | Loại | Số thẻ |", "|---|---|---|"]
    groups: dict = {}
    for c in cards:
        groups[(c.get("mon"), c.get("kind"))] = groups.get((c.get("mon"), c.get("kind")), 0) + 1
    L += [f"| {MON_TEN.get(m, m)} | `{k}` | {n} |" for (m, k), n in sorted(groups.items(), key=lambda x: (str(x[0][0]), str(x[0][1])))]
    by_src: dict = {}
    for c in cards:
        by_src[c.get("source_id")] = by_src.get(c.get("source_id"), 0) + 1
    L += ["", "## Số thẻ theo sách", "", "| Mã sách | Số thẻ |", "|---|---|"]
    L += [f"| `{s}` | {n} |" for s, n in sorted(by_src.items(), key=lambda x: str(x[0]))]
    tr = ctx["cards_doc"].get("translation", {})
    L += ["", f"Bản dịch: {cell(tr.get('by'))}; đã có người hiệu đính: {'có' if tr.get('reviewed') else 'chưa'}.",
          "Tra: `python knowledge/tools/cards.py --key <sao hoặc thập thần>`.", "", "## Quy ước", ""] + outline(ROOT / "knowledge/README.md")
    return "modules/the-tri-thuc.md", "\n".join(L) + "\n", fs


def page_van_khan(ctx: dict):
    src = ["knowledge/van_khan/", "knowledge/tools/van_khan.py"]
    fs = files_under(*src)
    bai = sorted((yaml.safe_load(text(p)) for p in files_under("knowledge/van_khan/bai") if p.suffix == ".yaml"),
                 key=lambda b: (str(b.get("nhom")), b.get("thu_tu", 0), b.get("id")))
    nguon = load_yaml("knowledge/van_khan/nguon.yaml").get("nguon", [])
    L = head("Văn khấn", src, fs)
    L += [f"## {len(bai)} lễ", "", "| Mã | Lễ | Nhóm | Lúc cúng |", "|---|---|---|---|"]
    L += [f"| `{b.get('id')}` | {cell(b.get('ten'))} | `{b.get('nhom')}` | {cell(b.get('khi_cung'))[:200]} |" for b in bai]
    L += ["", f"## {len(nguon)} nguồn", "", "| Mã | Tên | Loại |", "|---|---|---|"]
    L += [f"| `{n.get('id')}` | {cell(n.get('ten'))} | `{n.get('loai')}` |" for n in nguon]
    L += ["", "Điền bài: `python knowledge/tools/van_khan.py --bai <mã>`; kiểm: `--check`. Web: `web/van_khan_api.py`.",
          "", "## Quy ước", ""] + outline(ROOT / "knowledge/van_khan/README.md")
    return "modules/van-khan.md", "\n".join(L) + "\n", fs


def page_phong_thuy(ctx: dict):
    src = ["knowledge/phong_thuy/", "knowledge/tools/phong_thuy.py"]
    fs = files_under(*src)
    L = head("Phong thủy", src, fs)
    L += ["## Các mục", ""] + outline(ROOT / "knowledge/phong_thuy/README.md") + ["", "## File", ""] + file_table(fs)
    books = [w for w in ctx["works"] if w["mon"] == "phong_thuy"]
    L += ["", "## Sách trong sổ nguồn", "", "| Sách | Chữ Hán | Trạng thái |", "|---|---|---|"]
    L += [f"| {cell(w.get('vi'))} | {cell(w.get('han'))} | {cell(w.get('status'))} |" for w in books]
    L += ["", f"Sách nền trong `sources/thu_muc.yaml`: {sum(w['mon'] == 'phong_thuy' for w in ctx['thu_muc'])} bộ."]
    return "modules/phong-thuy.md", "\n".join(L) + "\n", fs


def page_web(ctx: dict):
    src = ["web/"]
    fs = files_under("web")
    L = head("Web và API nhúng", src, fs)
    L += ["## Các mục của web/README.md", ""] + outline(ROOT / "web/README.md")
    server = text(ROOT / "web/server.py")
    routes = sorted(set(re.findall(r"[\"'](/api/[A-Za-z0-9_\-/]+)[\"']", server)))
    L += ["", f"## Đường dẫn API thấy trong `web/server.py` ({len(routes)})", ""] + [f"- `{r}`" for r in routes]
    code = [p for p in fs if p.suffix == ".py" and "/tests/" not in rel(p)]
    L += ["", "## Mã Python", ""] + file_table(code)
    static = [p for p in fs if "/static/" in rel(p)]
    L += ["", f"File tĩnh trong `web/static/`: {len(static)}. Test: {count_tests(fs)} hàm `test_` trong `web/tests/`."]
    return "modules/web-api.md", "\n".join(L) + "\n", fs


def page_tai_lieu(ctx: dict):
    src = ["README.md", "docs/", "CLAUDE.md", "migration_tools/verify_source.py"]
    fs = files_under(*src)
    L = head("Tài liệu dự án và cách kiểm", src, fs)
    for p in [ROOT / "README.md"] + [d for d in files_under("docs") if d.suffix.lower() == ".md"]:  # bỏ ảnh docs/anh/
        L += [f"## {first_title(p)} (`{rel(p)}`)", ""] + outline(p, levels=(2,), limit=30) + [""]
    L += ["## Kiểm trước khi merge", "", "Bốn bước trong `README.md`, mục \"Kiểm tra trước khi merge\". Bước 2 (pytest) có kiểm KB còn khớp repo."]
    return "modules/tai-lieu.md", "\n".join(L) + "\n", fs


# ---------------------------------------------------------------- dựng cả KB

def context() -> dict:
    dc_doc = load_yaml("sources/doi_chieu.yaml")
    cards_doc = load_yaml("knowledge/cards.yaml")
    return {
        "works": load_yaml("sources/works.yaml")["works"], "thu_muc": load_yaml("sources/thu_muc.yaml")["works"],
        "dc_doc": dc_doc, "dc": dc_doc["items"], "cards_doc": cards_doc, "cards": cards_doc["cards"],
        "doc_sach": json.loads(text(ROOT / "sources/doc_sach_tong_hop.json")),
    }


def build() -> dict[str, str]:
    """Trả về {đường dẫn trong kb/khk/du-an: nội dung} của mọi trang tự động."""
    ctx = context()
    pages: list[tuple[str, str, list[Path]]] = []
    for d in sorted(p.name for p in (ROOT / "skills").iterdir() if (p / "SKILL.md").is_file()):
        pages.append(page_skill(d, ctx))
    pages += [f(ctx) for f in (page_so_nguon, page_doi_chieu, page_the, page_van_khan, page_phong_thuy, page_web, page_tai_lieu)]

    out = {name: body for name, body, _ in pages}

    src_rows: dict[str, list[str]] = {}
    for name, _, fs in pages:
        for p in fs:
            src_rows.setdefault(rel(p), []).append(name)
    S = ["# khk/du-an: nguồn đã nạp", "", AUTO, "",
         f"Tổng {len(src_rows)} file nguồn. Dấu = 12 ký tự đầu sha256 (dòng mới chuẩn hóa về LF).", "",
         "| Path | Size | Dấu | Knowledge files | State |", "|---|---|---|---|---|"]
    for path in sorted(src_rows):
        p = ROOT / path
        raw = p.read_bytes()
        size = len(raw.replace(b"\r\n", b"\n")) if p.suffix.lower() in TEXT_EXT else len(raw)
        pages_of = ", ".join("`" + n + "`" for n in src_rows[path])
        S.append(f"| `{path}` | {size} | `{digest_file(p)[:12]}` | {pages_of} | current |")
    out["_sources.md"] = "\n".join(S) + "\n"

    hand = [KB / "notes.md"] + sorted((KB / "topics").glob("*.md"))
    I = ["# khk/du-an: mục lục KB", "", AUTO, "",
         "- Phạm vi: toàn bộ repo Khảo Huyền Kinh (các môn, sổ nguồn, thẻ tri thức, văn khấn, phong thủy, web, tài liệu).",
         "- Đường dẫn: tính từ gốc repo. Dấu nguồn từng file: `_sources.md`.", "",
         "## Tìm ở đâu", "", "| Câu hỏi về | Trang |", "|---|---|"]
    for name, body, _ in pages:
        I.append(f"| {cell(body.split(chr(10), 1)[0][2:])} | `{name}` |")
    for p in hand:
        if p.is_file():
            I.append(f"| {cell(first_title(p))} | `{p.relative_to(KB).as_posix()}` |")
    I += ["", "## Trang", "", "| File | Nguồn | Dấu nguồn | State | Loại |", "|---|---|---|---|---|"]
    for name, body, fs in pages:
        m = re.search(r"- Nguồn: (.*?) · Số file", body)
        I.append(f"| `{name}` | {m.group(1) if m else ''} | `{digest_many(fs)}` | current | tự động |")
    for p in hand:
        if p.is_file():
            I.append(f"| `{p.relative_to(KB).as_posix()}` | quyết định của chủ dự án, ghi chú viết tay | — | current | viết tay |")
    out["INDEX.md"] = "\n".join(I) + "\n"
    return out


def diff(pages: dict[str, str]) -> list[str]:
    """Danh sách trang lệch: thiếu, khác nội dung, hoặc trang tự động thừa."""
    bad = [n for n, body in pages.items() if not (KB / n).is_file() or text(KB / n) != body]
    if MODULES.is_dir():
        bad += [f"modules/{p.name} (thừa)" for p in sorted(MODULES.glob("*.md")) if f"modules/{p.name}" not in pages]
    return bad


def bump(today: str) -> str:
    cur = VERSION.read_text(encoding="utf-8").strip() if VERSION.is_file() else ""
    m = re.match(r"^(\d{4}\.\d{2}\.\d{2})-(\d+)$", cur)
    n = int(m.group(2)) + 1 if m and m.group(1) == today else 1
    return f"{today}-{n:02d}"


def write(pages: dict[str, str]) -> list[str]:
    changed = diff(pages)
    if not changed:
        return []
    MODULES.mkdir(parents=True, exist_ok=True)
    for name, body in pages.items():
        (KB / name).write_text(body, encoding="utf-8", newline="\n")
    for p in MODULES.glob("*.md"):
        if f"modules/{p.name}" not in pages:
            p.unlink()
    now = _dt.datetime.now(_dt.timezone(_dt.timedelta(hours=7)))
    ver = bump(now.strftime("%Y.%m.%d"))
    VERSION.write_text(ver + "\n", encoding="utf-8", newline="\n")
    line = f"- {TAG} {ver} · {now.strftime('%Y-%m-%d %H:%M')} · {len(changed)} trang · kb_dong_bo · {', '.join(changed)[:300]}"
    log = CHANGELOG.read_text(encoding="utf-8").replace("\r\n", "\n").rstrip("\n").split("\n")
    first = next((i for i, x in enumerate(log) if x.startswith("- [")), len(log))
    if first == len(log) and log and log[-1] != "":
        log.append("")
        first = len(log)
    log.insert(first, line)
    CHANGELOG.write_text("\n".join(log) + "\n", encoding="utf-8", newline="\n")
    return changed


def update_index(timeout: float = 60) -> str:
    """Cập nhật chỉ mục tìm kiếm (.qkb/, không commit). Lỗi thì trả về câu báo, không ném."""
    if not QKB.is_file():
        return "chưa cài engine KB"
    try:
        have = (ROOT / ".qkb" / "cache").is_dir() and any((ROOT / ".qkb" / "cache").iterdir())
        r = subprocess.run([sys.executable, "-E", "-s", "-B", str(QKB), "update" if have else "build", "--format", "json"],
                           cwd=ROOT, capture_output=True, text=True, timeout=timeout)
        return "chỉ mục đã cập nhật" if r.returncode == 0 else "chỉ mục chưa cập nhật được (chạy qkb.py doctor)"
    except (OSError, subprocess.SubprocessError):
        return "chỉ mục chưa cập nhật được"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description="Giữ KB dự án khớp với repo.")
    g = ap.add_mutually_exclusive_group()
    g.add_argument("--write", action="store_true", help="sinh lại trang tự động")
    g.add_argument("--hook", action="store_true", help="dùng cho hook mở phiên: không bao giờ chặn")
    ap.add_argument("--no-index", action="store_true", help="không đụng chỉ mục tìm kiếm")
    a = ap.parse_args(argv)

    if a.hook:
        try:
            bad = diff(build())
            idx = update_index(20)
            ver = VERSION.read_text(encoding="utf-8").strip() if VERSION.is_file() else "?"
            msg = f"KB dự án v{ver} · {idx}"
            if bad:
                msg += f" · {len(bad)} trang lệch với repo, chạy: python sources/tools/kb_dong_bo.py --write"
            print(msg)
        except Exception as exc:  # hook không được làm hỏng phiên
            print(f"KB dự án: không kiểm được ({type(exc).__name__})")
        return 0

    pages = build()
    if a.write:
        changed = write(pages)
        print(f"Đã sinh lại {len(changed)} trang: {', '.join(changed)}" if changed else "KB đã khớp repo, không ghi gì.")
        if not a.no_index:
            print(update_index())
        return 0
    bad = diff(pages)
    if bad:
        print("KB lệch với repo ở các trang:\n  " + "\n  ".join(bad) + "\nChạy: python sources/tools/kb_dong_bo.py --write")
        return 1
    print(f"KB khớp repo: {len(pages)} trang tự động.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
