from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('g',R/'ORCHESTRATION/production_qualifier_v2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def base(**k):
 d=dict(integrity='PASS',capabilities=['PROFILE_SPECIFIC'],partial_disclosed=True,profiles_isolated=True,provenance_ready=True,dependency_dedup=True);d.update(k);return m.qualify(**d)
def test_declared_capability_can_qualify(): assert base()['status']=='QUALIFIED_WITHIN_DECLARED_CAPABILITY'
def test_partial_requires_disclosure(): assert base(capabilities=['PARTIAL'],partial_disclosed=False)['status']=='BLOCKED_PRODUCTION_QUALIFICATION'
def test_predictive_claim_blocked_without_evidence(): assert base(claim_class='PREDICTIVE_CLAIM')['status']=='BLOCKED_PRODUCTION_QUALIFICATION'
def test_computational_not_predictive(): assert m.claim_transition_allowed('COMPUTATIONAL_FACT','PREDICTIVE_CLAIM') is False
def test_formal_not_historical_identity(): assert m.claim_transition_allowed('FORMAL_MODEL','HISTORICAL_CLAIM') is False
