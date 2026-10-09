from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('u2a',R/'CURRENT_RUN37154/SEQUENCE/dataset_onboarding_u2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def synth(): return {'dataset_id':'SYN','provenance':'FIXTURE','schema_version':'1','source_vintage':'2026-09-18','collection_method':'TEST','outcome_definition':'FIXTURE_OUTCOME','rows':[[i] for i in range(80)],'real_dataset':False,'immutable':True}
def real(): return {**synth(),'dataset_id':'REAL_CANDIDATE','provenance':'EXTERNAL_VERIFIABLE_SOURCE','collection_method':'DOCUMENTED','real_dataset':True,'immutable':True}
def test_01_missing_blocked(): assert M.inspect_candidate({})['state']=='BLOCKED_MISSING_ONBOARDING_METADATA'
def test_02_real_mutable_blocked(): x=real();x['immutable']=False;assert M.inspect_candidate(x)['state']=='BLOCKED_REAL_DATASET_NOT_IMMUTABLE'
def test_03_synth_rehearsal_ready(): assert M.inspect_candidate(synth())['state']=='SYNTHETIC_REHEARSAL_READY'
def test_04_synth_not_empirical_eligible(): assert M.inspect_candidate(synth())['empirical_eligible_for_validation'] is False
def test_05_real_candidate_ready_pending(): assert M.inspect_candidate(real())['state']=='REAL_DATASET_ONBOARDING_READY_VALIDATION_PENDING'
def test_06_real_candidate_empirical_eligible_only_for_validation(): assert M.inspect_candidate(real())['empirical_eligible_for_validation'] is True
def test_07_not_empirically_validated(): assert M.inspect_candidate(real())['empirical_validated'] is False
def test_08_no_predictive_claim(): assert M.inspect_candidate(real())['predictive_claim'] is False
def test_09_dataset_hash_deterministic(): assert M.inspect_candidate(real())['dataset_hash']==M.inspect_candidate(real())['dataset_hash']
def test_10_replay_hash_deterministic(): assert M.inspect_candidate(real())['replay_fingerprint_sha256']==M.inspect_candidate(real())['replay_fingerprint_sha256']
