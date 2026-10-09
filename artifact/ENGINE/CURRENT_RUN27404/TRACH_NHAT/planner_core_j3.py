from __future__ import annotations
from pathlib import Path
from datetime import date,timedelta
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
def _load(p,n):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
FD=_load(ROOT/'CURRENT_RUN22104/TRACH_NHAT/future_date_api_d3.py','fd_j3')
HC=_load(ROOT/'CURRENT_RUN26904/TRACH_NHAT/hour_table_j1.py','hc_j3')
CE=_load(ROOT/'CURRENT_RUN27204/TRACH_NHAT/compatibility_envelope_j2.py','ce_j3')
UC=_load(ROOT/'CURRENT_RUN27354/TRACH_NHAT/user_constraints_j3.py','uc_j3')
DEFAULT_PROFILES={'bafeng':'XJBF_SIKU_BAFENG_EDITORIAL_V1','sanfu':'TBJL_DAOGUANG_FIXED_LIQIU_GENG_V1','ershe':'TBJL_NEAREST_WU_EQUINOX_V1','tuwang':'XLKR_SIKU_TUWANG_18D_BEFORE_SILI_V1'}
class TrachNhatPlannerJ3:
 def __init__(self): self.base=FD.FutureDateAPIv010()
 def evaluate(self,d,*,action,timezone_name='Asia/Ho_Chi_Minh',profiles=None,people=None,site=None,user_constraints=None):
  profiles={**DEFAULT_PROFILES,**(profiles or {})}; user_constraints=user_constraints or {}
  base=self.base.evaluate_date(d,action=action,timezone_name=timezone_name,profiles=profiles)
  day_gz=base['calendar_state']['day_ganzhi'];day_branch=base['calendar_state']['day_branch']
  compat=CE.evaluate(action=action,generic_calendar_state={'raw_state':base['action_state']['raw_state'],'decision':base['decision']},persons=people or [],site=site,selection_pillars={'day':day_gz})
  uc=UC.evaluate_date(d.isoformat(),user_constraints)
  hour=HC.select_hours(day_gz,day_branch,top_n=12,allow_bounded_fallback=True)
  require_verified=bool(user_constraints.get('require_verified_hour_table'))
  hour_verified=hour['selection_state']=='SOURCE_TABLE_READY'
  base_strict=bool(base['strict_auto_pick']); compat_ok=bool(compat['personal_auto_pass']); formal_ok=bool(uc['eligible'])
  strict_date=base_strict and compat_ok and formal_ok
  strict_date_hour=strict_date and (hour_verified or not require_verified)
  reasons=[]
  if not base_strict: reasons.append('GENERIC_DATE_NOT_STRICT')
  if not compat_ok: reasons.append('PERSON_SITE_REVIEW_OR_CONFLICT')
  reasons.extend(uc['reasons'])
  if require_verified and not hour_verified: reasons.append('VERIFIED_HOUR_TABLE_REQUIRED')
  return {'date':d.isoformat(),'day_ganzhi':day_gz,'action':action,'generic':base,'compatibility':compat,'user_constraints':uc,'hour_resolution':hour,'strict_date':strict_date,'strict_date_hour':strict_date_hour,'review_reasons':reasons,'claim_boundary':'TRADITIONAL_RULES + PROFILE_SPECIFIC_COMPATIBILITY + FORMAL_USER_CONSTRAINTS; NO_EMPIRICAL_FORECAST'}
