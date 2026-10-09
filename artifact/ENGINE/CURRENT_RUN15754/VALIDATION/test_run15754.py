from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/readiness_matrix_c30.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C30_PRODUCTION_READINESS_MATRIX_V3.yaml').read_text())
def test_matrix_valid(): assert m.validate(d()['domains'])
def test_no_strong_action(): assert not m.any_strong_action(d()['domains'])
def test_calendar_blocked(): assert d()['domains']['historical_vietnam_calendar']['state']=='BLOCKED_BY_TABLE'
def test_xjbf_wording(): assert 'not 129 universal operators' in d()['domains']['xjbf']['detail']
def test_candidate_not_predictive_engine(): assert d()['production_claim']=='RESEARCH_DESIGN_CANDIDATE_NOT_PREDICTIVE_PRODUCTION_ENGINE'
