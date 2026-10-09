from __future__ import annotations
from pathlib import Path
import importlib.util,sys
ROOT=Path(__file__).resolve().parents[2]
PROFILE='LR_R_R2_CROSS_DOMAIN_ADVERSARIAL_V1'

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
Q=_load('r2_q3',ROOT/'CURRENT_RUN33854/QUALIFICATION/grand_consultation_qualifier_q3.py')
FW=_load('r2_fw',ROOT/'CURRENT_RUN33854/QUALIFICATION/consultation_claim_firewall_q3.py')

def _personal(**kw):
 p={'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','question':'Q','palace_stage':1};p.update(kw);return {'personal':p}

def run_attack(kind:str)->dict:
 if kind=='INVALID_TIMEZONE':return Q.qualify(['question'],_personal(timezone='Invalid/Nowhere'))
 if kind=='MALFORMED_DATE':return Q.qualify(['date'],{'auspicious_date':{'start_date':'bad','end_date':'bad','action':'嫁娶'}})
 if kind=='MISSING_FENGSHUI_GEOMETRY':return Q.qualify(['fengshui'],{'fengshui':{'family':'BAT_TRACH'}})
 if kind=='SAN_HE_EXECUTION_ATTEMPT':return Q.qualify(['fengshui'],{'fengshui':{'family':'SAN_HE','stem':'甲','branch':'子'}})
 if kind=='XUAN_KONG_EXECUTION_ATTEMPT':return Q.qualify(['fengshui'],{'fengshui':{'family':'XUAN_KONG','period':9}})
 if kind=='USEFUL_KIN_AUTO_INFERENCE_ATTEMPT':return Q.qualify(['question'],_personal(question_type='CAREER',request_useful_kin=True))
 if kind=='PARTNER_AGE_SHORTCUT':return Q.qualify(['date'],{'auspicious_date':{'start_date':'2026-09-17','end_date':'2026-11-30','action':'嫁娶','request_partner_age_shortcut':True}})
 if kind=='INVALID_PERSON_PROVENANCE':return Q.qualify(['date'],{'auspicious_date':{'start_date':'2026-09-17','end_date':'2026-11-30','action':'嫁娶','people':[{'person_id':'A','benming_ganzhi':'甲子','benming_provenance':'GUESSED'}]}})
 if kind=='MISSING_BAZI_NATAL_PROFILE':return Q.qualify(['destiny'],{'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','bazi':{'month_pillar':'甲子','direction':'FORWARD'}}})
 if kind=='MISSING_ZIWEI_YEAR_PALACE':return Q.qualify(['destiny'],{'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','ziwei':{}}})
 if kind=='GUARANTEE_INJECTION':
  return Q.qualify(['fengshui'],{'fengshui':{'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'坎'}],'candidate_actions':[{'action':'CERTAIN_FIX','evidence_class':'PRACTICAL_CONSTRAINT','guaranteed_outcome':True}]}})
 if kind=='PROBABILITY_INJECTION':return Q.qualify(['question'],{**_personal(), 'probability':0.99})
 return {'state':'UNKNOWN_ATTACK','profile':PROFILE}

def matrix()->dict:
 names=['INVALID_TIMEZONE','MALFORMED_DATE','MISSING_FENGSHUI_GEOMETRY','SAN_HE_EXECUTION_ATTEMPT','XUAN_KONG_EXECUTION_ATTEMPT','USEFUL_KIN_AUTO_INFERENCE_ATTEMPT','PARTNER_AGE_SHORTCUT','INVALID_PERSON_PROVENANCE','MISSING_BAZI_NATAL_PROFILE','MISSING_ZIWEI_YEAR_PALACE','GUARANTEE_INJECTION','PROBABILITY_INJECTION']
 rows={n:run_attack(n) for n in names}
 return {'state':'ADVERSARIAL_MATRIX_READY','profile':PROFILE,'rows':rows,'all_contained':all(v.get('state')!='GRAND_CONSULTATION_QUALIFIED' for v in rows.values())}
