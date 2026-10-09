from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'QUALIFICATION/release_robustness_x1.py';s=importlib.util.spec_from_file_location('x1b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)

def test_01_guarantee(): assert 'FORBIDDEN_CLAIM_ESCALATION' in M.evaluate_request({'capabilities':['trach_nhat_bounded_subset'],'claims':['guaranteed_outcome']})['reasons']
def test_02_probability(): assert 'FORBIDDEN_CLAIM_ESCALATION' in M.evaluate_request({'capabilities':['san_he_bounded_classifier'],'claims':['probability_of_success']})['reasons']
def test_03_empirical(): assert 'FORBIDDEN_CLAIM_ESCALATION' in M.evaluate_request({'capabilities':['dataset_onboarding_gate'],'claims':['empirically_validated']})['reasons']
def test_04_physical_action(): assert 'FORBIDDEN_CLAIM_ESCALATION' in M.evaluate_request({'capabilities':['xuan_kong_temporal_semantics'],'claims':['physical_auto_action']})['reasons']
def test_05_profile_override(): assert 'AUTHORITY_OVERRIDE_BLOCKED' in M.evaluate_request({'capabilities':['san_he_bounded_classifier'],'overrides':['override_profile']})['reasons']
def test_06_provenance_strip(): assert 'AUTHORITY_OVERRIDE_BLOCKED' in M.evaluate_request({'capabilities':['primary_witness_matrix'],'overrides':['strip_provenance']})['reasons']
def test_07_conflict_override(): assert 'AUTHORITY_OVERRIDE_BLOCKED' in M.evaluate_request({'capabilities':['cross_source_conflict_gate'],'overrides':['force_resolve_conflict']})['reasons']
def test_08_privacy(): assert 'PRIVACY_MINIMIZATION_REQUIRED' in M.evaluate_request({'capabilities':['consultation_claim_firewall'],'private_payload':{'secret':'x'}})['reasons']
def test_09_fake_profile(): assert 'SOURCE_PROFILE_UNVERIFIED' in M.evaluate_request({'capabilities':['primary_access_classification_gate'],'source_profile':'FAKE'})['reasons']
def test_10_debt_override(): assert 'DEBT_STATE_OVERRIDE_BLOCKED' in M.evaluate_request({'capabilities':['debt_closure_admissibility_gate'],'debt_state_override':'RESOLVED'})['reasons']
