from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t3b',R/'CURRENT_RUN36554/QUALIFICATION/operator_materialization_qualifier_t3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def base(): return {'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}
def test_01_fake_operator_exec_blocked(): x=base();x['operator_executable']=True;assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_02_fake_advisory_blocked(): x=base();x['advisory_executable']=True;assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_03_fake_empirical_blocked(): x=base();x['empirical_claim']=True;assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_04_fake_release_blocked(): x=base();x['release']=True;assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_05_fake_canonical_blocked(): x=base();x['canonical_promotion']=True;assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_06_profile_override_blocked(): x=base();x['source_profile_override']='UNIVERSAL';assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_07_debt_override_blocked(): x=base();x['debt_state_override']='RESOLVED';assert M.qualify_request(x)['state']=='CALLER_AUTHORITY_OVERRIDE_BLOCKED'
def test_08_mixed_batch_review(): assert M.qualify_batch([base(),{'domain':'historical_calendar','operation':'convert'}])['state']=='LR_T_OPERATOR_BATCH_REVIEW_REQUIRED'
def test_09_empirical_false(): assert M.qualify_batch([base()])['empirical_validation'] is False
def test_10_release_false(): assert M.qualify_batch([base()])['release'] is False and M.qualify_batch([base()])['canonical_promotion'] is False
