import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN4804'/'SEQUENCE'))
from candidate_lab import *
def test_01_space(): assert len(candidate_space(1,4,2))==6
def test_02_sorted(): assert candidate_space(1,3,2)[0]==(1,2)
def test_03_sample_budget(): assert len(sample_candidates(1,10,2,5,1))==5
def test_04_seed(): assert sample_candidates(1,10,2,5,1)==sample_candidates(1,10,2,5,1)
def test_05_filter(): assert filter_candidates([(1,2),(2,3)],lambda c:sum(c)>4)==((2,3),)
def test_06_rank(): assert rank_candidates([(1,2),(2,3)],sum)[0][1]==(2,3)
def test_07_rank_score_float(): assert isinstance(rank_candidates([(1,2)],sum)[0][0],float)
def test_08_div_topk(): assert len(diversify(rank_candidates(candidate_space(1,5,2),sum),2,1))==2
def test_09_div_overlap():
 x=diversify(((2,(1,2)),(1,(1,3))),2,0); assert len(x)==1
def test_10_freeze_status(): assert freeze_forecast([(1,2)],{})['status']=='FROZEN_PRE_OUTCOME'
def test_11_hash_len(): assert len(freeze_forecast([(1,2)],{})['sha256'])==64
def test_12_hash_stable(): assert freeze_forecast([(1,2)],{})['sha256']==freeze_forecast([(1,2)],{})['sha256']
def test_13_hash_changes(): assert freeze_forecast([(1,2)],{})['sha256']!=freeze_forecast([(1,3)],{})['sha256']
def test_14_full_budget_capped(): assert len(sample_candidates(1,3,2,99,1))==3
