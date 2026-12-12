"""API Phong thủy: POST /api/phong-thuy.

    {"action": "toa_huong", "huong": 172.5}   → sơn của hướng và tọa, độ lệch khỏi tâm sơn
    {"action": "van", "nam": 2026}            → Tam nguyên, vận, sao chủ vận
    {"action": "son"}                         → 24 sơn (để vẽ vòng la bàn)
    {"action": "the_dat", "chon": ["thanh_long"]} → bảng kiểm thế đất quanh nhà theo sách, đếm câu khớp
    {"action": "bo_tri", "cung": "坎"}        → lời sách dặn bố trí nhà cho người cung đó (cửa, gian ở, bếp, giếng…)
    {"action": "ngu_hanh", "cung": "坎"}      → tám phương: sao hành gì vào phương hành gì, sách nói sao
    {"action": "noi_hinh", "chon": [...]}      → bảng kiểm trong nhà theo sách, đếm câu khớp
    {"action": "the_nuoc", "chon": [...]}      → bảng kiểm thế nước đồng bằng (sông, rạch, kênh quanh nhà) theo Thủy Long Kinh
    {"action": "boi_mach", "chon": [...]}      → bồi bổ và giữ mạch: câu sách về sửa thế đất, điều làm đứt mạch, khơi nước;
                                              "chon" là các mục thế đất đã bấm; kèm phần truyền thuyết (nhãn chưa có sách)
    {"action": "thuoc_lo_ban"}               → bảng Thước Lỗ Ban: tám cung, mặt sau, chỗ sách lệch, thước đang bán (tục lệ)
    {"action": "thuoc_lo_ban", "tac": 28}    → số đo theo tấc thước thợ rơi vào cung nào (Lỗ Ban Kinh), áp bạch;
                                              hoặc "cm" kèm "thuoc_tho_cm" (độ dài một thước thợ, sách không ghi)
    {"action": "xem_nha", "nguoi": ["坎"], "huong": 180, "bep": "艮", ...} → gộp các bước cho một căn, kèm cách sửa,
                                              tục lệ (nhãn chưa có sách); chung cư thêm "ban_cong" (độ) và "lay": cua | ban_cong
    {"action": "phi_tinh", "huong": 180, "nam": 2015} → Huyền Không theo Thẩm Thị Huyền Không Học: vận bàn, sơn tinh,
                                              hướng tinh, cách phạm; "van": 1–9 thay cho "nam"; "the": tu_dong | co | khong;
                                              "nam_xem": năm muốn xem (Ngũ Hoàng, Thái Tuế của năm đó với căn nhà,
                                              nước và đất cao theo vận của năm đó); "thang_xem": 1–12, tháng tiết
                                              (tháng 1 từ Lập Xuân), cần nam_xem: sao tháng và Ngũ Hoàng tháng

Chỉ là khung tra cứu, không chấm nhà. Dữ liệu và phép tính ở knowledge/tools/phong_thuy.py.
"""
from __future__ import annotations

import importlib.util
import sys

sys.dont_write_bytecode = True

from typing import Any

import khk_api as A

_spec = importlib.util.spec_from_file_location("khk_phong_thuy", A.REPO / "knowledge" / "tools" / "phong_thuy.py")
PT = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(PT)

FIELDS = {"toa_huong": {"huong"}, "van": {"nam"}, "son": set(), "the_dat": {"chon"}, "bo_tri": {"cung"}, "ngu_hanh": {"cung"}, "noi_hinh": {"chon"}, "boi_mach": {"chon", "nuoc"}, "the_nuoc": {"chon"},
          "thuoc_lo_ban": {"tac", "cm", "thuoc_tho_cm"},
          "phi_tinh": {"huong", "nam", "van", "the", "nam_xem", "thang_xem"},
          "xem_nha": {"nguoi", "huong", "cua", "bep", "phong", "the_dat", "noi_hinh", "the_nuoc", "ban_cong", "lay"}}


def build(payload: Any, run: Any = None) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise A.ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    action = payload.get("action")
    if action not in FIELDS:
        raise A.ApiError(422, "ACTION_UNKNOWN", "action là toa_huong, van, son, the_dat, bo_tri, ngu_hanh, noi_hinh, the_nuoc, boi_mach, thuoc_lo_ban, xem_nha hoặc phi_tinh")
    extra = set(payload) - FIELDS[action] - {"action"}
    if extra:
        raise A.ApiError(422, "FIELD_UNKNOWN", "trường không dùng: " + ", ".join(sorted(extra)))
    try:
        if action == "son":
            return {"ok": True, "schema": PT.SCHEMA,
                    "son": [{k: s[k] for k in ("han", "vi", "tam", "que", "que_vi")} for s in PT.load_son()]}
        if action == "the_dat":
            return PT.the_dat(payload.get("chon"))
        if action == "ngu_hanh":
            return PT.ngu_hanh(payload.get("cung"))
        if action == "noi_hinh":
            return PT.noi_hinh(payload.get("chon"))
        if action == "boi_mach":
            return PT.boi_mach(payload.get("chon"), payload.get("nuoc"))
        if action == "the_nuoc":
            return PT.the_nuoc(payload.get("chon"))
        if action == "thuoc_lo_ban":
            p = {k: v for k, v in payload.items() if k != "action"}
            return PT.thuoc_lo_ban(p) if p else PT.thuoc_lo_ban_bang()
        if action == "phi_tinh":
            return PT.phi_tinh({k: v for k, v in payload.items() if k != "action"})
        if action == "xem_nha":
            return PT.xem_nha({k: v for k, v in payload.items() if k != "action"})
        if action == "bo_tri":
            return PT.bo_tri(payload.get("cung"))
        if action == "toa_huong":
            return PT.toa_huong(payload.get("huong"))
        return PT.van_of(payload.get("nam"))
    except PT.PhongThuyError as e:
        raise A.ApiError(422, e.code, str(e))
