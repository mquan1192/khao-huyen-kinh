from pathlib import Path
import yaml,importlib.util
ROOT=Path(__file__).resolve().parents[2]; P=ROOT/'CURRENT_RUN13004'
spec=importlib.util.spec_from_file_location('m',P/'DLR/baifa_1_50_v3.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def d():return yaml.safe_load((P/'REGISTRIES/DLR_BAIFA_1_50_C21_V3.yaml').read_text(encoding='utf-8'))
def test_count(): assert len(d()['methods'])==50 and set(m.TITLES)==set(range(1,51))
def test_boundaries(): assert m.title(1)=='前後引從升遷吉' and m.title(50)=='二貴皆空虛喜期'
def test_no_auto_exec(): assert all(not m.executable(i) for i in range(1,51))
def test_guard(): assert 'NE' in d()['guard']
