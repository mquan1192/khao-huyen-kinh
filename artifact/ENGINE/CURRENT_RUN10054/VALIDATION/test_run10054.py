import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'SEQUENCE'))
from dependency_gate_v3 import *
def test_01_dep(): assert combine(['a','b'],{'g':{'a','b'}})==['a']
def test_02_ind(): assert combine(['a','b'],{})==['a','b']
def test_03_mix(): assert len(combine(['a','b','c'],{'g':{'a','b'}}))==2
def test_04_vote(): assert not additive_vote_allowed()
def test_05_weightno(): assert not empirical_weight_allowed(False,True)
def test_06_weightno2(): assert not empirical_weight_allowed(True,False)
def test_07_weightyes(): assert empirical_weight_allowed(True,True)
def test_08_empty(): assert combine([],{})==[]
def test_09_group(): assert combine(['b','a'],{'g':{'a','b'}})==['b']
def test_10_two(): assert len(combine(['a','b'],{'g1':{'a'},'g2':{'b'}}))==2
def test_11_dup(): assert len(combine(['a','a'],{}))==1
def test_12_guard(): assert additive_vote_allowed() is False
