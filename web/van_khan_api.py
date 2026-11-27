"""API Văn khấn: POST /api/van-khan.

    {"action": "list"}                                   → các nhóm và các lễ
    {"bai": "giao_thua", "ngay": "2027-02-05", "phat": true} → lễ đã điền ngày âm, can chi, Hành khiển

Chỗ trống của người dùng ({tin_chu}, {dia_chi}, {ho}, {nguoi_mat}, {ten_be}) được giữ nguyên để trình duyệt tự điền:
tên và địa chỉ không gửi lên máy chủ. Dữ liệu và phép điền ở knowledge/tools/van_khan.py.
"""
from __future__ import annotations

import importlib.util
import sys

sys.dont_write_bytecode = True

from datetime import date
from typing import Any

import khk_api as A

_spec = importlib.util.spec_from_file_location("khk_van_khan", A.REPO / "knowledge" / "tools" / "van_khan.py")
VK = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(VK)

SCHEMA_LIST = "KHK_VAN_KHAN_LIST_V1"


def build(payload: Any, run: Any = None) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise A.ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    if payload.get("action") == "list":
        rows = VK.listing()
        return {"ok": True, "schema": SCHEMA_LIST,
                "nhom": [{"key": k, "ten": v} for k, v in VK.NHOM.items() if any(r["nhom"] == k for r in rows)],
                "le": rows, "truong": [{"key": k, "vi": v} for k, v in VK.FIELDS.items()]}
    extra = set(payload) - {"bai", "ngay", "phat"}
    if extra:
        raise A.ApiError(422, "FIELD_UNKNOWN", "trường không dùng: " + ", ".join(sorted(extra)))
    bai = payload.get("bai")
    if not isinstance(bai, str) or not bai:
        raise A.ApiError(422, "BAI_REQUIRED", "cần mã lễ (bai)")
    phat = payload.get("phat", True)
    if not isinstance(phat, bool):
        raise A.ApiError(422, "PHAT_INVALID", "phat là true hoặc false")
    ngay = payload.get("ngay")
    d = None
    if ngay is not None:
        try:
            d = date.fromisoformat(ngay) if isinstance(ngay, str) and len(ngay) == 10 else None
        except ValueError:
            d = None
        if d is None:
            raise A.ApiError(422, "DATE_INVALID", "ngay theo dạng YYYY-MM-DD")
    try:
        return VK.fill(bai, d, phat=phat, keep_user=True)
    except VK.VanKhanError as e:
        raise A.ApiError(422, e.code, str(e))
