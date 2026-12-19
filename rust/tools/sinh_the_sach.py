"""Sinh rust/crates/khk-van-menh/src/the_sach.rs: thẻ lời sách của knowledge/cards.yaml.

    python3 -I -B rust/tools/sinh_the_sach.py           # ghi tệp
    python3 -I -B rust/tools/sinh_the_sach.py --check   # chỉ kiểm tệp đã commit còn khớp

Sổ vận mệnh (skills/khk-van-menh/scripts/so_van_menh.py) đọc cards.yaml mỗi lần chạy; bản Rust
không đọc YAML mà dùng bảng sinh sẵn này, giữ nguyên thứ tự thẻ và nguyên văn từng trường.
"""
from __future__ import annotations

import sys
from pathlib import Path

import yaml

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
NGUON = REPO / "knowledge/cards.yaml"
DICH = REPO / "rust/crates/khk-van-menh/src/the_sach.rs"
TRUONG = ("id", "mon", "source_id", "page", "locator", "quote", "vi")


def _chuoi(s: object) -> str:
    if not isinstance(s, str):
        raise SystemExit(f"cards.yaml: trường không phải chuỗi: {s!r}")
    if any(ord(c) < 0x20 and c != "\n" for c in s):
        raise SystemExit(f"cards.yaml: ký tự điều khiển trong {s[:40]!r}")
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def noi_dung() -> str:
    the = yaml.safe_load(NGUON.read_text(encoding="utf-8"))["cards"]
    dong = [
        "//! Thẻ lời sách của `knowledge/cards.yaml`, sinh bởi `rust/tools/sinh_the_sach.py`. Không sửa tay.",
        "",
        "use crate::the::The;",
        "",
        "/// Mọi thẻ, đúng thứ tự trong `cards.yaml`.",
        "#[rustfmt::skip]",
        f"pub(crate) static THE: [The; {len(the)}] = [",
    ]
    for c in the:
        dong.append("    The {")
        for k in TRUONG:
            dong.append(f"        {k}: {_chuoi(c[k])},")
        dong.append(f"        keys: &[{', '.join(_chuoi(k) for k in c['keys'])}],")
        dong.append("    },")
    dong.append("];")
    return "\n".join(dong) + "\n"


def main() -> int:
    moi = noi_dung()
    if "--check" in sys.argv:
        if not DICH.is_file() or DICH.read_text(encoding="utf-8") != moi:
            print(f"{DICH} lệch knowledge/cards.yaml; chạy lại sinh_the_sach.py", file=sys.stderr)
            return 1
        return 0
    DICH.write_text(moi, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
