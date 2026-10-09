import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from jielan_sihua import *
def test_01_geng_lu(): assert transformations('庚')['祿']=='太陽'
def test_02_geng_quan(): assert transformations('庚')['權']=='武曲'
def test_03_geng_ke(): assert transformations('庚')['科']=='太陰'
def test_04_geng_ji(): assert transformations('庚')['忌']=='天同'
def test_05_ren_lu(): assert transformations('壬')['祿']=='天梁'
def test_06_ren_quan(): assert transformations('壬')['權']=='紫微'
def test_07_ren_ke(): assert transformations('壬')['科']=='左輔'
def test_08_ren_ji(): assert transformations('壬')['忌']=='武曲'
def test_09_ten(): assert len(JIELAN)==10
def test_10_no_default(): assert universal_default() is None
def test_11_bad():
 import pytest
 with pytest.raises(ValueError): transformations('X')
def test_12_order(): assert tuple(transformations('甲'))==('祿','權','科','忌')
