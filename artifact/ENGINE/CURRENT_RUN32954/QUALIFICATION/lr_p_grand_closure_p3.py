from __future__ import annotations
from pathlib import Path
import importlib.util,sys,yaml
ROOT=Path(__file__).resolve().parents[2]
def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
P2=_load('p3_p2',ROOT/'CURRENT_RUN32654/ORCHESTRATION/operator_closure_p2.py')
P1=_load('p3_p1',ROOT/'CURRENT_RUN32354/ORCHESTRATION/practical_source_operator_gate_p1.py')
PROFILE='LR_P_GRAND_CLOSURE_P3'

def scenario(name):
 if name=='DATE_SOURCE_REQUIRED':
  return P1.select_hours_safe('丙寅','寅',require_source_table=True)
 if name=='DATE_BOUNDED':
  return P1.select_hours_safe('丙寅','寅',require_source_table=False)
 if name=='ZIWEI':
  return P2.ziwei_timing({'year_palace':'命宮','trine_signals':[{'state':'FAVORABLE'},{'state':'FAVORABLE'}],'opposite':{'state':'UNRESOLVED'}})
 if name=='BAZI':
  return P2.bazi_timing({'month_pillar':'甲子','direction':'FORWARD','natal_profile':{'profile_id':'P3_NATAL','favorable_tokens':['WOOD'],'unfavorable_tokens':['METAL']},'dayun_tokens':['WOOD'],'liunian_tokens':['METAL']})
 if name=='LIUYAO':
  return P2.liuyao_event({'palace_stage':1,'primary_state':'BOUNDED_EVENT_SIGNAL','corroboration':[{'method':'MEIHUA','state':'DIFFERENT_SIGNAL'}]})
 if name=='FS_BAT_TRACH':
  return P2.fengshui({'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'DOOR','direction':'兌'}]})
 if name=='FS_SAN_HE':
  return P2.fengshui({'family':'SAN_HE','stem':'甲','branch':'子'})
 if name=='FS_XK':
  return P2.fengshui({'family':'XUAN_KONG','period':9})
 return {'state':'UNKNOWN_SCENARIO'}

def qualify():
 a=P1.audit(); cm=P2.contract_matrix()
 return {
  'state':'LR_P_CLOSED_BOUNDED' if a['state'].startswith('PRACTICAL_BOUNDARY_CLOSED') else 'BLOCKED',
  'profile':PROFILE,
  'practical_routes':cm,
  'hour_full_table_executable':a['hour_layer']['full_60_day_hour_table_executable'],
  'historical_calendar_fallback':a['auspicious_date']['historical_calendar_fallback_allowed'],
  'marriage_age_shortcut':a['marriage']['partner_age_shortcut_supported'],
  'san_he_auto_execute':cm['fengshui_san_he']['executable'],
  'xuan_kong_auto_execute':cm['fengshui_xuan_kong']['executable'],
  'majority_vote':False,
  'empirical_validation':False,
  'release':False,
  'canonical_promotion':False,
 }
