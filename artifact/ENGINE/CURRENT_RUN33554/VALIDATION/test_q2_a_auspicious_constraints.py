from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load('q2date_t',R/'CURRENT_RUN33554/ORCHESTRATION/auspicious_constraints_q2.py')

def base(): return {'start_date':'2026-09-20','end_date':'2026-09-22','action':'嫁娶'}
def person(): return {'person_id':'A','benming_ganzhi':'甲子','benming_provenance':'USER_SUPPLIED_EXPLICIT'}
def site(): return {'sitting_branch':'子','orientation_provenance':'USER_SUPPLIED_EXPLICIT'}

def test_01_missing_input(): assert M.plan({'action':'嫁娶'})['state']=='MISSING_INPUT'
def test_02_partner_age_shortcut_blocked(): assert M.plan({**base(),'request_partner_age_shortcut':True})['state']=='BLOCKED_UNSUPPORTED_PARTNER_AGE_SHORTCUT'
def test_03_no_historical_fallback(): assert M.plan(base())['historical_calendar_fallback_allowed'] is False
def test_04_person_context_forwarded():
 o=M.plan({**base(),'people':[person()]}); rows=o['result']['strict_candidates']+o['result']['review_required']+o['result']['rejected']; assert o['person_site_constraints_applied'] and any(len(x['compatibility']['person_time'])==1 for x in rows)
def test_05_invalid_person_fails_closed():
 o=M.plan({**base(),'people':[{'person_id':'A','benming_ganzhi':'甲子'}]}); rows=o['result']['review_required']+o['result']['rejected']; assert any(x['compatibility']['blockers'] for x in rows)
def test_06_site_required_missing_review():
 o=M.plan({**base(),'action':'入宅'}); assert any('PERSON_SITE_REVIEW_OR_CONFLICT' in x.get('review_reasons',[]) for x in o['result']['review_required'])
def test_07_valid_site_profile_used():
 o=M.plan({**base(),'action':'入宅','site':site()}); rows=o['result']['strict_candidates']+o['result']['review_required']+o['result']['rejected']; assert any(x['compatibility']['site'].get('state')=='READY_BOUNDED_SITE_RELATIONS' for x in rows)
def test_08_formal_user_constraint_can_reject():
 o=M.plan({**base(),'user_constraints':{'allowed_weekdays':[]}}); assert len(o['result']['rejected'])==o['result']['evaluated_count']
def test_09_verified_hour_requirement_exposed():
 o=M.plan({**base(),'user_constraints':{'require_verified_hour_table':True}}); assert o['verified_hour_table_required'] is True and o['missing_hour_cells_interpolated'] is False
def test_10_no_probability_or_guarantee():
 o=M.plan(base()); assert o['probability'] is None and o['guaranteed_outcome'] is False and o['partner_age_shortcut_supported'] is False
