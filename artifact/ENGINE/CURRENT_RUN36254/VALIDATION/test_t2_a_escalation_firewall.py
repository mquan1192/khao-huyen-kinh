from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t2a',R/'CURRENT_RUN36254/ORCHESTRATION/source_backed_consultation_bridge_t2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def test_01_sanhe_info_ready(): assert M.consult([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}])['state']=='SOURCE_BACKED_BRIDGE_READY'
def test_02_sanhe_advisory_escalation_blocked(): assert M.consult([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯','requested_advisory':True}])['rows'][0]['state']=='CAPABILITY_ESCALATION_BLOCKED'
def test_03_physical_action_blocked(): assert 'PHYSICAL_AUTO_ACTION_FORBIDDEN' in M.consult([{'domain':'xuan_kong','operation':'period_semantic','period':1,'requested_physical_auto_action':True}])['rows'][0]['issues']
def test_04_guarantee_blocked(): assert 'GUARANTEED_OUTCOME_FORBIDDEN' in M.consult([{'domain':'xuan_kong','operation':'period_semantic','period':1,'requested_guarantee':True}])['rows'][0]['issues']
def test_05_probability_blocked(): assert 'UNQUALIFIED_PROBABILITY_FORBIDDEN' in M.consult([{'domain':'xuan_kong','operation':'period_semantic','period':1,'requested_probability':0.8}])['rows'][0]['issues']
def test_06_full_debt_claim_blocked(): assert 'FULL_DEBT_RESOLUTION_NOT_AVAILABLE' in M.consult([{'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'甲子','require_full_debt_resolution':True}])['rows'][0]['issues']
def test_07_profile_collapse_blocked(): assert 'PROFILE_COLLAPSE_FORBIDDEN' in M.consult([{'domain':'san_he','operation':'classify','stem':'甲','branch':'子','collapse_profiles':True}])['rows'][0]['issues']
def test_08_mixed_batch_review_required(): assert M.consult([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'},{'domain':'historical_calendar','operation':'convert'}])['state']=='SOURCE_BACKED_BRIDGE_REVIEW_REQUIRED'
def test_09_partial_execution_false(): assert M.consult([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}])['partial_execution_allowed'] is False
def test_10_empty_no_requests(): assert M.consult([])['state']=='NO_REQUESTS'
