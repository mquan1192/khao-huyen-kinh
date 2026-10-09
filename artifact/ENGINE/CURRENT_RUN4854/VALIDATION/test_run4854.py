import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN4854'/'SEQUENCE'))
from walkforward_topk import *
def test_01_hit(): assert hit_count([(1,2),(3,4)],(1,4))==1
def test_02_empty(): assert hit_count([],())==0
def test_03_folds(): assert len(walkforward_rank([(1,),(2,),(3,)],min_train=1,generator=lambda h:[h[-1]],topk=1))==2
def test_04_train_n(): assert walkforward_rank([(1,),(2,)],min_train=1,generator=lambda h:[h[-1]],topk=1)[0]['train_n']==1
def test_05_no_future_seen():
 seen=[]; walkforward_rank([(1,),(2,),(3,)],min_train=1,generator=lambda h:(seen.append(len(h)) or [h[-1]]),topk=1);assert seen==[1,2]
def test_06_topk(): assert len(walkforward_rank([(1,),(2,)],min_train=1,generator=lambda h:[(1,),(2,)],topk=1)[0]['candidates'])==1
def test_07_truth(): assert walkforward_rank([(1,),(2,)],min_train=1,generator=lambda h:[(1,)],topk=1)[0]['truth']==(2,)
def test_08_random_budget(): assert len(equal_budget_random([(1,),(2,),(3,)],2,7))==2
def test_09_random_seed(): assert equal_budget_random([(1,),(2,),(3,)],2,7)==equal_budget_random([(1,),(2,),(3,)],2,7)
def test_10_random_cap(): assert len(equal_budget_random([(1,)],2,7))==1
def test_11_hit_full(): assert hit_count([(1,2)],(1,2))==2
def test_12_hit_best(): assert hit_count([(1,),(1,2)],(1,2))==2
def test_13_equal_space(): assert set(equal_budget_random([(1,),(2,)],2,1))=={(1,),(2,)}
