from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load('q2fs_t',R/'CURRENT_RUN33554/ORCHESTRATION/fengshui_bounded_q2.py')

def bt(): return {'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'坎'}]}

def test_01_missing_family(): assert M.advise({})['state']=='MISSING_FAMILY'
def test_02_bat_trach_ready(): assert M.advise(bt())['state']=='BOUNDED_FENGSHUI_CONSULTATION_READY'
def test_03_missing_house_profile_fails_closed(): assert M.advise({'family':'BAT_TRACH'})['state']=='BLOCKED_MISSING_HOUSE_PROFILE'
def test_04_advisory_not_auto_execute():
 o=M.advise(bt()); assert o['auto_execute'] is False and all(x['advisory_only'] for x in o['advisory_actions'])
def test_05_resident_no_minggua_inference():
 o=M.advise({**bt(),'resident':{'birth_year':1990,'sex_profile':'M'}}); assert o['resident_context']['state']=='OPTIONAL_PROFILE_CAPTURED' and o['minggua_computed'] is False and o['resident_changes_diagnosis'] is False
def test_06_san_he_stays_interpretive(): assert M.advise({'family':'SAN_HE','stem':'甲','branch':'子'})['bounded_execution'] is False
def test_07_xuan_kong_stays_semantic():
 o=M.advise({'family':'XUAN_KONG','period':9}); assert o['state']=='SEMANTIC_ONLY' and o['auto_execute'] is False
def test_08_practical_candidate_action_gated():
 o=M.advise({**bt(),'candidate_actions':[{'action':'MOVE_BED','evidence_class':'PRACTICAL_CONSTRAINT','risk':1,'cost':2,'reversible':True}]}); assert o['action_plan']['state']=='READY' and len(o['action_plan']['accepted'])==1
def test_09_guarantee_action_blocked():
 o=M.advise({**bt(),'candidate_actions':[{'action':'CERTAIN_FIX','evidence_class':'PRACTICAL_CONSTRAINT','guaranteed_outcome':True}]}); assert o['action_plan']['blocked'][0]['state']=='BLOCKED_GUARANTEE_CLAIM'
def test_10_claim_guard():
 o=M.advise(bt()); assert o['guaranteed_outcome'] is False and o['bounded_execution'] is True
