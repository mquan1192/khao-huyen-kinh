from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t1',R/'CURRENT_RUN35954/ORCHESTRATION/source_backed_operator_gateway_t1.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def test_01_sanhe_classify_executes():
 x=M.route({'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}); assert x['operator_executable'] is True and x['group']=='WOOD'
def test_02_sanhe_is_not_advisory():
 x=M.route({'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}); assert x['advisory_executable'] is False and x['set_facing'] is False
def test_03_sanhe_facing_blocked():
 x=M.route({'domain':'san_he','operation':'SET_FACING'}); assert x['operator_executable'] is False and x['state']=='REVIEW_REQUIRED_PROFILE_CONFLICT'
def test_04_xk_semantic_lookup():
 x=M.route({'domain':'xuan_kong','operation':'period_semantic','period':1}); assert x['operator_executable'] is True and x['duration_claim']==160
def test_05_xk_year_router_blocked():
 x=M.route({'domain':'xuan_kong','operation':'route_year','year':2026}); assert x['operator_executable'] is False and x['generic_20_year_fallback'] is False
def test_06_hour_verified_day_executes():
 x=M.route({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'甲子'}); assert x['operator_executable'] is True and len(x['cells'])==12
def test_07_hour_renzi_blocked():
 x=M.route({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'壬子'}); assert x['operator_executable'] is False and x['state']=='BLOCKED_TRANSCRIPTION_GAP'
def test_08_hour_jihai_review():
 x=M.route({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'己亥'}); assert x['operator_executable'] is False and x['state']=='REVIEW_REQUIRED_TRANSCRIPTION'
def test_09_explicit_fallback_is_formal():
 x=M.route({'domain':'trach_nhat_hour','operation':'select_hours','day_ganzhi':'壬子','day_branch':'子','allow_bounded_fallback':True}); assert x['operator_executable'] is True and x['claim_class']=='FORMAL_BOUNDED_FALLBACK'
def test_10_unknown_domain_fail_closed(): assert M.route({'domain':'x','operation':'y'})['state']=='BLOCKED_UNKNOWN_DOMAIN'
