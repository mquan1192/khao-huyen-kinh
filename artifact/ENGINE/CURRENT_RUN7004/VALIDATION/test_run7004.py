import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7004'/'ZIWEI'))
from boundary_profiles import *
def test_01_normal(): assert quanshu_leap_for_mingshen(4,False).month==4
def test_02_leap4(): assert quanshu_leap_for_mingshen(4,True).month==5
def test_03_leap11(): assert quanshu_leap_for_mingshen(11,True).month==12
def test_04_leap12_block(): assert quanshu_leap_for_mingshen(12,True).status=='BLOCKED'
def test_05_warning(): assert quanshu_leap_for_mingshen(12,True).warning
def test_06_ke1_hai(): assert quanshu_zi_ten_ke(1).assigned_hour=='亥'
def test_07_ke5_hai(): assert quanshu_zi_ten_ke(5).assigned_hour=='亥'
def test_08_ke6_zi(): assert quanshu_zi_ten_ke(6).assigned_hour=='子'
def test_09_ke10_zi(): assert quanshu_zi_ten_ke(10).assigned_hour=='子'
def test_10_no_modern(): assert quanshu_zi_ten_ke(6).modern_clock_mapping is False
def test_11_badke():
 try: quanshu_zi_ten_ke(0)
 except ValueError: pass
 else: raise AssertionError
def test_12_badmonth():
 try: quanshu_leap_for_mingshen(13,False)
 except ValueError: pass
 else: raise AssertionError
