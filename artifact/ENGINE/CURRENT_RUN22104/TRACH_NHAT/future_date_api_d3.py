from __future__ import annotations
from datetime import date,datetime,timedelta
from zoneinfo import ZoneInfo
from pathlib import Path
import importlib.util, sys
ROOT=Path(__file__).resolve().parents[2]
def _load(path,name):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
MS=_load(ROOT/'CURRENT_RUN4204/CALENDAR/modern_solar_terms.py','modern_solar_terms')
sys.modules['modern_solar_terms']=MS
MC=_load(ROOT/'CURRENT_RUN4204/CALENDAR/modern_calendar_state.py','modern_calendar_state_d3_api')
UF=_load(ROOT/'CURRENT_RUN21354/XJBF/unified_factor_engine_d1.py','uf')
SC=_load(ROOT/'CURRENT_RUN21454/XJBF/special_context_engine_d1.py','sc')
TC=_load(ROOT/'CURRENT_RUN21954/CALENDAR/future_term_context_d3.py','tc')
AE=_load(ROOT/'CURRENT_RUN22004/TRACH_NHAT/action_evaluator_d3.py','ae')
DD=_load(ROOT/'CURRENT_RUN21804/TRACH_NHAT/date_decision_d2.py','dd')
HS=_load(ROOT/'CURRENT_RUN22054/TRACH_NHAT/hour_selector_d3.py','hs')
class FutureDateAPIv010:
 def __init__(self):self.factor=UF.UnifiedXJBFFactorEngineD1();self.action=AE.ActionEvaluatorD3();self.decision=DD.DateDecisionD2();self.term_cache={}
 def _terms(self,year,tz):
  k=(year,tz)
  if k not in self.term_cache:self.term_cache[k]=TC.term_anchors(year,tz)
  return self.term_cache[k]
 def _special_context(self,d,tz,profiles):
  t=self._terms(d.year,tz)['terms']
  kw={}
  for src,key in [('立春','lichun'),('春分','chunfen'),('立夏','lixia'),('夏至','xiazhi'),('立秋','liqiu'),('秋分','qiufen'),('立冬','lidong')]:
   kw[key+'_day']=t[src]['ordinal'];kw[key+'_sex']=t[src]['sexagenary_index']
  return SC.build_special_context(day_ordinal=d.toordinal(),sanfu_profile=profiles.get('sanfu'),ershe_profile=profiles.get('ershe'),tuwang_profile=profiles.get('tuwang'),**kw)
 def evaluate_date(self,d:date,*,action,timezone_name,profiles,lunar_day=None,source_case_id=None,validated_balance_class=None):
  tz=ZoneInfo(timezone_name); state=MC.resolve_modern_state(datetime(d.year,d.month,d.day,12,tzinfo=tz));ctx=self._special_context(d,timezone_name,profiles)
  f=self.factor.generate(month_index=state['month_index'],day_stem=state['day_stem'],day_branch=state['day_branch'],lunar_day=lunar_day,earth_ruling_after=ctx['earth_ruling_after'],context=ctx,bafeng_profile=profiles.get('bafeng'))
  a=self.action.evaluate(action,f['factors'],lunar_day=lunar_day,context={})
  unresolved=len(f['unresolved'])+len(a['unresolved_conditions'])
  dec=self.decision.evaluate(raw_state=a['raw_state'],matched_yi=a['matched_yi'],matched_ji=a['matched_ji'],active_factors=f['factors'],unresolved_count=unresolved,source_case_id=source_case_id,validated_balance_class=validated_balance_class)
  return {'date':d.isoformat(),'calendar_state':state,'factor_state':f,'action_state':a,'decision':dec,'hours':HS.suggest_hours(state['day_branch']),'strict_auto_pick':dec['ranking']['auto_pick_eligible'],'claim_boundary':'TRADITIONAL_RULE + FORMAL_RANKING; NO_EMPIRICAL_PREDICTIVE_CLAIM'}
 def search(self,*,start_date,end_date,action,timezone_name='Asia/Ho_Chi_Minh',profiles=None,top_n=5,lunar_day_by_date=None,balance_class_by_date=None):
  profiles=profiles or {};lunar_day_by_date=lunar_day_by_date or {};balance_class_by_date=balance_class_by_date or {}
  s=date.fromisoformat(start_date);e=date.fromisoformat(end_date)
  if e<s:raise ValueError('end before start')
  if (e-s).days>400:raise ValueError('range exceeds 400 days')
  rows=[];d=s
  while d<=e:
   iso=d.isoformat();rows.append(self.evaluate_date(d,action=action,timezone_name=timezone_name,profiles=profiles,lunar_day=lunar_day_by_date.get(iso),validated_balance_class=balance_class_by_date.get(iso)));d+=timedelta(days=1)
  strict=[x for x in rows if x['strict_auto_pick']]
  strict=sorted(strict,key=lambda x:x['decision']['ranking']['rank_key'],reverse=True)
  review=[x for x in rows if not x['strict_auto_pick'] and x['action_state']['raw_state']=='BOTH']
  rejected=[x for x in rows if x['action_state']['raw_state']=='JI']
  return {'status':'OK' if strict else 'NO_STRICT_AUTO_PICK','profile':'MODERN_VIETNAM_FUTURE_DATE_XJBF_V0_10_DEV','action':action,'range':[start_date,end_date],'strict_candidates':strict[:top_n],'review_required':review,'rejected':rejected,'evaluated_count':len(rows),'warnings':['Historical Vietnam calendar is not used for this modern future-date profile.','Mixed unresolved balance classes are never promoted to strict candidates.','Hour suggestions use bounded Vol.34 day-hour relations, not full Vol.32 60-day tables.'],'empirical_claim':False,'canonical_promotion':False}
