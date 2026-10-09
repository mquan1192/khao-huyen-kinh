import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from historical_router_v2 import *
def test_01_zero(): assert route(True,'TAY_SON',0)=='TABLE_NOT_READY'
def test_02_ambig(): assert route(True,None,1)=='AMBIGUOUS_JURISDICTION'
def test_03_route(): assert route(True,'NGUYEN',1)=='ROUTABLE'
def test_04_single(): assert route(False,None,1)=='ROUTABLE'
def test_05_qing(): assert not allow_qing_fallback()
def test_06_modern(): assert not allow_modern_vn_fallback()
def test_07_zero2(): assert route(False,'X',0)=='TABLE_NOT_READY'
def test_08_neg(): assert route(False,'X',-1)=='TABLE_NOT_READY'
def test_09_string(): assert route(True,'QING',2)=='ROUTABLE'
def test_10_empty(): assert route(True,'',2)=='AMBIGUOUS_JURISDICTION'
def test_11_no_fallbacks(): assert not (allow_qing_fallback() or allow_modern_vn_fallback())
def test_12_next(): assert next_pointer(9154)==9155
