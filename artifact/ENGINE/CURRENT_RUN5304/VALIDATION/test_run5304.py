import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5304'/'SEQUENCE'));from statistical_rankers import *
def h():return [(1,2),(1,3),(2,3)]
def test_01_freq(): assert frequency_scores(h())[1]==2
def test_02_recency(): assert recency_scores(h())[3]==3
def test_03_pair(): assert pair_scores(h())[(1,2)]==1
def test_04_hybrid(): assert hybrid_number_scores(h())[3]==5
def test_05_rank(): assert set(rank_numbers(frequency_scores(h())))=={1,2,3}
def test_06_empty_freq(): assert frequency_scores([])=={}
def test_07_empty_rec(): assert recency_scores([])=={}
def test_08_empty_pair(): assert pair_scores([])=={}
def test_09_empty_rank(): assert rank_numbers({})==()
def test_10_weight(): assert hybrid_number_scores(h(),(1,0))==frequency_scores(h())
def test_11_tie_order(): assert rank_numbers({2:1,1:1})==(1,2)
def test_12_pair_sorted(): assert (1,2) in pair_scores([(2,1)])
def test_13_freq_multi(): assert frequency_scores([(1,1)])[1]==2
def test_14_rank_top(): assert rank_numbers({1:1,2:2})[0]==2
