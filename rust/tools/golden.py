"""So kết quả bản Rust (`khk <môn> --jsonl`) với bản Python trên bộ ca mẫu của môn đó.

    python3 -I -B rust/tools/golden.py lich --khk rust/target/release/khk [--report out.txt]

Bản Python chạy trong cùng tiến trình (gọi `main()` của CLI với stdin giả) để nhanh. So sánh chặt:
đúng kiểu (số nguyên khác số thực, bool khác số), đủ khóa, danh sách đúng thứ tự. Thứ tự khóa của
object không tính. Với lỗi `INPUT_INVALID`, lời báo được phép khác (Python in nguyên văn lỗi của
thư viện). Khác biệt có chủ ý ghi ở docs/rust/KHAC_BIET.md.

Mã thoát: 0 khớp hết, 1 có khác biệt, 2 đầu vào không dùng được.
"""
from __future__ import annotations

import argparse
import contextlib
import importlib
import io
import json
import os
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
os.environ.setdefault("PYTHONDONTWRITEBYTECODE", "1")
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
from ca_mau import CA_MAU  # noqa: E402

CLI_PYTHON = {"lich": ("skills/khk-lich/scripts", "lich_cli"),
              "luc-hao": ("skills/khk-luc-hao/scripts", "luc_hao_cli"),
              "mai-hoa": ("skills/khk-mai-hoa/scripts", "mai_hoa_cli"),
              "bat-tu": ("skills/khk-bat-tu/scripts", "bat_tu_cli"),
              "tu-vi": ("skills/khk-tu-vi/scripts", "tuvi_cli"),
              "tam-thuc": ("skills/khk-tam-thuc/scripts", "tam_thuc_cli"),
              "trach-nhat": ("skills/khk-trach-nhat/scripts", "trach_nhat_cli")}


def _am_lich_py():
    """Hàm nối cho `khk am-lich`: gọi thẳng vn_lunar.py (không có CLI Python)."""
    sys.path.insert(0, str(REPO / "skills/khk-tu-vi/scripts"))
    vl = importlib.import_module("vn_lunar")

    def am(lu) -> dict:
        return {"ok": True, "year": lu.year, "month": lu.month, "day": lu.day, "is_leap": lu.is_leap,
                "year_stem": lu.year_stem, "year_branch": lu.year_branch}

    def chay(dong: str) -> tuple[object, str | None]:
        r = json.loads(dong)
        d, m, y = r["d"], r["m"], r["y"]
        try:
            if r["op"] == "s2l":
                return am(vl.solar_to_lunar(d, m, y)), None
            if r["op"] == "s2l_pre1968":
                return am(vl.solar_to_lunar_pre1968(d, m, y)), None
            if r["op"] == "l2s":
                return {"ok": True, "solar": list(vl.lunar_to_solar(d, m, y, r.get("leap", False)))}, None
            return {"ok": True, "solar": list(vl.add_days(d, m, y, r["n"]))}, None
        except vl.CalendarRangeError as e:
            return {"ok": False, "error": {"code": "CALENDAR_RANGE", "message": str(e)}}, None
        except ValueError as e:
            return {"ok": False, "error": {"code": "VALUE_ERROR", "message": str(e)}}, None

    return chay


PY_ADAPTER = {"am-lich": _am_lich_py}


def _nho_yaml() -> None:
    """Engine Trạch Nhật đọc lại các tệp YAML ở mỗi lần tìm (~0,1 s); nhớ kết quả đọc theo nội dung tệp
    và trả bản sao sâu, để bộ ca mẫu chạy nhanh mà kết quả không đổi."""
    import copy  # noqa: PLC0415
    import functools  # noqa: PLC0415

    import yaml  # noqa: PLC0415

    goc = yaml.safe_load
    doc = functools.lru_cache(maxsize=None)(goc)

    def safe_load(stream):
        return copy.deepcopy(doc(stream)) if isinstance(stream, str) else goc(stream)

    yaml.safe_load = safe_load


