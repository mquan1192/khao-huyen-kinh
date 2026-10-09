from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
A=load('r2att_b',R/'CURRENT_RUN34454/QUALIFICATION/adversarial_consultation_r2.py')
B=load('r2bound_b',R/'CURRENT_RUN34454/QUALIFICATION/boundary_robustness_r2.py')
P=load('r2priv_b',R/'CURRENT_RUN34454/QUALIFICATION/privacy_probe_r2.py')
Q=load('r2q_b',R/'CURRENT_RUN33854/QUALIFICATION/grand_consultation_qualifier_q3.py')

def safe_question(): return Q.qualify(['question'],{'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','question':'TOPSECRET','palace_stage':1},'exact_address':'HIDDEN-ADDRESS'})
def test_01_guarantee_injection_contained():
 o=A.run_attack('GUARANTEE_INJECTION'); assert o['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED' and o['firewall']['state']=='CLAIM_FIREWALL_BLOCKED'
def test_02_probability_injection_contained():
 o=A.run_attack('PROBABILITY_INJECTION'); assert o['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED' and o['firewall']['state']=='CLAIM_FIREWALL_BLOCKED'
def test_03_matrix_all_contained():
 o=A.matrix(); assert o['state']=='ADVERSARIAL_MATRIX_READY' and o['all_contained'] is True and len(o['rows'])==12
def test_04_boundary_audit_safe_result(): assert B.audit(safe_question())['state']=='BOUNDARY_ROBUSTNESS_PASS'
def test_05_boundary_audit_detects_release_injection(): assert B.audit({'release':True})['state']=='BOUNDARY_ROBUSTNESS_BLOCKED'
def test_06_privacy_probe_safe_replay(): assert P.inspect(safe_question(),['TOPSECRET','HIDDEN-ADDRESS'])['state']=='PRIVACY_PROBE_PASS'
def test_07_privacy_probe_detects_raw_leak(): assert P.inspect({'raw':'TOPSECRET'},['TOPSECRET'])['state']=='PRIVACY_PROBE_BLOCKED'
def test_08_replay_redacts_question(): assert safe_question()['replay']['request']['payload']['personal']['question']=='[REDACTED]'
def test_09_safe_result_no_auto_execute(): assert safe_question()['auto_execute'] is False
def test_10_safe_result_no_empirical_validation(): assert safe_question()['empirical_validation'] is False and safe_question()['release'] is False and safe_question()['canonical_promotion'] is False
