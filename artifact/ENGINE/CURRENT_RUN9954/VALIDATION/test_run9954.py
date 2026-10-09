import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'SEQUENCE'))
from chronology_gate_v3 import *
def test_01_split(): assert split(100,60,80)['status']=='SPLIT'
def test_02_bad1(): assert split(100,0,80)['status'].startswith('BLOCKED')
def test_03_bad2(): assert split(100,80,60)['status'].startswith('BLOCKED')
def test_04_train(): assert split(100,60,80)['train']==(0,60)
def test_05_hold(): assert split(100,60,80)['holdout']==(80,100)
def test_06_leak0(): assert leakage([('a',1)],1)==[]
def test_07_leak(): assert leakage([('a',2)],1)==['a']
def test_08_ready(): assert walkforward_ready(True,True)
def test_09_not1(): assert not walkforward_ready(False,True)
def test_10_not2(): assert not walkforward_ready(True,False)
def test_11_val(): assert split(10,5,8)['validation']==(5,8)
def test_12_future(): assert leakage([('a',0),('b',2)],1)==['b']
