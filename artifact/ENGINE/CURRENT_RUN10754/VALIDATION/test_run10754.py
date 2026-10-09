import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from c13_closure import *
def test_01_state(): assert closure()['state'].startswith('C13_CLOSED_CANDIDATE')
def test_02_aux(): assert closure()['jielan_auxiliary'].startswith('RESOLVED')
def test_03_sihua(): assert closure()['jielan_sihua'].startswith('RESOLVED')
def test_04_dyn(): assert closure()['jielan_dynamic'].startswith('RESOLVED')
def test_05_leap(): assert closure()['leap_month']=='PROFILE_SPLIT_PRESERVED'
def test_06_zi(): assert closure()['late_zi']=='PROFILE_SPLIT_PRESERVED'
def test_07_drift(): assert closure()['iztro_fenggao']=='DOC_CODE_DRIFT_CONFIRMED'
def test_08_facsimile(): assert closure()['facsimile_page'].startswith('NOT_VERIFIED')
def test_09_emp(): assert closure()['empirical']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_10_next(): assert next_pointer()==10755
def test_11_count(): assert len(closure())==9
def test_12_no_full(): assert 'FULL' not in closure()['state']
