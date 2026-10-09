from pathlib import Path
import importlib.util, sys
BASE=Path(__file__).resolve().parents[2]
P=BASE/'CURRENT_RUN27604/RUNTIME/safe_module_loader.py'
spec=importlib.util.spec_from_file_location('safe_loader_test',P);m=importlib.util.module_from_spec(spec);sys.modules['safe_loader_test']=m;spec.loader.exec_module(m)

def test_loader_registered(): assert sys.modules['safe_loader_test'] is m
def test_loader_callable(): assert callable(m.load_module)
def test_registry_exists(): assert (BASE/'CURRENT_RUN27604/REGISTRIES/K1_ZIWEI_TIMING_SOURCE_V1.yaml').exists()
def test_root_continuity(): assert (BASE/'CURRENT_RUN27554/00_READ_ME_FIRST.md').exists()
def test_no_work_required(): assert 'V0.17.x-DEV' in (BASE/'CURRENT_RUN27604/00_READ_ME_FIRST.md').read_text()
