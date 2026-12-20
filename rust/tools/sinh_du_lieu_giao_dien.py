"""Sinh dữ liệu giải nghĩa cho giao diện mới (web/giao-dien/du-lieu/) từ hai tệp của giao diện cũ.

    python3 -I -B rust/tools/sinh_du_lieu_giao_dien.py           # ghi tệp
    python3 -I -B rust/tools/sinh_du_lieu_giao_dien.py --check   # chỉ kiểm tệp đã commit còn khớp

Nguồn (không sửa ở chặng R4): web/static/glossary-data.js (GLOSS_ROWS, GLOSS_PLAIN) và
web/static/han.js (HAN_GROUPS, HAN_WORDS). Đọc bằng một bộ đọc nhỏ cho phần JavaScript chỉ có
hằng chuỗi, mảng, object và tên hằng chuỗi; gặp cú pháp khác thì dừng, không đoán.

Ra:
- tu-dien.json: {"muc": [[nhóm, thuật ngữ, lời thường, giải nghĩa theo sách, nguồn, [tên khác...]], ...]}
- chu-han.json: {"chu": {chữ: [âm, nghĩa]}, "cum": {cụm: [âm, nghĩa]}, "nhom": [[tên nhóm, "chữ..."], ...]}
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
NGUON_TU_DIEN = REPO / "web/static/glossary-data.js"
NGUON_HAN = REPO / "web/static/han.js"
RA = REPO / "web/giao-dien/du-lieu"


class LoiDoc(ValueError):
    pass


TOKEN = re.compile(
    r"""
    (?P<ws>\s+|//[^\n]*|/\*.*?\*/)
  | (?P<str>"(?:[^"\\\n]|\\.)*")
  | (?P<id>[A-Za-z_$][A-Za-z0-9_$]*)
  | (?P<num>-?\d+(?:\.\d+)?)
  | (?P<p>[\[\]{}(),:;=])
    """,
    re.S | re.X,
)


def tach(src: str) -> list[tuple[str, str]]:
    out, i = [], 0
    while i < len(src):
        m = TOKEN.match(src, i)
        if not m:
            raise LoiDoc(f"ký tự lạ ở vị trí {i}: {src[i:i + 30]!r}")
        i = m.end()
        kind = m.lastgroup
        if kind == "ws":
            continue
        out.append((kind, m.group()))
    return out


class Doc:
    def __init__(self, tokens: list[tuple[str, str]], hang: dict[str, object]):
        self.t, self.i, self.hang = tokens, 0, hang

    def xem(self) -> tuple[str, str]:
        return self.t[self.i] if self.i < len(self.t) else ("eof", "")

    def lay(self, gt: str | None = None) -> tuple[str, str]:
        tok = self.xem()
        if gt is not None and tok[1] != gt:
            raise LoiDoc(f"cần {gt!r}, gặp {tok[1]!r}")
        self.i += 1
        return tok

    def gia_tri(self) -> object:
        kind, v = self.xem()
        if kind == "str":
            self.i += 1
            return json.loads(v)
        if kind == "num":
            self.i += 1
            return json.loads(v)
        if kind == "id":
            self.i += 1
            if v not in self.hang:
                raise LoiDoc(f"tên chưa biết: {v}")
            return self.hang[v]
        if v == "[":
            self.i += 1
            arr = []
            while self.xem()[1] != "]":
                arr.append(self.gia_tri())
                if self.xem()[1] == ",":
                    self.i += 1
            self.lay("]")
            return arr
        if v == "{":
            self.i += 1
            obj = {}
            while self.xem()[1] != "}":
                k = self.lay()
                if k[0] == "str":
                    key = json.loads(k[1])
                elif k[0] == "id":
                    key = k[1]
                else:
                    raise LoiDoc(f"khóa lạ: {k[1]!r}")
                self.lay(":")
                obj[key] = self.gia_tri()
                if self.xem()[1] == ",":
                    self.i += 1
            self.lay("}")
            return obj
        raise LoiDoc(f"giá trị lạ: {v!r}")


def doc_hang(src: str, ten: list[str]) -> dict[str, object]:
    """Đọc các khai báo `const A = ..., B = ...;` ở đầu tệp, dừng sau khi có đủ `ten`."""
    tokens = tach(src)
    hang: dict[str, object] = {}
    d = Doc(tokens, hang)
    while not all(t in hang for t in ten):
        kind, v = d.lay()
        if kind == "eof":
            raise LoiDoc(f"thiếu {[t for t in ten if t not in hang]}")
        if v != "const":
            continue
        while True:
            name = d.lay()
            if name[0] != "id":
                raise LoiDoc(f"cần tên hằng, gặp {name[1]!r}")
            d.lay("=")
            hang[name[1]] = d.gia_tri()
            if d.xem()[1] == ",":
                d.i += 1
                continue
            d.lay(";")
            break
    return hang


def cat_phan_hang(src: str, ten_cuoi: str) -> str:
    """Phần đầu tệp tới hết khai báo `ten_cuoi` (bỏ phần mã chạy phía sau)."""
    m = re.search(rf"^const {ten_cuoi} = ", src, re.M)
    if not m:
        raise LoiDoc(f"không thấy const {ten_cuoi}")
    het = src.find("\n];", m.start())
    het2 = src.find("\n};", m.start())
    cuoi = min(x for x in (het, het2) if x >= 0)
    return src[: cuoi + 3]


def tu_dien() -> dict:
    src = NGUON_TU_DIEN.read_text(encoding="utf-8")
    hang = doc_hang(cat_phan_hang(src, "GLOSS_PLAIN"), ["GLOSS_ROWS", "GLOSS_PLAIN"])
    plain = hang["GLOSS_PLAIN"]
    muc = []
    for row in hang["GLOSS_ROWS"]:
        if not (isinstance(row, list) and len(row) >= 4 and all(isinstance(x, str) for x in row)):
            raise LoiDoc(f"dòng từ điển lạ: {row!r}")
        nhom, term, dinh_nghia, nguon, *aka = row
        muc.append([nhom, term, plain.get(term, dinh_nghia), dinh_nghia, nguon, aka])
    return {"muc": muc}


def chu_han() -> dict:
    src = NGUON_HAN.read_text(encoding="utf-8")
    hang = doc_hang(cat_phan_hang(src, "HAN_WORDS"), ["HAN_GROUPS", "HAN_WORDS"])
    chu: dict[str, list[str]] = {}
    nhom = []
    for ten, rows in hang["HAN_GROUPS"]:
        cac = []
        for c, am, nghia in rows:
            chu.setdefault(c, [am, nghia])
            cac.append(c)
        nhom.append([ten, "".join(cac)])
    cum = {w: [am, nghia] for w, am, nghia in hang["HAN_WORDS"]}
    return {"chu": chu, "cum": cum, "nhom": nhom}


def noi_dung() -> dict[str, str]:
    def dump(v: object) -> str:
        return json.dumps(v, ensure_ascii=False, separators=(",", ":")) + "\n"

    # nguon.json (trang Về QMystic): bản sao nguyên văn của web/static/nguon.json, để R5 gỡ web/static được.
    nguon = (REPO / "web/static/nguon.json").read_text(encoding="utf-8")
    return {"tu-dien.json": dump(tu_dien()), "chu-han.json": dump(chu_han()), "nguon.json": nguon}


def main() -> int:
    try:
        moi = noi_dung()
    except LoiDoc as e:
        print(f"sinh_du_lieu_giao_dien: {e}", file=sys.stderr)
        return 1
    if "--check" in sys.argv:
        lech = [t for t, s in moi.items() if not (RA / t).is_file() or (RA / t).read_text(encoding="utf-8") != s]
        if lech:
            print(f"{', '.join(lech)} lệch nguồn; chạy lại sinh_du_lieu_giao_dien.py", file=sys.stderr)
            return 1
        return 0
    RA.mkdir(parents=True, exist_ok=True)
    for t, s in moi.items():
        (RA / t).write_text(s, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
