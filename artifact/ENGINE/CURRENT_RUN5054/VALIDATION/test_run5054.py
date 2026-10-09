import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5054'/'SEQUENCE'));from morphology_stats import *
def test_01_z(): assert prior_window_zscore([1,2,3],2,2)==3.0
def test_02_zero_var(): assert prior_window_zscore([1,1,2],2,2) is None
def test_03_first_invalid():
 try:prior_window_zscore([1],0,1)
 except ValueError:pass
 else:assert False
def test_04_window(): assert prior_window_zscore([1,2,4],2,1) is None
def test_05_rec(): assert recurrence_intervals(['a','b','a','a'],'a')==(2,1)
def test_06_none(): assert recurrence_intervals([],1)==()
def test_07_one(): assert recurrence_intervals([1],1)==()
def test_08_abs(): assert prior_window_zscore([1,3,0],2,2)==-2.0
def test_09_prior_only(): assert prior_window_zscore([1,2,100],2,2)>90
def test_10_target_missing(): assert recurrence_intervals([1,2],3)==()
def test_11_target2(): assert recurrence_intervals([1,2,1,2],2)==(2,)
def test_12_type(): assert isinstance(recurrence_intervals([1,1],1),tuple)
