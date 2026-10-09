\
from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c26_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C26_QUALIFICATION_RUN14654.yaml').read_text(encoding='utf-8'))
def test_qualifier_states(): assert m.valid_outcomes(d()['outcomes'])
def test_inventory_wording_guard(): assert 'NOT_129_UNIVERSAL_OPERATORS' in d()['outcomes']['xjbf_candidate_inventory']
def test_calendar_still_blocked(): assert d()['outcomes']['historical_calendar']=='BLOCKED_BY_TABLE'
def test_no_canonical_promotion(): assert d()['canonical_promotion'] is False
def test_no_empirical_claim(): assert m.empirical_claim_allowed(False) is False and d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
