from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('u2b',R/'CURRENT_RUN37154/SEQUENCE/dataset_onboarding_u2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def real(): return M.inspect_candidate({'dataset_id':'REAL_CANDIDATE','provenance':'EXTERNAL_VERIFIABLE_SOURCE','schema_version':'1','source_vintage':'2026-09-18','collection_method':'DOCUMENTED','outcome_definition':'OUTCOME','rows':[[i] for i in range(80)],'real_dataset':True,'immutable':True})
def synth(): return M.inspect_candidate({'dataset_id':'SYN','provenance':'FIXTURE','schema_version':'1','source_vintage':'2026-09-18','collection_method':'TEST','outcome_definition':'OUTCOME','rows':[[i] for i in range(80)],'real_dataset':False,'immutable':True})
def test_01_synth_validation_blocked(): assert M.validation_readiness(synth(),['A'])['state']=='BLOCKED_NOT_REAL_IMMUTABLE_ONBOARDING_CANDIDATE'
def test_02_no_models_blocked(): assert M.validation_readiness(real(),[])['state']=='BLOCKED_NO_MODELS'
def test_03_real_pipeline_ready(): assert M.validation_readiness(real(),['A','B'])['state']=='VALIDATION_PIPELINE_READY'
def test_04_nested_integrity_ready(): assert M.validation_readiness(real(),['A'])['nested']['state']=='NESTED_INTEGRITY_PASS'
def test_05_prospective_required(): assert M.validation_readiness(real(),['A'])['prospective_validation_required'] is True
def test_06_budget_null_required(): assert M.validation_readiness(real(),['A'])['budget_matched_null_required'] is True
def test_07_readiness_not_validation(): assert M.validation_readiness(real(),['A'])['empirical_validated'] is False
def test_08_global_state_unchanged(): assert M.global_empirical_state()['state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_09_candidate_does_not_change_global(): assert M.global_empirical_state()['candidate_readiness_changes_global_state'] is False
def test_10_software_pass_not_empirical(): assert M.global_empirical_state()['software_test_pass_implies_empirical_validation'] is False
