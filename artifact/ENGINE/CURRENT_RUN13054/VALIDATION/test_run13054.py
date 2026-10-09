from pathlib import Path
import yaml,importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN13054'
spec=importlib.util.spec_from_file_location('m',P/'DLR/baifa_51_100_v3.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def d():return yaml.safe_load((P/'REGISTRIES/DLR_BAIFA_51_100_C21_V3.yaml').read_text(encoding='utf-8'))
def test_count(): assert len(d()['methods'])==50 and set(m.TITLES)==set(range(51,101))
def test_52_corroborated(): assert m.title(52)=='罡塞鬼戶任謀為'
def test_conflict_preserved(): assert d()['source_conflicts'] and d()['source_conflicts'][0]['observed']=='51,53,53,54'
def test_no_full100(): assert m.full_100_operator_ready() is False
