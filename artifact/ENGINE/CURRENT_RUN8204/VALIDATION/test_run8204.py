import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8204'/'SEQUENCE'))
from multiple_testing_v2 import *
def test_01_one():assert holm({'a':.01})['rejected']==('a',)
def test_02_fail():assert holm({'a':.06})['rejected']==()
def test_03_two():assert holm({'a':.01,'b':.02})['rejected']==('a','b')
def test_04_stop():assert holm({'a':.06,'b':.001})['rejected']==('b',)
def test_05_tested():assert holm({'a':.1,'b':.2})['tested']==2
def test_06_alpha():assert holm({},.1)['alpha']==.1
def test_07_method():assert holm({})['family_control']=='HOLM_BONFERRONI'
def test_08_order():assert holm({'a':.2,'b':.1})['ordered'][0][0]=='b'
def test_09_raw():assert raw_min({'a':.2,'b':.1})==.1
def test_10_rawempty():assert raw_min({}) is None
def test_11_emptyrej():assert holm({})['rejected']==()
def test_12_tuple():assert isinstance(holm({'a':.01})['ordered'],tuple)
