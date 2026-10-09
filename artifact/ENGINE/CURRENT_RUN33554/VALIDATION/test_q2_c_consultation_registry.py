from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load('q2cons_t',R/'CURRENT_RUN33554/ORCHESTRATION/constraint_consultation_q2.py')
CAP=yaml.safe_load((R/'CURRENT_RUN33554/REGISTRIES/CAPABILITY_MATRIX_V11_RUN33554.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN33554/REGISTRIES/DEBT_REGISTRY_V11_RUN33554.yaml').read_text())

def payload(): return {'auspicious_date':{'start_date':'2026-09-20','end_date':'2026-09-22','action':'嫁娶'},'fengshui':{'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'坎'}]},'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','ziwei':{'year_palace':'命宮'},'question':'private','palace_stage':1},'exact_address':'secret'}

def test_01_date_lane(): assert 'AUSPICIOUS_DATE' in M.build(['date'],payload())['outputs']
def test_02_fengshui_lane(): assert M.build(['fengshui'],payload())['outputs']['FENGSHUI']['state']=='BOUNDED_FENGSHUI_CONSULTATION_READY'
def test_03_personal_q1_preserved(): assert M.build(['destiny'],payload())['outputs']['PERSONAL_DESTINY']['profile']=='LR_Q_Q1_DESTINY_TIMING_SYNTHESIS_V1'
def test_04_multigoal_no_vote():
 o=M.build(['date','fengshui','destiny'],payload()); assert o['majority_vote'] is False and o['cross_profile_merge'] is False and o['auto_execute'] is False
def test_05_conflict_preserved():
 f=[{'topic':'DATE','stance':'A'},{'topic':'DATE','stance':'B'}]; assert M.build(['fengshui'],payload(),findings=f)['conflicts']['state']=='CONFLICTS_PRESENT'
def test_06_audit_redacts_exact_address(): assert M.build(['fengshui'],payload(),mode='AUDIT')['trace']['payload']['exact_address']=='[REDACTED]'
def test_07_nested_question_redacted(): assert M.build(['question'],payload(),mode='AUDIT')['trace']['payload']['personal']['question']=='[REDACTED]'
def test_08_no_persistence_defaults():
 o=M.build(['fengshui'],payload()); assert o['raw_personal_inputs_persisted'] is False and o['exact_site_address_persisted'] is False
def test_09_capabilities_registered(): assert CAP['capabilities']['auspicious_date_person_site']['usable'] is True and CAP['capabilities']['feng_shui_bounded_consultation']['auto_execute'] is False
def test_10_debt_preserved():
 ids={x['id'] for x in DEBT['debts']}; assert {'TRACH_NHAT_FULL_60_DAY_HOUR_TABLE','SAN_HE_EXECUTABLE_PROFILE','XUAN_KONG_EPOCH_FLYING_STAR','REAL_IMMUTABLE_SEQUENCE_DATASET'} <= ids
