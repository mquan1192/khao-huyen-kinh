from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c31_closure.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C31_EVIDENCE_CLOSURE_V1.yaml').read_text())
def test_closure_opens_c32(): assert m.closure([{'domain':'A','state':'BLOCKED'}])['may_open_c32']
def test_budget_only_direct_evidence(): assert m.can_spend_operator_budget({'evidence':'DIRECT_TEXT'}) and not m.can_spend_operator_budget({'evidence':'METADATA_ONLY'})
def test_calendar_remains_blocked(): assert next(x for x in d()['domains'] if x['domain']=='HISTORICAL_VN_CALENDAR')['state']=='BLOCKED_BY_TABLE'
def test_ziwei_access_state_refined(): assert next(x for x in d()['domains'] if x['domain']=='ZIWEI_JIELAN_1581')['state']=='SOURCE_LOCATED_ACCESS_RESTRICTED'
def test_empirical_unchanged(): assert m.empirical_state()=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
