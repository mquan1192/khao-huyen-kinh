from __future__ import annotations
from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
class ActionEvaluatorD3:
 def __init__(self):
  self.doc=yaml.safe_load((ROOT/'CURRENT_RUN4204/TRACH_NHAT/ACTION_RULES_V11_FULL_CANDIDATE.yaml').read_text(encoding='utf-8'))
  self.by_action={}
  for r in self.doc['rules']:
   for a in r['actions']:
    if a in self.by_action: raise ValueError(f'duplicate action {a}')
    self.by_action[a]=r
 def evaluate(self, action, active_factors, *, lunar_day=None, context=None):
  context=context or {};fs=set(active_factors);r=self.by_action.get(action)
  if not r:return {'status':'MISSING_RULE','action':action,'matched_yi':[],'matched_ji':[],'raw_state':'NEITHER','unresolved_conditions':[]}
  yi=[x for x in r['yi'] if x in fs];ji=[x for x in r['ji'] if x in fs];un=[]
  for c in r.get('conditions',[]):
   if c['type']=='LUNAR_DAY_JI':
    if lunar_day is None:un.append(c)
    elif lunar_day in c['days']:ji.append(f'LUNAR_DAY_{lunar_day}')
   elif c['type']=='SUBACTION_JI':
    detail=context.get('subaction')
    if not detail:un.append(c)
    elif detail==c['applies_to'] and (c.get('selector') is None or c.get('selector') in fs):ji.append(c.get('selector') or 'SUBACTION_JI')
   else:un.append(c)
  raw='BOTH' if yi and ji else ('YI' if yi else ('JI' if ji else 'NEITHER'))
  if r.get('default_policy')=='PERMISSIVE_EXCEPT_JI' and not ji:raw='DEFAULT_PERMISSIVE'
  return {'status':'PARTIAL_CONDITIONS' if un else 'OK','action':action,'source_section':r['source_section'],'matched_yi':list(dict.fromkeys(yi)),'matched_ji':list(dict.fromkeys(ji)),'raw_state':raw,'unresolved_conditions':un,'default_policy':r.get('default_policy'),'epistemic_class':'TRADITIONAL_RULE'}
