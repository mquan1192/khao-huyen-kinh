import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5754'/'VALIDATION_ENGINE'))
from nested_walkforward import *
def test_01_splits(): assert len(outer_splits(5,3))==2
def test_02_first(): assert outer_splits(5,3)[0].train_indices==(0,1,2)
def test_03_test(): assert outer_splits(5,3)[0].test_indices==(3,)
def test_04_horizon(): assert outer_splits(6,3,2)[0].test_indices==(3,4)
def test_05_invalid():
 try:outer_splits(3,1)
 except ValueError:pass
 else:assert False
def sel(train,cands): return cands[0]
def ev(model,train,test): return len(train)
def test_06_nested_count(): assert len(nested_select([1,2,3,4],min_train=2,candidates=['a'],selector=sel,evaluator=ev))==2
def test_07_selected(): assert nested_select([1,2,3],min_train=2,candidates=['a'],selector=sel,evaluator=ev)[0]['selected_model']=='a'
def test_08_score_train_only(): assert nested_select([1,2,3],min_train=2,candidates=['a'],selector=sel,evaluator=ev)[0]['score']==2
def test_09_status(): assert nested_select([1,2,3],min_train=2,candidates=['a'],selector=sel,evaluator=ev)[0]['status']=='OUTER_TEST_ONLY'
def test_10_no_leak(): assert assert_no_outer_test_in_train(nested_select([1,2,3,4],min_train=2,candidates=['a'],selector=sel,evaluator=ev))
def test_11_step(): assert len(outer_splits(8,3,1,2))==3
def test_12_empty_rows(): assert assert_no_outer_test_in_train(())
def test_13_train_expands():
 x=outer_splits(5,2);assert len(x[1].train_indices)>len(x[0].train_indices)
def test_14_selector_sees_no_test():
 seen=[]
 def s(train,cands): seen.append(tuple(train)); return cands[0]
 nested_select([1,2,999],min_train=2,candidates=['a'],selector=s,evaluator=lambda m,t,z:0);assert 999 not in seen[0]
