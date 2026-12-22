"""Sinh dữ liệu JSON cho crate khk-tri-thuc từ các tệp YAML trong knowledge/ và sources/.

    python3 -I -B rust/tools/sinh_tri_thuc.py           # ghi tệp
    python3 -I -B rust/tools/sinh_tri_thuc.py --check   # chỉ kiểm tệp đã commit còn khớp YAML

Bản Rust không đọc YAML (không thêm thư viện); nó nhúng các tệp JSON này bằng `include_str!`.
Nội dung giữ nguyên như `yaml.safe_load` của bản Python đọc được (cùng kiểu số nguyên, số thực, chuỗi).

- phong_thuy.json: mỗi tệp knowledge/phong_thuy/*.yaml là một khóa (tên tệp bỏ đuôi).
- van_khan.json: nguon, hanh_khien, và "bai" là danh sách các lễ theo thứ tự tên tệp (như `load_bai`).
- luc_nham.json: thien_tuong, nguyet_tuong, khoa_the, cach_doc của knowledge/luc_nham/ (bộ mẫu và lá số trong
  sách chỉ để kiểm, không nhúng).
- tap_chiem.json: giai_mong, diem_theo_gio, tieu_luc_nham của knowledge/tap_chiem/.
- luc_hao.json: quy_tac, que_mau của knowledge/luc_hao/; luc_hao_kiem.json: bang_64_que và que_sach.json, chỉ
  dùng trong test của khk-dich.
- the_co_thu.json: "doc" là knowledge/cards.yaml, "works" là các mã sách trong sources/works.yaml.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
RA = REPO / "rust/crates/khk-tri-thuc/du_lieu"

import yaml  # noqa: E402


def _doc(p: Path) -> object:
    return yaml.safe_load(p.read_text(encoding="utf-8"))


def noi_dung() -> dict[str, object]:
    pt = {p.stem: _doc(p) for p in sorted((REPO / "knowledge/phong_thuy").glob("*.yaml"))}
    vk_dir = REPO / "knowledge/van_khan"
    vk = {"nguon": _doc(vk_dir / "nguon.yaml"), "hanh_khien": _doc(vk_dir / "hanh_khien.yaml"),
          "bai": [_doc(p) for p in sorted((vk_dir / "bai").glob("*.yaml"))]}
    ln = {ten: _doc(REPO / f"knowledge/luc_nham/{ten}.yaml")
          for ten in ("thien_tuong", "nguyet_tuong", "khoa_the", "cach_doc")}
    tc = {ten: _doc(REPO / f"knowledge/tap_chiem/{ten}.yaml")
          for ten in ("giai_mong", "diem_theo_gio", "tieu_luc_nham")}
    lh_dir = REPO / "knowledge/luc_hao"
    lh = {ten: _doc(lh_dir / f"{ten}.yaml") for ten in ("quy_tac", "que_mau")}
    lh_kiem = {"bang_64_que": _doc(lh_dir / "bang_64_que.yaml"),
               "que_sach": json.loads((lh_dir / "que_sach.json").read_text(encoding="utf-8"))}
    works = [w["id"] for w in _doc(REPO / "sources/works.yaml")["works"]]
    the = {"doc": _doc(REPO / "knowledge/cards.yaml"), "works": works}
    return {"phong_thuy.json": pt, "van_khan.json": vk, "luc_nham.json": ln, "tap_chiem.json": tc,
            "luc_hao.json": lh, "luc_hao_kiem.json": lh_kiem, "the_co_thu.json": the}


def _json(v: object) -> str:
    # allow_nan=False, default=None: dữ liệu không JSON được (ngày YAML, NaN) thì dừng ngay.
    return json.dumps(v, ensure_ascii=False, indent=1, allow_nan=False) + "\n"


def main() -> int:
    tep = {ten: _json(v) for ten, v in noi_dung().items()}
    if "--check" in sys.argv:
        lech = [ten for ten, s in tep.items()
                if not (RA / ten).is_file() or (RA / ten).read_text(encoding="utf-8") != s]
        if lech:
            print(f"{', '.join(lech)} lệch YAML gốc; chạy lại rust/tools/sinh_tri_thuc.py", file=sys.stderr)
            return 1
        return 0
    RA.mkdir(parents=True, exist_ok=True)
    for ten, s in tep.items():
        (RA / ten).write_text(s, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
