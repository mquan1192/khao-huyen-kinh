from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c33_closure.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C33_DLR_TAIYI_CLOSURE_V1.yaml').read_text())
def test_capability_partial(): assert 'PARTIAL' in m.capability()['dlr'] and 'PARTIAL' in m.capability()['taiyi']
def test_unresolved_nonempty(): assert m.unresolved()['dlr'] and m.unresolved()['taiyi']
def test_no_full_claim(): assert not m.full_claim_allowed('dlr') and d()['full_claim'] is False
def test_new_predicates_exact_inventory(): assert set(d()['new_executable_core_predicates'])=={'元首課','官爵課','殃咎課','畢法51','畢法52'}
def test_empirical_unchanged(): assert m.empirical_state()=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
