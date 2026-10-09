import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2]; sys.path.insert(0,str(R/'CURRENT_RUN5604'/'FORECAST'))
from synthetic_benchmarks import *
from false_discovery import *
def test_01_null_shape(): assert len(make_null_history(n=10,minimum=1,maximum=20,draw_size=4,seed=1))==10
def test_02_null_seed(): assert make_null_history(n=5,minimum=1,maximum=10,draw_size=3,seed=2)==make_null_history(n=5,minimum=1,maximum=10,draw_size=3,seed=2)
def test_03_injected_range(): assert all(1<=x<=10 for o in make_injected_history(n=5,minimum=1,maximum=10,draw_size=3,injected=7,probability=1,seed=1) for x in o)
def test_04_injected_all(): assert all(7 in o for o in make_injected_history(n=20,minimum=1,maximum=10,draw_size=3,injected=7,probability=1,seed=1))
def test_05_injected_none(): assert all(7 not in o for o in make_injected_history(n=20,minimum=1,maximum=10,draw_size=3,injected=7,probability=0,seed=1))
def test_06_freq(): assert frequency_topk([(1,2),(1,3)],top_numbers=1)==(1,)
def test_07_hit(): assert membership_hit((1,2),(2,3))==1
def test_08_benchmark_status():
 h=make_null_history(n=30,minimum=1,maximum=20,draw_size=4,seed=1); assert benchmark_frequency(h,min_train=10,top_numbers=4,minimum=1,maximum=20,seed=2,scenario='NULL').status=='SOFTWARE_BENCHMARK_ONLY'
def test_09_benchmark_folds():
 h=make_null_history(n=30,minimum=1,maximum=20,draw_size=4,seed=1); assert benchmark_frequency(h,min_train=10,top_numbers=4,minimum=1,maximum=20,seed=2,scenario='NULL').folds==20
def test_10_bh_none(): assert benjamini_hochberg([.5,.6,.7])['n_rejected']==0
def test_11_bh_some(): assert benjamini_hochberg([.001,.01,.9],alpha=.05)['n_rejected']>=1
def test_12_bh_length(): assert len(benjamini_hochberg([.1,.2])['rejected'])==2
def test_13_bh_invalid():
 try: benjamini_hochberg([1.2])
 except ValueError: pass
 else: assert False
def test_14_warn_multi(): assert 'MULTIPLE_COMPARISONS' in selection_bias_warning(10)
def test_15_warn_holdout(): assert any('HOLDOUT_REUSE' in x for x in selection_bias_warning(1,True))
def test_16_warn_clean(): assert selection_bias_warning(1,False)==()
