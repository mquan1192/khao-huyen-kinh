import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from c10_closure import *
def test_01_three(): assert len(capabilities())==3
def test_02_q(): assert capabilities()['QIMEN'].startswith('CORE')
def test_03_t(): assert 'PARTIAL' in capabilities()['TAIYI']
def test_04_z(): assert capabilities()['QIZHENG'].endswith('BLOCKED')
def test_05_state(): assert cycle_state().startswith('CLOSED_CANDIDATE')
def test_06_next(): assert next_pointer(9854)==9855
def test_07_qpartial(): assert 'PARTIAL' in capabilities()['QIMEN']
def test_08_tmat(): assert 'MATERIALIZED' in capabilities()['TAIYI']
def test_09_zcontract(): assert 'CONTRACT' in capabilities()['QIZHENG']
def test_10_notfull(): assert all('FULL' not in x for x in capabilities().values())
def test_11_keys(): assert set(capabilities())=={'QIMEN','TAIYI','QIZHENG'}
def test_12_gap(): assert 'GAPS' in cycle_state()
