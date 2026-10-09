import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from jielan_dynamic import *
def test_01_base(): assert doujun(0,1,0)==0
def test_02_month_reverse(): assert doujun(0,2,0)==11
def test_03_hour_forward(): assert doujun(0,2,1)==0
def test_04_wrap(): assert doujun(11,12,11)==11
def test_05_liuyue1(): assert liuyue(4,1)==4
def test_06_liuyue12(): assert liuyue(4,12)==3
def test_07_liuri1(): assert liuri(4,1)==4
def test_08_liuri13(): assert liuri(4,13)==4
def test_09_liushi0(): assert liushi(4,0)==4
def test_10_liushi11(): assert liushi(4,11)==3
def test_11_bad_month():
 import pytest
 with pytest.raises(ValueError): doujun(0,0,0)
def test_12_bad_hour():
 import pytest
 with pytest.raises(ValueError): liushi(0,12)
