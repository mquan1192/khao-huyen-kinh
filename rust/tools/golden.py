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
              "tam-thuc": ("skills/khk-tam-thuc/scripts", "tam_thuc_cli")}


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


def _nho_yaml(mod, ten: str = "_yaml") -> None:
    """Đọc mỗi tệp YAML một lần cho cả bộ ca (bản Python đọc lại ở mỗi lần gọi, rất chậm).
    Mỗi lần gọi vẫn nhận bản sao mới (qua JSON), như `yaml.safe_load`."""
    goc, nho = getattr(mod, ten), {}

    def doc(x):
        if str(x) not in nho:
            nho[str(x)] = json.dumps(goc(x), ensure_ascii=False)
        return json.loads(nho[str(x)])

    setattr(mod, ten, doc)


def _api_web_py(ten_mo_dun: str, truoc=None):
    """Hàm nối cho `khk phong-thuy`, `khk van-khan`: gọi thẳng `build()` của web/*_api.py.
    Lỗi `ApiError` thành thân JSON như máy chủ trả; ngoại lệ khác là bản Python sập."""
    sys.path.insert(0, str(REPO / "web"))
    api = importlib.import_module(ten_mo_dun)
    loi_api = importlib.import_module("khk_api").ApiError

    def chay(dong: str) -> tuple[object, str | None]:
        try:
            payload = json.loads(dong)
            if truoc is not None:
                payload = truoc(api, payload)
            try:
                kq = api.build(payload)
            except loi_api as e:
                kq = e.body()
            return json.loads(json.dumps(kq, ensure_ascii=False)), None
        except Exception as e:  # noqa: BLE001  bản Python sập
            return None, type(e).__name__

    return api, chay


def _phong_thuy_py():
    api, chay = _api_web_py("phong_thuy_api")
    _nho_yaml(api.PT)
    return chay


def _van_khan_py():
    """`_today` (chỉ có ở bộ ca) cố định ngày hôm nay của `date.today()` trong van_khan.py."""
    goc = {}

    def truoc(api, payload):
        vk = api.VK
        goc.setdefault("date", vk.date)
        vk.date = goc["date"]
        if isinstance(payload, dict) and "_today" in payload:
            d0 = goc["date"].fromisoformat(payload.pop("_today"))

            class Ngay(goc["date"]):
                @classmethod
                def today(cls):
                    return d0

            vk.date = Ngay
        return payload

    api, chay = _api_web_py("van_khan_api", truoc)
    _nho_yaml(api.VK)
    return chay


def _the_co_thu_py():
    """`{"key": [...]}` chạy `cards.py --key=…`; `{}` hoặc `{"check": true}` chạy `cards.py --check`."""
    sys.path.insert(0, str(REPO / "knowledge/tools"))
    cards = importlib.import_module("cards")
    nho = json.dumps(cards.load(), ensure_ascii=False)
    cards.load = lambda: json.loads(nho)

    def chay(dong: str) -> tuple[object, str | None]:
        out = io.StringIO()
        cu = sys.argv
        try:
            r = json.loads(dong)
            keys = r.get("key", []) if isinstance(r, dict) else None
            if (not isinstance(r, dict) or set(r) - {"key", "check"} or not isinstance(keys, list)
                    or not all(isinstance(k, str) for k in keys) or not isinstance(r.get("check", False), bool)):
                raise TypeError("đầu vào là {\"key\": [chuỗi…]} hoặc {\"check\": true}")
            sys.argv = ["cards.py", *[f"--key={k}" for k in keys], *(["--check"] if r.get("check") else [])]
            with contextlib.redirect_stdout(out):
                cards.main()
        except Exception as e:  # noqa: BLE001
            return None, type(e).__name__
        finally:
            sys.argv = cu
        return json.loads(out.getvalue()), None

    return chay


PY_ADAPTER["phong-thuy"] = _phong_thuy_py
PY_ADAPTER["van-khan"] = _van_khan_py
PY_ADAPTER["the-co-thu"] = _the_co_thu_py


def _py_runner(mon: str):
    if mon in PY_ADAPTER:
        return PY_ADAPTER[mon]()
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
