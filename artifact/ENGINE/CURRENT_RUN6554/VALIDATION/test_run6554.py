import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6554'/'ZIWEI'))
from profile_composition import *
from profile_composition import _family

def q(): return {k:'QUANSHU_X' for k in REQUIRED}
def test_01_complete(): assert compose_profiles(q()).status=='COMPOSABLE_CANDIDATE'
def test_02_single_family(): assert compose_profiles(q()).witness_mode=='SINGLE_FAMILY_PROFILE'
def test_03_missing():
 d=q();d.pop('aux_profile')
 try: compose_profiles(d)
 except ValueError: pass
 else: raise AssertionError
def test_04_mixed():
 d=q();d['calendar_profile']='CIVIL_MIDNIGHT_LOCAL'
 assert compose_profiles(d).witness_mode=='MIXED_WITNESS_RESEARCH_COMPOSITE'
def test_05_mixed_warning():
 d=q();d['sihua_profile']='WENGUANGTANG_X'
 assert any('mixed' in x for x in compose_profiles(d).warnings)
def test_06_partial(): assert compose_profiles(q(),component_statuses={'aux_profile':'PARTIAL_PAIR_ONLY_PRIMARY'}).status=='PARTIAL_COMPOSITE'
def test_07_partial_warning(): assert any('partial components' in x for x in compose_profiles(q(),component_statuses={'aux_profile':'PARTIAL'}).warnings)
def test_08_blocked_denied():
 try: compose_profiles(q(),component_statuses={'sihua_profile':'BLOCKED_UNLESS_EXPLICIT'})
 except RuntimeError: pass
 else: raise AssertionError
def test_09_blocked_override(): assert compose_profiles(q(),component_statuses={'sihua_profile':'BLOCKED_UNLESS_EXPLICIT'},allow_blocked=True).status=='BLOCKED_OVERRIDE_COMPOSITE'
def test_10_no_predictive_claim(): assert compose_profiles(q()).predictive_claim is False
def test_11_required_six(): assert len(REQUIRED)==6
def test_12_family_detection(): assert _family('CIVIL_MIDNIGHT_LOCAL')=='COMPUTATIONAL'