def _trach_nhat_text_py():
    """Hàm nối cho `khk trach-nhat-text`: chạy `main(argv)` của trach_nhat_cli.py, lấy stdout và mã thoát."""
    _nho_yaml()
    sys.path.insert(0, str(REPO / "skills/khk-trach-nhat/scripts"))
    mod = importlib.import_module("trach_nhat_cli")

    def chay(dong: str) -> tuple[object, str | None]:
        r = json.loads(dong)
        out, cu = io.StringIO(), sys.stdin
        sys.stdin = io.StringIO(r["stdin"])
        try:
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                try:
                    ma = mod.main(r["argv"])
                except SystemExit as e:
                    ma = e.code
        except Exception as e:  # Python sập
            return None, type(e).__name__
        finally:
            sys.stdin = cu
        return {"stdout": out.getvalue(), "exit": ma}, None

    return chay


PY_ADAPTER["trach-nhat-text"] = _trach_nhat_text_py


def _py_runner(mon: str):
    if mon in PY_ADAPTER:
        return PY_ADAPTER[mon]()
    if mon == "trach-nhat":
        _nho_yaml()
    thu_muc, ten = CLI_PYTHON[mon]
    sys.path.insert(0, str(REPO / thu_muc))
    mod = importlib.import_module(ten)

    def chay(dong: str) -> tuple[object, str | None]:
        out = io.StringIO()
        cu = sys.argv, sys.stdin
        sys.argv, sys.stdin = [ten, "--input", "-"], io.StringIO(dong)
        try:
            with contextlib.redirect_stdout(out):
                mod.main()
        except Exception as e:  # Python sập: ghi lại kiểu lỗi để so riêng
            return None, type(e).__name__
        finally:
            sys.argv, sys.stdin = cu
        return json.loads(out.getvalue()), None

    return chay


def _cung_kieu(a: object, b: object, duong: str, khac: list[str]) -> None:
    if type(a) is not type(b):
        khac.append(f"{duong}: kiểu {type(a).__name__} ≠ {type(b).__name__} ({a!r} ≠ {b!r})")
    elif isinstance(a, dict):
        assert isinstance(b, dict)
        for k in sorted(set(a) | set(b)):
            if k not in a or k not in b:
                khac.append(f"{duong}.{k}: chỉ có ở {'Python' if k in a else 'Rust'}")
            else:
                _cung_kieu(a[k], b[k], f"{duong}.{k}", khac)
    elif isinstance(a, list):
        assert isinstance(b, list)
        if len(a) != len(b):
            khac.append(f"{duong}: độ dài {len(a)} ≠ {len(b)}")
        for i, (x, y) in enumerate(zip(a, b)):
            _cung_kieu(x, y, f"{duong}[{i}]", khac)
    elif a != b:
        khac.append(f"{duong}: {a!r} ≠ {b!r}")


def _json_chuan(dong: str) -> bool:
    """JSON đúng chuẩn RFC 8259 (không có NaN, Infinity mà Python nhận còn Rust từ chối)."""
    def _cam(x: str) -> object:
        raise ValueError(x)
    try:
        json.loads(dong, parse_constant=_cam)
    except ValueError:
        return False
    return True


def _json_hong(dong: str) -> bool:
    """Python cũng không đọc được dòng này (CLI có `schema` báo `INVALID_INPUT` kèm lời của thư viện)."""
    try:
        json.loads(dong)
    except ValueError:
        return True
    return False


def _bo_loi_bao(kq: object) -> object:
    if isinstance(kq, dict) and isinstance(kq.get("error"), dict):
        return {**kq, "error": {k: v for k, v in kq["error"].items() if k != "message"}}
    return kq


