import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5004'/'SEQUENCE'));from regime import *
def test_01_rm(): assert rolling_mean([1,2,3],2)==(1.5,2.5)
def test_02_w():
 try:rolling_mean([1],0)
 except ValueError:pass
 else:assert False
def test_03_cp(): assert simple_change_points([0,0,0,10,10,10],3,5)==(3,)
def test_04_none(): assert simple_change_points([1,1,1,1,1,1],3,1)==()
def test_05_short(): assert simple_change_points([1,2],3,1)==()
def test_06_labels(): assert regime_labels([1,2,3],(1,))==((0,1,0),(1,3,1))
def test_07_first(): assert regime_labels([1],())[0][0]==0
def test_08_last(): assert regime_labels([1,2],())[0][1]==2
def test_09_threshold(): assert simple_change_points([0,0,0,1,1,1],3,2)==()
def test_10_exact(): assert simple_change_points([0,0,0,1,1,1],3,1)==(3,)
def test_11_rm3(): assert rolling_mean([1,2,3],3)==(2.0,)
def test_12_labels_count(): assert len(regime_labels([1,2,3,4],(1,3)))==3
