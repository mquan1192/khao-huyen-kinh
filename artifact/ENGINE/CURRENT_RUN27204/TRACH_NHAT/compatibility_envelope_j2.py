from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
def _load(p,n):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
PT=_load(ROOT/'CURRENT_RUN27104/TRACH_NHAT/personal_time_compat_j2.py','pt')
SA=_load(ROOT/'CURRENT_RUN27154/TRACH_NHAT/site_action_compat_j2.py','sa')
CV=_load(ROOT/'CURRENT_RUN27054/ORCHESTRATION/context_validator_j2.py','cv')
def evaluate(*,action,generic_calendar_state,persons=None,site=None,selection_pillars=None):
 persons=persons or []; selection_pillars=selection_pillars or {}
 person_rows=[]; blockers=[]
 for p in persons:
  v=CV.validate_person(p)
  if v['state']!='READY': blockers.append(v); continue
  person_rows.append({'person_id':p.get('person_id'),'evaluation':PT.evaluate(v['benming_ganzhi'],selection_pillars),'provenance':v['provenance']})
 sv=CV.validate_site(site)
 site_eval=SA.evaluate(action,site if sv['state']=='READY' else None,selection_pillars)
 if site_eval.get('site_required') and sv['state']!='READY': blockers.append(sv)
 hard=[x for pr in person_rows for x in pr['evaluation']['hard_conflicts']]
 return {'profile':'XJBF_PERSON_SITE_J2','action':action,'generic_calendar':generic_calendar_state,'person_time':person_rows,'site':site_eval,'blockers':blockers,'personal_auto_pass':not hard and not blockers,'marriage_partner_matching_used':False,'claim_boundary':'TRADITIONAL_RULE_COMPONENTS + EXISTING_GENERIC_CALENDAR; NO_CAUSAL_OR_EMPIRICAL_CLAIM'}
