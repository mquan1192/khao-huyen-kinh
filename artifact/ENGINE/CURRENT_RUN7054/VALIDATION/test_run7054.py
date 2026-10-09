import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7054'/'ZIWEI'))
from dependency_graph import *
def allx(x='EXECUTABLE'): return {n:x for n in ORDER}
def test_01_order(): assert len(ORDER)==10
def test_02_all_exec(): assert set(propagate(allx()).values())=={'EXECUTABLE'}
def test_03_birth_block(): assert propagate({**allx(),'BIRTH_INPUT':'BLOCKED'})['MAIN_STARS']=='BLOCKED'
def test_04_calendar_block(): assert propagate({**allx(),'CALENDAR_STATE':'BLOCKED'})['MING_SHEN']=='BLOCKED'
def test_05_seed_partial(): assert propagate({**allx(),'ZIWEI_SEED':'PARTIAL'})['MAIN_STARS']=='PARTIAL'
def test_06_aux_independent_seed(): assert propagate({**allx(),'ZIWEI_SEED':'BLOCKED'})['AUXILIARIES']=='EXECUTABLE'
def test_07_sihua_calendar(): assert propagate({**allx(),'CALENDAR_STATE':'PARTIAL'})['SIHUA']=='PARTIAL'
def test_08_dynamic_calendar(): assert propagate({**allx(),'CALENDAR_STATE':'UNRESOLVED'})['DYNAMIC']=='UNRESOLVED'
def test_09_missing_unresolved(): assert propagate({})['BIRTH_INPUT']=='UNRESOLVED'
def test_10_rank(): assert RANK['BLOCKED']>RANK['PARTIAL']
def test_11_deps(): assert DEPS['MAIN_STARS']==('ZIWEI_SEED',)
def test_12_profile(): assert propagate({**allx(),'WUXING_JU':'PROFILE_SPECIFIC'})['MAIN_STARS']=='PROFILE_SPECIFIC'
