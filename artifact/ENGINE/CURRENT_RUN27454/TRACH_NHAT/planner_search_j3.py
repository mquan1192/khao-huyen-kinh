from pathlib import Path
from datetime import date,timedelta
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
s=importlib.util.spec_from_file_location('pc',ROOT/'CURRENT_RUN27404/TRACH_NHAT/planner_core_j3.py');pc=importlib.util.module_from_spec(s);s.loader.exec_module(pc)
class PlannerSearchJ3:
 def __init__(self):self.core=pc.TrachNhatPlannerJ3()
 def search(self,*,start_date,end_date,action,timezone_name='Asia/Ho_Chi_Minh',profiles=None,people=None,site=None,user_constraints=None,top_n=5):
  s=date.fromisoformat(start_date);e=date.fromisoformat(end_date)
  if e<s:raise ValueError('end before start')
  if (e-s).days>400:raise ValueError('range exceeds 400 days')
  rows=[];d=s
  while d<=e:
   rows.append(self.core.evaluate(d,action=action,timezone_name=timezone_name,profiles=profiles,people=people,site=site,user_constraints=user_constraints));d+=timedelta(days=1)
  strict=[x for x in rows if x['strict_date_hour']]
  # Reuse generic formal ranking as a deterministic ordering only; not probability.
  strict.sort(key=lambda x:x['generic']['decision']['ranking']['rank_key'],reverse=True)
  review=[x for x in rows if not x['strict_date_hour'] and x['generic']['action_state']['raw_state']!='JI']
  rejected=[x for x in rows if x['generic']['action_state']['raw_state']=='JI' or not x['user_constraints']['eligible']]
  return {'status':'OK' if strict else 'NO_STRICT_CANDIDATE','action':action,'range':[start_date,end_date],'strict_candidates':strict[:top_n],'review_required':review,'rejected':rejected,'evaluated_count':len(rows),'ranking_claim':'FORMAL_MODEL_NOT_PROBABILITY','historical_calendar_used':False,'profile':'MODERN_VIETNAM_FUTURE_DATE_XJBF_J3_V0_16_DEV'}
