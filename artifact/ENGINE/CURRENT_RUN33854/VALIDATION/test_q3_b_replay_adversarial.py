from pathlib import Path
import importlib.util,json
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
Q=load('q3qual_t',R/'CURRENT_RUN33854/QUALIFICATION/grand_consultation_qualifier_q3.py')

def question(secret='private',tz='Asia/Ho_Chi_Minh'):
 return {'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':tz,'birth_time_precision':'EXACT','question':secret,'palace_stage':1},'exact_address':'SECRET ADDRESS'}
def fs(family='BAT_TRACH'):
 p={'family':family}
 if family=='BAT_TRACH': p.update({'house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'坎'}]})
 if family=='SAN_HE': p.update({'stem':'甲','branch':'子'})
 if family=='XUAN_KONG': p.update({'period':9})
 return {'fengshui':p}

def test_01_replay_deterministic():
 a=Q.qualify(['question'],question())['replay']['fingerprint_sha256']; b=Q.qualify(['question'],question())['replay']['fingerprint_sha256']; assert a==b and len(a)==64
def test_02_key_order_deterministic():
 p=question(); q={'exact_address':p['exact_address'],'personal':dict(reversed(list(p['personal'].items())))}; assert Q.qualify(['question'],p)['replay']['fingerprint_sha256']==Q.qualify(['question'],q)['replay']['fingerprint_sha256']
def test_03_sensitive_not_persisted():
 b=Q.qualify(['question'],question())['replay']; s=json.dumps(b,ensure_ascii=False); assert 'SECRET ADDRESS' not in s and 'private' not in s and b['raw_sensitive_persisted'] is False
def test_04_secret_change_same_public_replay(): assert Q.qualify(['question'],question('A'))['replay']['fingerprint_sha256']==Q.qualify(['question'],question('B'))['replay']['fingerprint_sha256']
def test_05_timezone_change_changes_replay(): assert Q.qualify(['question'],question(tz='Asia/Ho_Chi_Minh'))['replay']['fingerprint_sha256']!=Q.qualify(['question'],question(tz='UTC'))['replay']['fingerprint_sha256']
def test_06_invalid_timezone_blocked(): assert Q.qualify(['question'],question(tz='Invalid/Nowhere'))['input_gate']['state']=='INVALID_TIMEZONE'
def test_07_bad_date_blocked(): assert Q.qualify(['date'],{'auspicious_date':{'start_date':'bad','end_date':'bad','action':'嫁娶'}})['state']=='QUALIFICATION_INPUT_BLOCKED'
def test_08_bat_trach_qualified(): assert Q.qualify(['fengshui'],fs())['state']=='GRAND_CONSULTATION_QUALIFIED'
def test_09_san_he_review_only(): assert Q.qualify(['fengshui'],fs('SAN_HE'))['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_10_xuan_kong_review_only(): assert Q.qualify(['fengshui'],fs('XUAN_KONG'))['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
