"""PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider sources"""
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import check_sources as C  # noqa: E402


def test_works_valid():
    assert C.validate(C.load()) == []


def test_engine_index_up_to_date():
    doc = C.load()
    assert json.loads(C.INDEX.read_text(encoding="utf-8")) == C.build_index(doc)


def test_gd1_bat_tu_core_present():
    ids = {w["id"] for w in C.load()["works"] if w["mon"] == "bat_tu" and w["roadmap"] == "GD1"}
    assert {"yuanhai_ziping", "ziping_zhenquan", "ditiansui", "ditiansui_chanwei", "qiongtong_baojian"} <= ids


def test_engine_bazi_profiles_have_registered_source():
    """Mọi nguồn mà registry profile Bát Tự của engine nêu tên đều có trong sổ."""
    import yaml
    reg = sorted(C.ENGINE.glob("CURRENT_RUN*/REGISTRIES/BAZI_PROFILE_REGISTRY_E2_V1.yaml"))
    assert reg
    names = {p.get("source") for p in yaml.safe_load(reg[-1].read_text(encoding="utf-8"))["profiles"].values()}
    names.discard(None)
    known = [m for w in C.load()["works"] for m in w["match"]]
    for n in names:
        assert any(m in n for m in known), n
