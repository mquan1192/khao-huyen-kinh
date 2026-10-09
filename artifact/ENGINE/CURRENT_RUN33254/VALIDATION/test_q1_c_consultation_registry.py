from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load('q1cons_t',R/'CURRENT_RUN33254/ORCHESTRATION/consultation_personalization_q1.py')
CAP=yaml.safe_load((R/'CURRENT_RUN33254/REGISTRIES/CAPABILITY_MATRIX_V10_RUN33254.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN33254/REGISTRIES/DEBT_REGISTRY_V10_RUN33254.yaml').read_text())

def base(): return {'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','ziwei':{'year_palace':'命宮'},'question':'private','palace_stage':1}
def test_01_personal_ready(): assert M.build(['destiny'],base())['state']=='PERSONALIZED_CONSULTATION_READY'
def test_02_question_ready(): assert M.build(['question'],base())['outputs']['QUESTION_DIVINATION']['state']=='QUESTION_ROUTE_READY'
def test_03_combined_lanes(): assert set(M.build(['destiny','question'],base())['outputs'])=={'PERSONAL_DESTINY','QUESTION_DIVINATION'}
def test_04_missing_input_review(): assert M.build(['destiny'],{'timezone':'Z'})['state']=='CONSULTATION_INPUT_REVIEW_REQUIRED'
def test_05_audit_redacts_birth(): assert M.build(['destiny'],base(),mode='AUDIT')['trace']['payload']['birth_datetime']=='[REDACTED]'
def test_06_audit_redacts_question(): assert M.build(['question'],base(),mode='AUDIT')['trace']['payload']['question']=='[REDACTED]'
def test_07_no_raw_persistence(): assert M.build(['destiny'],base())['raw_personal_inputs_persisted'] is False
def test_08_no_majority_vote(): assert M.build(['destiny','question'],base())['majority_vote'] is False
def test_09_capability_registry(): assert CAP['capabilities']['bazi_ziwei_timing_synthesis']['majority_vote'] is False and CAP['capabilities']['privacy_minimized_trace']['usable'] is True
def test_10_debt_preserved():
 ids={x['id'] for x in DEBT['debts']}; assert {'JIELAN_1581_DIRECT_PRIMARY','TRACH_NHAT_FULL_60_DAY_HOUR_TABLE','SAN_HE_EXECUTABLE_PROFILE','XUAN_KONG_EPOCH_FLYING_STAR'} <= ids