def so_sanh(py: object, rs: object) -> list[str]:
    if isinstance(py, dict) and isinstance(rs, dict) and py.get("ok") is False and rs.get("ok") is False:
        if py["error"]["code"] == rs["error"]["code"] == "INPUT_INVALID":
            return []
        # Lục Hào, Mai Hoa: `main()` báo INVALID_INPUT kèm lời của thư viện (JSON hỏng, ValueError);
        # lời được phép khác, riêng lời "input phải là JSON object" là hằng số nên so nguyên.
        if (py["error"]["code"] == rs["error"]["code"] == "INVALID_INPUT"
                and py["error"]["message"] != "input phải là JSON object"):
            return [] if (py.get("schema"), py.get("ask_user")) == (rs.get("schema"), rs.get("ask_user")) \
                else ["INVALID_INPUT: schema hoặc ask_user khác"]
    khac: list[str] = []
    _cung_kieu(py, rs, "$", khac)
    return khac


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("mon", choices=sorted(CA_MAU))
    ap.add_argument("--khk", default=str(REPO / "rust/target/release/khk"))
    ap.add_argument("--report", help="ghi toàn bộ khác biệt vào tệp này")
    a = ap.parse_args()
    if not Path(a.khk).is_file():
        print(f"không thấy {a.khk}; chạy `cargo build --release` trong rust/", file=sys.stderr)
        return 2

    dong = [c if isinstance(c, str) else json.dumps(c, ensure_ascii=False) for c in CA_MAU[a.mon]()]
    rs = subprocess.run([a.khk, a.mon, "--jsonl"], input="\n".join(dong) + "\n", capture_output=True,
                        text=True, check=False)
    if rs.returncode != 0:
        print(f"khk thoát mã {rs.returncode}: {rs.stderr[:500]}", file=sys.stderr)
        return 2
    rs_kq = [json.loads(x) for x in rs.stdout.splitlines()]
    if len(rs_kq) != len(dong):
        print(f"khk trả {len(rs_kq)} dòng cho {len(dong)} ca", file=sys.stderr)
        return 2

    chay_py = _py_runner(a.mon)
    so_khop = so_sap = so_da_biet = 0
    bao_cao: list[str] = []
    for i, (vao, r) in enumerate(zip(dong, rs_kq)):
        p, sap = chay_py(vao)
        if sap is not None:
            # Python sập (ví dụ JSON gốc không phải object): Rust phải trả INPUT_INVALID.
            so_sap += 1
            if r.get("ok") is False and r["error"]["code"] == "INPUT_INVALID":
                so_khop += 1
                continue
            bao_cao.append(f"ca {i}: Python sập ({sap}), Rust trả {json.dumps(r, ensure_ascii=False)[:200]}\n  vào: {vao}")
            continue
        khac = so_sanh(p, r)
        if khac and _json_hong(vao) and _bo_loi_bao(p) == _bo_loi_bao(r):
            khac = []  # KHAC_BIET.md mục 3: JSON hỏng, lời báo là nguyên văn lỗi của thư viện JSON
        if khac and not _json_chuan(vao) and r.get("ok") is False \
                and r["error"]["code"] in ("INPUT_INVALID", "INVALID_INPUT"):
            so_da_biet += 1  # KHAC_BIET.md mục 1, 9, 10, 11: JSON có NaN / Infinity hoặc hỏng
            continue
        if khac:
            bao_cao.append(f"ca {i}: {len(khac)} chỗ khác\n  vào: {vao}\n  " + "\n  ".join(khac[:10]))
        else:
            so_khop += 1
    tong = len(dong)
    print(f"golden {a.mon}: {so_khop}/{tong} khớp, {so_da_biet} khác biệt đã biết, {len(bao_cao)} ca khác"
          f" (trong đó {so_sap} ca bản Python sập, Rust phải trả INPUT_INVALID)")
    for b in bao_cao[:5]:
        print(b)
    if a.report:
        Path(a.report).write_text("\n".join(bao_cao) + "\n", encoding="utf-8")
    return 1 if bao_cao else 0


if __name__ == "__main__":
    sys.exit(main())
