"""Sinh rust/crates/khk-dich/src/ten_que.rs: tên 64 quẻ (Hán, Việt) theo 八宮 từ bản Python.

    python3 -I -B rust/tools/sinh_ten_que.py           # ghi tệp
    python3 -I -B rust/tools/sinh_ten_que.py --check   # chỉ kiểm tệp đã commit còn khớp

Nguồn là skills/khk-luc-hao/scripts/khk_dich.py (đọc bảng Wikisource đã khóa sha256);
bản Rust không đọc lại bảng đó lúc chạy mà dùng bảng sinh sẵn này.
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "skills/khk-luc-hao/scripts"))
import khk_dich as D  # noqa: E402

DICH = REPO / "rust/crates/khk-dich/src/ten_que.rs"


def noi_dung() -> str:
    idx = D.hexagram_index()
    dong = [
        "//! Tên 64 quẻ theo 八宮, sinh bởi `rust/tools/sinh_ten_que.py`. Không sửa tay.",
        "//!",
        "//! Nguồn: `skills/khk-luc-hao/scripts/khk_dich.py` (bảng 增刪卜易/3/八卦各宮全圖, đã sửa lỗi chép).",
        "",
        "/// (tên Hán, tên Việt) theo thứ tự cung 乾兌離震巽坎艮坤, mỗi cung 8 quẻ từ 八純 tới 歸魂.",
        "pub(crate) const TEN_QUE: [(&str, &str); 64] = [",
    ]
    for p in D.PALACE_ORDER:
        for bits in D.palace_sequence(p):
            ten = idx[bits]["name"]
            dong.append(f'    ("{ten}", "{D.name_vi(ten)}"),')
    dong.append("];")
    return "\n".join(dong) + "\n"


def main() -> int:
    moi = noi_dung()
    if "--check" in sys.argv:
        if not DICH.is_file() or DICH.read_text(encoding="utf-8") != moi:
            print(f"{DICH} lệch bản Python; chạy lại sinh_ten_que.py", file=sys.stderr)
            return 1
        return 0
    DICH.write_text(moi, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
