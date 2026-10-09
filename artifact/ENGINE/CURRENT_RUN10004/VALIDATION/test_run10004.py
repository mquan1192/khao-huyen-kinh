import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'SEQUENCE'))
from null_baseline_v3 import *
def test_01_req(): assert baseline_required('x')['status']=='BASELINE_REQUIRED'
def test_02_models(): assert len(baseline_required('x')['models'])==3
def test_03_no1(): assert not may_report_lift(False,True,True)
def test_04_no2(): assert not may_report_lift(True,False,True)
def test_05_no3(): assert not may_report_lift(True,True,False)
def test_06_yes(): assert may_report_lift(True,True,True)
def test_07_rank(): assert not ranking_is_probability()
def test_08_freq(): assert 'frequency' in baseline_required('x')['models']
def test_09_perm(): assert 'permutation' in baseline_required('x')['models']
def test_10_shift(): assert 'time-shift' in baseline_required('x')['models']
def test_11_metric(): assert baseline_required('abc')['metric']=='abc'
def test_12_guard(): assert may_report_lift(1,1,1)
