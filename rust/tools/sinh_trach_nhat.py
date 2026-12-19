"""Sinh rust/crates/khk-trach-nhat/data/xjbf.json: các bảng YAML mà engine Trạch Nhật đọc.

    python3 -I -B rust/tools/sinh_trach_nhat.py           # ghi tệp
    python3 -I -B rust/tools/sinh_trach_nhat.py --check   # chỉ kiểm tệp đã commit còn khớp

Nguồn là các tệp YAML trong artifact/ENGINE mà skills/khk-trach-nhat/scripts/trach_nhat_cli.py nạp
(ENGINE_FILES, run 42854). Chỉ giữ phần engine thật sự dùng khi chọn ngày, chuẩn hóa sẵn cho bản Rust:

- bảng tháng (MONTH_FACTOR_PROFILE_XJBF_V20_31) và vòng 建除;
- công thức thần sát V3 rồi V4 C17, theo đúng thứ tự `dict.update` của engine (khóa trùng giữ vị trí cũ,
  lấy nội dung mới); tra theo tháng thành mảng 12 phần tử, thiếu tháng là `null` (engine bắt KeyError và bỏ qua);
- nghi kỵ theo việc (ACTION_RULES_V11_FULL_CANDIDATE): việc, nghi, kỵ, loại điều kiện, default_policy;
- bảng giờ quyển 32 đã kiểm (J1_VERIFIED_HOUR_TABLE_SUBSET).

Mỗi tệp nguồn được kiểm sha256 theo META/CHECKSUMS_FULL_RUN42854.sha256 trước khi đọc.
"""
from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

import yaml

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
ENGINE = REPO / "artifact/ENGINE"
DICH = REPO / "rust/crates/khk-trach-nhat/data/xjbf.json"
CHECKSUMS = ENGINE / "META/CHECKSUMS_FULL_RUN42854.sha256"

THANG = "CURRENT_RUN4204/TRACH_NHAT/MONTH_FACTOR_PROFILE_XJBF_V20_31.yaml"
V3 = "CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml"
V4 = "CURRENT_RUN11754/XJBF/FACTOR_FORMULAS_XJBF_V4_C17.yaml"
VIEC = "CURRENT_RUN4204/TRACH_NHAT/ACTION_RULES_V11_FULL_CANDIDATE.yaml"
GIO = "CURRENT_RUN26854/REGISTRIES/J1_VERIFIED_HOUR_TABLE_SUBSET.yaml"

KHOA_THANG_CAN_CHI = ["天徳", "天徳合", "月徳", "月徳合", "月空"]
KHOA_THANG_CHI = ["月破", "月厭", "月刑", "月害", "劫煞", "災煞", "月煞"]
MUA = ["spring", "summer", "autumn", "winter"]


def _doc(rel: str, sums: dict[str, str]) -> object:
    p = ENGINE / rel
    raw = p.read_bytes()
    if hashlib.sha256(raw).hexdigest() != sums.get(rel):
        raise SystemExit(f"checksum không khớp: {rel}")
    return yaml.safe_load(raw.decode("utf-8"))


def _ds_chuoi(x: object) -> list[str]:
    assert isinstance(x, list) and all(isinstance(v, str) for v in x), x
    return list(x)


def _cong_thuc(r: dict) -> dict:
    t, q = r["rule_type"], r["rule"]
    if t in ("MONTH_GANZHI_LOOKUP", "MONTH_STEM_LOOKUP", "MONTH_BRANCH_LOOKUP"):
        assert isinstance(q, dict)
        rule: object = [str(q[m]) if m in q else None for m in range(1, 13)]
    elif t in ("MONTH_GANZHI_SET", "MONTH_STEM_SET", "MONTH_BRANCH_SET"):
        assert isinstance(q, dict)
        rule = [_ds_chuoi(q[m]) if m in q else None for m in range(1, 13)]
    elif t in ("SEASON_STEM_SET", "SEASON_BRANCH_SET", "SEASON_GANZHI_SET"):
        assert isinstance(q, dict)
        rule = {s: (_ds_chuoi(q[s]) if s in q else None) for s in MUA}
    elif t in ("SEXAGENARY_SET", "DAY_BRANCH_SET"):
        rule = _ds_chuoi(q)
    elif t == "MONTH_TRIAD_OTHER_BRANCHES":
        rule = [_ds_chuoi(x) for x in q["triads"]]
    else:
        raise SystemExit(f"rule_type lạ: {t}")
    return {"factor": r["factor"], "rule_type": t, "rule": rule}


def noi_dung() -> str:
    sums = {}
    for line in CHECKSUMS.read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?\./(.+)$", line.strip())
        if m:
            sums[m.group(2)] = m.group(1).lower()

    thang_doc = _doc(THANG, sums)
    months = {int(k): v for k, v in thang_doc["months"].items()}
    thang = []
    for i in range(1, 13):
        m = months[i]
        o = {"month_branch": m["month_branch"]}
        o.update({k: m.get(k) for k in KHOA_THANG_CAN_CHI})
        o.update({k: m[k] for k in KHOA_THANG_CHI})
        thang.append(o)

    # Đúng thứ tự của UnifiedXJBFFactorEngineD1.__init__: V3 rồi update bằng V4.
    records: dict[str, dict] = {r["factor"]: r for r in _doc(V3, sums)["factors"]}
    records.update({r["factor"]: r for r in _doc(V4, sums)["factors"]})

    viec = []
    for r in _doc(VIEC, sums)["rules"]:
        viec.append({"source_section": r["source_section"], "actions": _ds_chuoi(r["actions"]),
                     "yi": _ds_chuoi(r["yi"]), "ji": _ds_chuoi(r["ji"]),
                     "conditions": [c["type"] for c in r.get("conditions", [])],
                     "default_policy": r.get("default_policy")})

    gio = {}
    for gz, row in _doc(GIO, sums)["days"].items():
        gio[gz] = [[b, _ds_chuoi(v)] for b, v in row["cells"].items()]

    out = {
        "_ghi_chu": "Sinh bởi rust/tools/sinh_trach_nhat.py từ artifact/ENGINE (run 42854). Không sửa tay.",
        "nguon": {rel: sums[rel] for rel in (THANG, V3, V4, VIEC, GIO)},
        "thang": thang,
        "kien_tru": _ds_chuoi(thang_doc["jianchu_cycle"]),
        "cong_thuc": [_cong_thuc(r) for r in records.values()],
        "viec": viec,
        "bang_gio": gio,
    }
    return json.dumps(out, ensure_ascii=False, indent=1) + "\n"


def main() -> int:
    moi = noi_dung()
    if "--check" in sys.argv:
        if not DICH.is_file() or DICH.read_text(encoding="utf-8") != moi:
            print(f"{DICH} lệch YAML của engine; chạy lại sinh_trach_nhat.py", file=sys.stderr)
            return 1
        return 0
    DICH.parent.mkdir(parents=True, exist_ok=True)
    DICH.write_text(moi, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
