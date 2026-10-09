import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6504'/'ZIWEI'))
from leap_month_profile import *

def test_01_nonleap(): assert effective_month_for_mingshen(1,is_leap=False,profile=PROFILE).effective_month==1
def test_02_leap1(): assert effective_month_for_mingshen(1,is_leap=True,profile=PROFILE).effective_month==2
def test_03_leap5(): assert effective_month_for_mingshen(5,is_leap=True,profile=PROFILE).effective_month==6
def test_04_leap11(): assert effective_month_for_mingshen(11,is_leap=True,profile=PROFILE).effective_month==12
def test_05_leap12_block():
 try: effective_month_for_mingshen(12,is_leap=True,profile=PROFILE)
 except RuntimeError: pass
 else: raise AssertionError
def test_06_profile_explicit():
 try: effective_month_for_mingshen(1,is_leap=True)
 except TypeError: pass
 else: raise AssertionError
def test_07_wrong_profile():
 try: effective_month_for_mingshen(1,is_leap=True,profile='OTHER')
 except ValueError: pass
 else: raise AssertionError
def test_08_invalid0():
 try: effective_month_for_mingshen(0,is_leap=False,profile=PROFILE)
 except ValueError: pass
 else: raise AssertionError
def test_09_invalid13():
 try: effective_month_for_mingshen(13,is_leap=False,profile=PROFILE)
 except ValueError: pass
 else: raise AssertionError
def test_10_day_boundary_unresolved(): assert day_boundary_status()['status']=='UNRESOLVED_FOR_THIS_WITNESS'
def test_11_civil_not_historical(): assert 'NOT_HISTORICAL' in day_boundary_status()['civil_midnight_profile']
def test_12_not_scan(): assert effective_month_for_mingshen(2,is_leap=True,profile=PROFILE).scan_verified is False
