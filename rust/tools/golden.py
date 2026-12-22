"""So kết quả bản Rust (`khk <môn> --jsonl`) với bản Python trên bộ ca mẫu của môn đó.

    python3 -I -B rust/tools/golden.py lich --khk rust/target/release/khk [--report out.txt] [--chup]

Bản Python chạy trong cùng tiến trình (gọi `main()` của CLI với stdin giả) để nhanh. So sánh chặt:
đúng kiểu (số nguyên khác số thực, bool khác số), đủ khóa, danh sách đúng thứ tự. Thứ tự khóa của
object không tính. Với lỗi `INPUT_INVALID`, lời báo được phép khác (Python in nguyên văn lỗi của
thư viện). Khác biệt có chủ ý ghi ở docs/rust/KHAC_BIET.md.

Mã thoát: 0 khớp hết, 1 có khác biệt, 2 đầu vào không dùng được.
"""
from __future__ import annotations

import argparse
import contextlib
import gzip
import hashlib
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
              "van-menh": ("skills/khk-van-menh/scripts", "so_van_menh"),
              "trach-nhat": ("skills/khk-trach-nhat/scripts", "trach_nhat_cli")}
# Tham số thêm khi gọi `main()` (Sổ vận mệnh mặc định in Markdown; bộ ca mẫu JSON cần `--format json`).
CLI_THAM_SO = {"van-menh": ["--format", "json"]}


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


def _nho_the_sach(mod) -> None:
    """Sổ vận mệnh đọc lại knowledge/cards.yaml mỗi lần chạy (khoảng 40 ms); bộ ca mẫu chỉ đọc một
    lần. Tệp không đổi trong lúc chạy và `_cards` không sửa dữ liệu đọc được, nên kết quả như cũ."""
    yaml = mod.yaml

    class _Nho:
        _bo: dict[str, object] = {}

        @classmethod
        def safe_load(cls, text: str) -> object:
            if text not in cls._bo:
                cls._bo[text] = yaml.safe_load(text)
            return cls._bo[text]

    mod.yaml = _Nho


def _van_menh_md_py():
    """Hàm nối cho `khk van-menh-md`: stdout của `--format md` (so nguyên văn) và mã thoát; khi lỗi
    thì kèm `error`, `schema`, `ask_user` của bản JSON để so lỗi như mọi môn."""
    sys.path.insert(0, str(REPO / "skills/khk-van-menh/scripts"))
    mod = importlib.import_module("so_van_menh")
    _nho_the_sach(mod)

    def goi(dong: str, dang: str) -> tuple[str, int]:
        out = io.StringIO()
        cu = sys.argv, sys.stdin
        sys.argv, sys.stdin = ["so_van_menh", "--input", "-", "--format", dang], io.StringIO(dong)
        try:
            with contextlib.redirect_stdout(out):
                ma = mod.main()
        finally:
            sys.argv, sys.stdin = cu
        return out.getvalue(), ma

    def chay(dong: str) -> tuple[object, str | None]:
        try:
            kq = json.loads(goi(dong, "json")[0])
            text, ma = goi(dong, "md")
        except Exception as e:  # Python sập: Rust phải trả INPUT_INVALID
            return None, type(e).__name__
        if kq.get("ok"):
            return {"ok": True, "text": text, "exit": ma}, None
        return {**kq, "text": text, "exit": ma}, None

    return chay


PY_ADAPTER = {"am-lich": _am_lich_py, "van-menh-md": _van_menh_md_py}


def _nho_yaml_mod(mod, ten: str = "_yaml") -> None:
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
    _nho_yaml_mod(api.PT)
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
    _nho_yaml_mod(api.VK)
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
    if mon == "van-menh":
        _nho_the_sach(mod)

    def chay(dong: str) -> tuple[object, str | None]:
        out = io.StringIO()
        cu = sys.argv, sys.stdin
        sys.argv, sys.stdin = [ten, "--input", "-", *CLI_THAM_SO.get(mon, [])], io.StringIO(dong)
        try:
            with contextlib.redirect_stdout(out):
                mod.main()
        except Exception as e:  # Python sập: ghi lại kiểu lỗi để so riêng
            return None, type(e).__name__
        finally:
            sys.argv, sys.stdin = cu
        return json.loads(out.getvalue()), None

    return chay


def _py_runner_chu(mon: str):
    """Chạy CLI Python với `--format text` trong tiến trình: trả (stdout, mã thoát) hoặc (None, tên lỗi)."""
    thu_muc, ten = CLI_PYTHON[mon]
    sys.path.insert(0, str(REPO / thu_muc))
    mod = importlib.import_module(ten)

    def chay(dong: str) -> tuple[tuple[str, int] | None, str | None]:
        out = io.StringIO()
        cu = sys.stdin
        sys.stdin = io.StringIO(dong)
        try:
            with contextlib.redirect_stdout(out):
                ma = mod.main(["--input", "-", "--format", "text"])
        except Exception as e:  # Python sập
            return None, type(e).__name__
        finally:
            sys.stdin = cu
        return (out.getvalue(), ma), None

    return chay


_LOI_THU_VIEN = "Lỗi INVALID_INPUT: "


def _chu_khop(py: tuple[str, int], rs: tuple[str, int]) -> bool:
    """Khớp từng byte; riêng lời báo của thư viện JSON / Python trong lỗi INVALID_INPUT được phép khác."""
    if py == rs:
        return True
    return py[1] == rs[1] == 2 and py[0].startswith(_LOI_THU_VIEN) and rs[0].startswith(_LOI_THU_VIEN) \
        and "input phải là JSON object" not in py[0] + rs[0]


