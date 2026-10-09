import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'SEQUENCE'))
from c11_closure import *
def test_01_state(): assert state().endswith('NO_REAL_DATASET')
def test_02_ready(): assert state(True)=='READY_FOR_EMPIRICAL_EXECUTION'
def test_03_claimno(): assert not claims_allowed()
def test_04_dataalone(): assert not claims_allowed(True)
def test_05_all(): assert claims_allowed(True,True,True,True,True,True)
def test_06_freeze(): assert not claims_allowed(True,False,True,True,True,True)
def test_07_chron(): assert not claims_allowed(True,True,False,True,True,True)
def test_08_hold(): assert not claims_allowed(True,True,True,False,True,True)
def test_09_null(): assert not claims_allowed(True,True,True,True,False,True)
def test_10_dep(): assert not claims_allowed(True,True,True,True,True,False)
def test_11_next(): assert next_pointer(10154)==10155
def test_12_block(): assert 'BLOCKED' in state()
