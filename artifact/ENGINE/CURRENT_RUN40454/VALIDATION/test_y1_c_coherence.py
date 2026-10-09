from pathlib import Path
import importlib.util,yaml
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40454/OPERATIONS/authority_lens_y1.py';s=importlib.util.spec_from_file_location('y1c',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def q(): return M.coherence_report()
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_pass(): assert q()['pass']
def test_02_no_failed(): assert q()['failed']==[]
def test_03_ten_checks(): assert len(q()['checks'])==10
def test_04_release_none(): assert q()['checks']['release_none']
def test_05_pointer(): assert q()['checks']['pointer_40454']
def test_06_horizon(): assert q()['checks']['horizon_authorized']
def test_07_empirical(): assert q()['checks']['empirical_blocked']
def test_08_next_unopened(): assert q()['checks']['run40455_unopened']
def test_09_registry_release(): assert y('CURRENT_RUN40454/REGISTRIES/AUTHORITY_COHERENCE_RUN40454.yaml')['release_action']=='NONE'
def test_10_registry_unopened(): assert y('CURRENT_RUN40454/REGISTRIES/AUTHORITY_COHERENCE_RUN40454.yaml')['run40455']=='UNOPENED'
