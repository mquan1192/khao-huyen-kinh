import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from r2200_boundary import *
def test_01_before(): assert classify_r2200(1849).startswith('RETROSPECTIVE')
def test_02_transition(): assert classify_r2200(1850).startswith('TRANSITION')
def test_03_after(): assert classify_r2200(1851).startswith('PROJECTED')
def test_04_min(): assert classify_r2200(1544).startswith('RETROSPECTIVE')
def test_05_max(): assert classify_r2200(1903).startswith('PROJECTED')
def test_06_low(): assert classify_r2200(1543)=='OUTSIDE_REPORTED_SPAN'
def test_07_high(): assert classify_r2200(1904)=='OUTSIDE_REPORTED_SPAN'
def test_08_none(): assert exact_1850_side() is None
def test_09_1800(): assert classify_r2200(1800).startswith('RETROSPECTIVE')
def test_10_1900(): assert classify_r2200(1900).startswith('PROJECTED')
def test_11_not_silent(): assert 'REQUIRES' in classify_r2200(1850)
def test_12_distinct(): assert len({classify_r2200(1849),classify_r2200(1850),classify_r2200(1851)})==3
