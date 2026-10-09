import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'SEQUENCE'))
from prospective_gate_v3 import *
def test_01_yes(): assert prospective_gate(1,1,1,1)['status']=='PROSPECTIVE_ELIGIBLE'
def test_02_nodata(): assert prospective_gate(0,1,1,1)['status'].startswith('BLOCKED')
def test_03_nofreeze(): assert prospective_gate(1,0,1,1)['status'].startswith('BLOCKED')
def test_04_nohold(): assert prospective_gate(1,1,0,1)['status'].startswith('BLOCKED')
def test_05_nohyp(): assert prospective_gate(1,1,1,0)['status'].startswith('BLOCKED')
def test_06_cal1(): assert not calibration_allowed(False,True)
def test_07_cal2(): assert not calibration_allowed(True,False)
def test_08_calyes(): assert calibration_allowed(True,True)
def test_09_allfalse(): assert prospective_gate(0,0,0,0)['status'].startswith('BLOCKED')
def test_10_exact(): assert prospective_gate(True,True,True,True)['status']=='PROSPECTIVE_ELIGIBLE'
def test_11_dict(): assert isinstance(prospective_gate(1,1,1,1),dict)
def test_12_key(): assert 'status' in prospective_gate(1,1,1,1)
