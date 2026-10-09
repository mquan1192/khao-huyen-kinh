from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c34_closure.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d(): return yaml.safe_load((R/'REGISTRIES/C34_ZIWEI_QIZHENG_CLOSURE_V1.yaml').read_text())
def test_ziwei_partial(): assert m.capability()['ziwei'].startswith('PARTIAL_PROFILE_SPECIFIC')
def test_qizheng_absolute_blocked(): assert m.capability()['qizheng'].endswith('ABSOLUTE_BLOCKED')
def test_unresolved_present(): assert m.unresolved()['ziwei'] and m.unresolved()['qizheng']
def test_no_universal_claim(): assert m.universal_claim_allowed('ziwei') is False and d()['full_claim'] is False
def test_empirical_unchanged(): assert m.empirical_state()=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
