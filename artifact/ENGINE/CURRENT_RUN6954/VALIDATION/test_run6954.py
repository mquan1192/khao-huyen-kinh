import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6954'/'ZIWEI'))
from doujun_operator import *
def test_01_identity(): assert construct('子',1,0).branch=='子'
def test_02_month2(): assert construct('子',2,0).branch=='亥'
def test_03_hour1(): assert construct('子',1,1).branch=='丑'
def test_04_combo(): assert construct('午',3,2).branch=='午'
def test_05_wrap(): assert construct('子',12,0).branch=='丑'
def test_06_profile(): assert construct('子',1,0).profile=='QUANSHU_DOUJUN_V1'
def test_07_no_predictive(): assert construct('子',1,0).predictive_claim is False
def test_08_badbranch():
 try: construct('X',1,0)
 except ValueError: pass
 else: raise AssertionError
def test_09_badmonth0():
 try: construct('子',0,0)
 except ValueError: pass
 else: raise AssertionError
def test_10_badmonth13():
 try: construct('子',13,0)
 except ValueError: pass
 else: raise AssertionError
def test_11_badhour():
 try: construct('子',1,12)
 except ValueError: pass
 else: raise AssertionError
def test_12_allbranches(): assert {construct(b,1,0).branch for b in BRANCHES}==set(BRANCHES)
