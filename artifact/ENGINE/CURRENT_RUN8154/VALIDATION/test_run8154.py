import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8154'/'SEQUENCE'))
from ablation_v2 import *
def test_01_delta():assert evaluate({1:1},{1:2})['mean_delta']==1
def test_02_wins():assert evaluate({1:1,2:1},{1:2,2:0})['wins']==1
def test_03_positive():assert evaluate({1:1,2:1,3:1},{1:2,2:2,3:0})['incremental_positive']
def test_04_notpositive():assert not evaluate({1:1,2:1},{1:2,2:0})['incremental_positive']
def test_05_align():
 try:evaluate({1:1},{2:1})
 except ValueError:pass
 else:raise AssertionError
def test_06_empty():assert evaluate({}, {})['mean_delta']==0
def test_07_dep():assert dependency_warning(['A','B'],{'A':['calendar'],'B':['calendar']})==(('calendar',('A','B')),)
def test_08_nodep():assert dependency_warning(['A','B'],{'A':['x'],'B':['y']})==()
def test_09_sort():assert dependency_warning(['B','A'],{'A':['x'],'B':['x']})[0][1]==('A','B')
def test_10_folds():assert evaluate({1:0,2:0},{1:0,2:0})['folds']==2
def test_11_zero():assert evaluate({1:1},{1:1})['mean_delta']==0
def test_12_deltas():assert evaluate({2:2,1:1},{2:3,1:4})['fold_deltas']=={1:3,2:1}