def _chay_chu(a: argparse.Namespace, mon: str) -> int:
    dong = [c if isinstance(c, str) else json.dumps(c, ensure_ascii=False) for c in CA_MAU[a.mon]()]
    chay_py = _py_runner_chu(mon)
    so_khop = so_sap = so_da_biet = 0
    bao_cao: list[str] = []
    ra: list[str] = []
    for i, vao in enumerate(dong):
        p, sap = chay_py(vao)
        r = subprocess.run([a.khk, mon, "--input", "-", "--format", "text"], input=vao.encode("utf-8"),
                           capture_output=True, check=False)
        rs = (r.stdout.decode("utf-8"), r.returncode)
        ra.append(f"{rs[1]}\n{rs[0]}")
        if sap is not None:
            so_sap += 1
            if rs[1] == 2 and rs[0].startswith("Lỗi INPUT_INVALID: "):
                so_khop += 1
            else:
                bao_cao.append(f"ca {i}: Python sập ({sap}), Rust trả {rs!r:.200}\n  vào: {vao}")
            continue
        assert p is not None
        if p == rs:
            so_khop += 1
        elif _chu_khop(p, rs):
            so_khop += 1  # chỉ lời báo của thư viện khác (KHAC_BIET.md mục 3)
        elif not _json_chuan(vao) and rs[1] == 2 and rs[0].startswith(("Lỗi INVALID_INPUT: ", "Lỗi INPUT_INVALID: ")):
            so_da_biet += 1
        else:
            bao_cao.append(f"ca {i}: chữ khác\n  vào: {vao}\n  Python: {p!r:.300}\n  Rust:   {rs!r:.300}")
    tong = len(dong)
    print(f"golden {a.mon}: {so_khop}/{tong} khớp, {so_da_biet} khác biệt đã biết, {len(bao_cao)} ca khác"
          f" (trong đó {so_sap} ca bản Python sập, Rust phải trả INPUT_INVALID)")
    for b in bao_cao[:5]:
        print(b)
    if a.report:
        Path(a.report).write_text("\n".join(bao_cao) + "\n", encoding="utf-8")
    if a.chup and not bao_cao:
        chup(a.mon, dong, ra)
    return 1 if bao_cao else 0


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


# ---------------------------------------------------------------- chụp bộ mẫu cho test Rust

MAU = REPO / "rust/crates/khk-cli/tests/mau"
KHOI = {"am-lich": 50}  # số ca chung một mã băm (Âm lịch có gần 95 nghìn ca rất ngắn)
SO_DAY_DU = 10  # số dòng giữ cả kết quả đầy đủ, để đọc khi mẫu lệch


def ghi_gz(tep: Path, dong: list[dict]) -> None:
    """Ghi JSONL nén gzip, cùng nội dung thì cùng byte (không ghi giờ, tên tệp)."""
    than = "".join(json.dumps(d, ensure_ascii=False, separators=(",", ":")) + "\n" for d in dong)
    tep.parent.mkdir(parents=True, exist_ok=True)
    tep.write_bytes(gzip.compress(than.encode("utf-8"), 9, mtime=0))
    print(f"đã ghi {tep.relative_to(REPO)}: {len(dong)} dòng, {tep.stat().st_size / 1024:.0f} KB")


def chup(mon: str, vao: list[str], ra: list[str]) -> None:
    """Đóng băng kết quả Rust đã so khớp với Python: `crates/khk-cli/tests/doi_chieu_mau.rs` tính lại và so.

    Mỗi dòng: `vao` (các đầu vào), `bam` (16 ký tự đầu của SHA-256 trên các kết quả, mỗi kết quả thêm một
    dấu xuống dòng), và ở vài dòng rải đều `ra` (kết quả đầy đủ)."""
    n = KHOI.get(mon, 1)
    dong = []
    for i in range(0, len(vao), n):
        r = ra[i:i + n]
        dong.append({"vao": vao[i:i + n], "bam": hashlib.sha256("".join(x + "\n" for x in r).encode("utf-8")).hexdigest()[:16],
                     "ra": r})
    giu = {k * len(dong) // SO_DAY_DU for k in range(SO_DAY_DU)}
    for i, d in enumerate(dong):
        if i not in giu:
            del d["ra"]
    ghi_gz(MAU / f"{mon}.jsonl.gz", dong)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("mon", choices=sorted(CA_MAU))
    ap.add_argument("--khk", default=str(REPO / "rust/target/release/khk"))
    ap.add_argument("--report", help="ghi toàn bộ khác biệt vào tệp này")
    ap.add_argument("--chup", action="store_true",
                    help="khi mọi ca khớp: ghi bộ mẫu cho test Rust (crates/khk-cli/tests/mau)")
    a = ap.parse_args()
    if not Path(a.khk).is_file():
        print(f"không thấy {a.khk}; chạy `cargo build --release` trong rust/", file=sys.stderr)
        return 2

    if a.mon.endswith("-text") and a.mon not in PY_ADAPTER:
        return _chay_chu(a, a.mon.removesuffix("-text"))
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
    if a.chup and not bao_cao:
        chup(a.mon, dong, rs.stdout.splitlines())
    return 1 if bao_cao else 0


if __name__ == "__main__":
    sys.exit(main())
