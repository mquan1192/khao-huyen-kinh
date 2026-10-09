import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6604'/'ZIWEI'))
from dynamic_granularity import *
E={'LIU_NIAN':{'status':'EXECUTABLE','operator_id':'LY_A'},'LIU_YUE':{'status':'PARTIAL','operator_id':'LM_LEAD'}}
def test_01_levels(): assert len(LEVELS)==7
def test_02_year_exec(): assert can_construct('LIU_NIAN',E)
def test_03_month_partial(): assert resolve_granularity('LIU_YUE',E).status=='PARTIAL'
def test_04_day_blocked(): assert resolve_granularity('LIU_RI',E).status=='BLOCKED'
def test_05_hour_blocked(): assert not can_construct('LIU_SHI',E)
def test_06_reason(): assert 'construction operator' in resolve_granularity('LIU_RI',E).reason
def test_07_no_predictive(): assert resolve_granularity('LIU_NIAN',E).predictive_claim is False
def test_08_partial_no_construct(): assert not can_construct('LIU_YUE',E)
def test_09_unknown():
 try: resolve_granularity('BAD',E)
 except ValueError: pass
 else: raise AssertionError
def test_10_operator_kept(): assert resolve_granularity('LIU_YUE',E).operator_id=='LM_LEAD'
def test_11_empty_blocked(): assert resolve_granularity('NATAL',{}).status=='BLOCKED'
def test_12_exact_exec_requires_id(): assert resolve_granularity('LIU_NIAN',{'LIU_NIAN':{'status':'EXECUTABLE'}}).status=='BLOCKED'
