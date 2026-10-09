from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
Q=load('q3grand_t',R/'CURRENT_RUN33854/QUALIFICATION/grand_consultation_qualifier_q3.py')
CAP=yaml.safe_load((R/'CURRENT_RUN33854/REGISTRIES/CAPABILITY_MATRIX_V12_RUN33854.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN33854/REGISTRIES/DEBT_REGISTRY_V12_RUN33854.yaml').read_text())
REG=yaml.safe_load((R/'CURRENT_RUN33854/REGISTRIES/LR_Q_Q3_GRAND_CONSULTATION_QUALIFICATION.yaml').read_text())

def personal(**extra):
 p={'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','question':'Q','palace_stage':1}; p.update(extra); return {'personal':p}

def test_01_question_qualified(): assert Q.qualify(['question'],personal())['state']=='GRAND_CONSULTATION_QUALIFIED'
def test_02_useful_kin_no_auto_inference_review():
 p=personal(question_type='CAREER',request_useful_kin=True); o=Q.qualify(['question'],p); assert o['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED' and o['capability_issues'][0]['reason']=='QUESTION_OPERATOR_REVIEW'
def test_03_date_strict_range_qualified():
 p={'auspicious_date':{'start_date':'2026-09-17','end_date':'2026-11-30','action':'祭祀'}}; assert Q.qualify(['date'],p)['state']=='GRAND_CONSULTATION_QUALIFIED'
def test_04_partner_shortcut_blocked():
 p={'auspicious_date':{'start_date':'2026-09-17','end_date':'2026-11-30','action':'嫁娶','request_partner_age_shortcut':True}}; assert Q.qualify(['date'],p)['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_05_conflict_preserved():
 f=[{'topic':'GOAL','stance':'A'},{'topic':'GOAL','stance':'B'}]; o=Q.qualify(['question'],personal(),findings=f); assert o['consultation']['conflicts']['state']=='CONFLICTS_PRESENT' and o['consultation']['majority_vote'] is False
def test_06_legacy_fs_execution_semantics_normalized():
 p={'fengshui':{'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'坎'}]}}; raw=Q.qualify(['fengshui'],p)['consultation']['outputs']['FENGSHUI']['result']; assert raw['operator_executable_legacy'] is True and raw['auto_execute'] is False and raw['execution_semantics_normalized'] is True
def test_07_capability_honesty(): assert CAP['capabilities']['unified_consultation']['majority_vote'] is False and CAP['capabilities']['feng_shui_san_he']['usable'] is False and CAP['capabilities']['feng_shui_xuan_kong']['usable'] is False
def test_08_debt_preserved():
 ids={x['id'] for x in DEBT['debts']}; assert {'CALENDAR_TABLE_BYTES','TRACH_NHAT_FULL_60_DAY_HOUR_TABLE','SAN_HE_EXECUTABLE_PROFILE','XUAN_KONG_EPOCH_FLYING_STAR','REAL_IMMUTABLE_SEQUENCE_DATASET'} <= ids
def test_09_no_release_or_promotion_boundary(): assert REG['hard_boundaries']['empirical_validation_from_tests'] is False and REG['hard_boundaries']['add_new_traditional_rule'] is False
def test_10_terminal_next_pointer(): assert REG['next_after_verified']=='LR_R_RUN33855' and REG['guardian_target']=='HANDOFF_REQUIRED'
