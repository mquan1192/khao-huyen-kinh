import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from reproducibility_v3 import *
def test_01_len(): assert len(canonical_hash({'a':1}))==64
def test_02_stable(): assert stable({'a':1,'b':2},{'b':2,'a':1})
def test_03_change(): assert not stable({'a':1},{'a':2})
def test_04_notemp(): assert not reproducible_rule_is_empirical_forecast()
def test_05_list(): assert stable([1,2],[1,2])
def test_06_listchange(): assert not stable([1,2],[2,1])
def test_07_unicode(): assert len(canonical_hash({'中':'文'}))==64
def test_08_empty(): assert stable({}, {})
def test_09_bool(): assert reproducible_rule_is_empirical_forecast() is False
def test_10_str(): assert isinstance(canonical_hash(1),str)
def test_11_none(): assert len(canonical_hash(None))==64
def test_12_nested(): assert stable({'x':{'b':2,'a':1}},{'x':{'a':1,'b':2}})
