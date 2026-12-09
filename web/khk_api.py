"""Lớp API mỏng của KHK: gọi đúng các CLI đã có trong skills/, không tính lại gì.

Mỗi môn = một CLI JSON in/out (`--input -`). API chạy CLI trong tiến trình con riêng:
- cô lập trạng thái engine giữa các lần gọi (engine nạp module qua importlib, có checksum);
- CLI là hợp đồng ổn định đã có test, nên web/API không phụ thuộc vào hàm nội bộ;
- mỗi lần gọi chỉ ~0,1–0,3 giây, đủ cho quy mô gia đình.

Không ghi dữ liệu người dùng ra đĩa, không log nội dung yêu cầu.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

REPO = Path(__file__).resolve().parents[1]
SKILLS = REPO / "skills"
MAX_INPUT_BYTES = 64 * 1024
# K-06: "Năm xem" (query_year) của Tử Vi, Bát Tự, Sổ vận mệnh; ngoài khoảng này CLI báo lỗi khó hiểu.
QUERY_YEAR_MIN, QUERY_YEAR_MAX = 1900, 2100
DEFAULT_TIMEOUT_S = float(os.environ.get("KHK_TIMEOUT_S", "30"))


@dataclass(frozen=True)
class Mon:
    key: str
    ten: str
    script: str
    mo_ta: str
    vi_du: dict[str, Any]
    formats: tuple[str, ...] = ("json",)
    # cờ --format riêng của CLI cho JSON (Sổ vận mệnh mặc định ra Markdown)
    json_flag: tuple[str, ...] = ()
    extra: dict[str, Any] = field(default_factory=dict)

    @property
    def path(self) -> Path:
        return SKILLS / self.script

    def public(self) -> dict[str, Any]:
        return {"key": self.key, "ten": self.ten, "mo_ta": self.mo_ta, "formats": list(self.formats),
                "vi_du": self.vi_du, "endpoint": f"/api/{self.key}"}


MON: dict[str, Mon] = {m.key: m for m in (
    Mon("tu-vi", "Tử Vi Đẩu Số", "khk-tu-vi/scripts/tuvi_cli.py",
        "Lá số 12 cung, 14 chính tinh, độ sáng theo Toàn Thư, tứ hóa năm sinh, đại hạn, tiểu hạn, lưu niên.",
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "query_year": 2026}),
    Mon("bat-tu", "Bát Tự (Tử Bình)", "khk-bat-tu/scripts/bat_tu_cli.py",
        "Tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên. Không tự định vượng nhược, dụng thần.",
        {"birth_time": "1990-05-15 14:30", "sex": "nam", "query_year": 2026}),
    Mon("lich", "Lịch tiết khí", "khk-lich/scripts/lich_cli.py",
        "Tứ trụ theo tiết khí JPL, 24 tiết khí của một năm, số ngày tới tiết để khởi đại vận.",
        {"action": "pillars", "birth_time": "1990-05-15 14:30", "utc_offset": 7}),
    Mon("luc-hao", "Lục Hào", "khk-luc-hao/scripts/luc_hao_cli.py",
        "An quẻ theo 增刪卜易: nạp giáp, thế ứng, lục thân, lục thần, tuần không, quẻ biến, phục thần.",
        {"question": "Hỏi việc", "cast_time": "2026-11-22 09:30", "lines": [7, 8, 9, 7, 6, 8], "useful": "妻財"},
        formats=("json", "text")),
    Mon("mai-hoa", "Mai Hoa Dịch Số", "khk-mai-hoa/scripts/mai_hoa_cli.py",
        "Khởi quẻ theo năm tháng ngày giờ hoặc theo số; thể dụng, hỗ, biến, thịnh suy theo mùa.",
        {"question": "Hỏi việc", "method": "time", "cast_time": "2026-11-22 09:30"},
        formats=("json", "text")),
    Mon("trach-nhat", "Trạch Nhật", "khk-trach-nhat/scripts/trach_nhat_cli.py",
        "Chọn ngày giờ cho một việc theo 協紀辨方書: thần sát, nghi kỵ, giờ, xung tuổi.",
        {"action": "嫁娶", "start_date": "2026-12-01", "end_date": "2026-12-31"},
        formats=("json", "text")),
    Mon("tam-thuc", "Tam Thức", "khk-tam-thuc/scripts/tam_thuc_cli.py",
        "Kỳ Môn Độn Giáp (qimen), Thái Ất tuế kế (taiyi), Thất Chính Tứ Dư (qizheng).",
        {"system": "qimen", "time": "2026-11-22 09:30"}),
    Mon("van-menh", "Sổ vận mệnh", "khk-van-menh/scripts/so_van_menh.py",
        "Gộp Tử Vi, Bát Tự, lời sách và nhật ký thành một sổ. Hồ sơ chỉ gửi kèm yêu cầu, máy chủ không lưu.",
        {"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nam", "utc_offset": 7,
         "query_year": 2026, "journal": []},
        formats=("json", "md"), json_flag=("--format", "json")),
)}


class ApiError(Exception):
    def __init__(self, status: int, code: str, message: str):
        super().__init__(message)
        self.status, self.code, self.message = status, code, message

    def body(self) -> dict[str, Any]:
        return {"ok": False, "error": {"code": self.code, "message": self.message}, "ask_user": []}


def _env() -> dict[str, str]:
    env = dict(os.environ)
    env["PYTHONDONTWRITEBYTECODE"] = "1"  # artifact/ niêm phong bằng checksum
    env["PYTHONIOENCODING"] = "utf-8"
    return env


def _call(args: list[str], stdin: str | None, timeout: float) -> subprocess.CompletedProcess:
    try:
        return subprocess.run([sys.executable, *args], input=stdin, capture_output=True, text=True,
                              encoding="utf-8", timeout=timeout, cwd=str(REPO), env=_env(), check=False)
    except subprocess.TimeoutExpired:
        raise ApiError(504, "TIMEOUT", f"tính quá {timeout:.0f} giây, đã dừng")


def run_mon(key: str, payload: Any, fmt: str = "json", timeout: float = DEFAULT_TIMEOUT_S) -> dict[str, Any]:
    """Chạy CLI của một môn. Trả dict có `ok`; lỗi nghiệp vụ của CLI (thiếu dữ kiện…) giữ nguyên `ask_user`."""
    mon = MON.get(key)
    if mon is None:
        raise ApiError(404, "MON_NOT_FOUND", f"không có môn '{key}'; xem GET /api/mon")
    if fmt not in mon.formats:
        raise ApiError(400, "FORMAT_INVALID", f"môn {key} chỉ hỗ trợ format: {', '.join(mon.formats)}")
    if not isinstance(payload, dict):
        raise ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    qy = payload.get("query_year")
    if isinstance(qy, (int, float)) and not isinstance(qy, bool) and not QUERY_YEAR_MIN <= qy <= QUERY_YEAR_MAX:
        raise ApiError(422, "QUERY_YEAR_OUT_OF_RANGE", f"năm xem phải từ {QUERY_YEAR_MIN} đến {QUERY_YEAR_MAX}")
    stdin = json.dumps(payload, ensure_ascii=False)
    if len(stdin.encode("utf-8")) > MAX_INPUT_BYTES:
        raise ApiError(413, "INPUT_TOO_LARGE", f"dữ liệu vượt {MAX_INPUT_BYTES // 1024} KB")

    args = [str(mon.path), "--input", "-"]
    if fmt == "json":
        args += list(mon.json_flag)
    else:
        args += ["--format", fmt]
    proc = _call(args, stdin, timeout)
    out = proc.stdout.strip()

    if fmt != "json":
        if proc.returncode not in (0, 2) or not out:
            raise ApiError(500, "CLI_FAILED", _tail(proc.stderr))
        result = {"ok": proc.returncode == 0, "format": fmt, "text": out}
        if not result["ok"]:  # lấy lại lỗi có cấu trúc (ask_user) bằng lần chạy JSON
            again = run_mon(key, payload, "json", timeout)
            result.update({k: again.get(k) for k in ("error", "ask_user") if k in again})
        return result

    try:
        result = json.loads(out)
    except json.JSONDecodeError:
        raise ApiError(500, "CLI_FAILED", _tail(proc.stderr))
    if not isinstance(result, dict):
        raise ApiError(500, "CLI_FAILED", "CLI trả JSON không phải object")
    result.setdefault("ok", proc.returncode == 0)
    return result


def trach_nhat_actions(timeout: float = DEFAULT_TIMEOUT_S) -> dict[str, str]:
    proc = _call([str(MON["trach-nhat"].path), "--list-actions"], None, timeout)
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError:
        raise ApiError(500, "CLI_FAILED", _tail(proc.stderr))


def release() -> str:
    try:
        return (SKILLS / "khao-huyen-kinh" / "VERSION").read_text(encoding="utf-8").strip()
    except OSError:
        return "unknown"


CLI_FAILED_MESSAGE = "phần tính toán gặp lỗi; thử lại sau, nếu vẫn lỗi thì báo người quản trị"


def _tail(text: str, n: int = 600) -> str:
    """Ghi đoạn cuối stderr vào log máy chủ (journal); trình duyệt chỉ nhận câu cố định (K-05).

    Traceback lộ đường dẫn và mã nguồn trên host, nên không gửi ra ngoài.
    """
    text = (text or "").strip()
    if text:
        print(f"khk_api: CLI lỗi: {text[-n:]}", file=sys.stderr, flush=True)
    return CLI_FAILED_MESSAGE
