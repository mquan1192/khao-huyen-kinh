import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from capability_registry_v3 import *
def test_01_six(): assert len(CAP)==6
def test_02_dlr(): assert status('DLR').startswith('PARTIAL')
def test_03_q(): assert status('QIMEN').startswith('PARTIAL')
def test_04_t(): assert 'PARTIAL' in status('TAIYI')
def test_05_z(): assert status('QIZHENG').startswith('BLOCKED')
def test_06_cal(): assert status('HISTORICAL_VN_CALENDAR').startswith('BLOCKED')
def test_07_seq(): assert status('SEQUENCE_EMPIRICAL').startswith('BLOCKED')
def test_08_unknown(): assert status('X')=='UNKNOWN'
def test_09_notfull(): assert not full_ready()
def test_10_keys(): assert 'DLR' in CAP and 'QIMEN' in CAP
def test_11_values(): assert all(isinstance(v,str) for v in CAP.values())
def test_12_no_full(): assert all(v!='FULL' for v in CAP.values())
