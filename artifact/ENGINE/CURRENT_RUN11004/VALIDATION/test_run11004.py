import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from coverage_extraction import *
def test_01_none(): assert evaluate([],12)['ready'] is False
def test_02_reason(): assert evaluate([],12)['reason']=='NO_MACHINE_ROWS'
def test_03_zero(): assert evaluate([],12)['coverage']==0.0
def test_04_full():
 rows=[{'year':1918,'month_number':i,'leap_flag':False,'month_size':29,'month_start_ganzhi':'甲子'} for i in range(1,13)]
 assert evaluate(rows,12)['ready'] is True
def test_05_partial():
 rows=[{'year':1918,'month_number':1,'leap_flag':False,'month_size':29,'month_start_ganzhi':'甲子'}]
 assert evaluate(rows,12)['coverage']==1/12
def test_06_missing():
 rows=[{'year':1918,'month_number':1,'leap_flag':False,'month_size':29}]
 assert evaluate(rows,12)['coverage']==0
def test_07_span(): assert witness_span_is_coverage() is False
def test_08_req(): assert len(REQUIRED)==5
def test_09_zero_expected(): assert evaluate([{}],0)['coverage']==0
def test_10_unready(): assert not evaluate([{}],12)['ready']
def test_11_reason2(): assert evaluate([{}],12)['reason']=='INCOMPLETE_OR_UNVERIFIED'
def test_12_complete_keys(): assert 'leap_flag' in REQUIRED
