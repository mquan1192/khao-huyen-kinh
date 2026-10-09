import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from c14_closure import *
def test_01_state(): assert closure()['state'].startswith('C14_CLOSED_CANDIDATE')
def test_02_inv(): assert closure()['inventory']=='UPGRADED'
def test_03_bound(): assert '1850' in closure()['r2200_boundary']
def test_04_v(): assert closure()['vhv2814'].endswith('NOT_TABLE')
def test_05_tay(): assert closure()['tayson']=='PROFILE_IDENTITY_NOT_ESTABLISHED'
def test_06_ready(): assert closure()['full_year_ready']==0
def test_07_block(): assert closure()['historical_conversion']=='BLOCKED_ON_TABLE_EXTRACTION'
def test_08_juris(): assert closure()['jurisdiction_required'] is True
def test_09_emp(): assert closure()['empirical']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_10_next(): assert next_pointer()==11055
def test_11_count(): assert len(closure())==9
def test_12_no_full(): assert 'FULL' not in closure()['state']
