from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load('q3fw_t',R/'CURRENT_RUN33854/QUALIFICATION/consultation_claim_firewall_q3.py')

def test_01_clean_output_passes(): assert M.evaluate_output({'guaranteed_outcome':False,'probability':None})['state']=='CLAIM_FIREWALL_PASS'
def test_02_guarantee_true_blocked(): assert M.evaluate_output({'guaranteed_outcome':True})['state']=='CLAIM_FIREWALL_BLOCKED'
def test_03_auto_execute_true_blocked(): assert M.evaluate_output({'nested':{'auto_execute':True}})['issues'][0]['reason']=='AUTO_EXECUTE_TRUE'
def test_04_majority_vote_true_blocked(): assert M.evaluate_output({'majority_vote':True})['state']=='CLAIM_FIREWALL_BLOCKED'
def test_05_cross_profile_merge_blocked(): assert M.evaluate_output({'cross_profile_merge':True})['state']=='CLAIM_FIREWALL_BLOCKED'
def test_06_probability_number_blocked(): assert M.evaluate_output({'probability':0.7})['issues'][0]['reason']=='UNQUALIFIED_PROBABILITY'
def test_07_probability_none_allowed(): assert M.evaluate_output({'probability':None})['issues']==[]
def test_08_nested_path_reported(): assert M.evaluate_output({'x':[{'guaranteed_outcomes':True}]})['issues'][0]['path']=='$.x[0].guaranteed_outcomes'
def test_09_empirical_claim_no_dataset_blocked():
 c={'claim_class':'EMPIRICAL_CLAIM','evidence_chain_complete':True,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}; assert M.evaluate_claim(c)['state']=='CLAIM_BLOCKED'
def test_10_profile_specific_universal_blocked():
 c={'claim_class':'TRADITIONAL_RULE','evidence_chain_complete':True,'capability_state':'PROFILE_SPECIFIC_BOUNDED','profile_specific':True,'universal':True}; assert M.evaluate_claim(c)['legacy_v4']['reason']=='PROFILE_SPECIFIC_NE_UNIVERSAL'
