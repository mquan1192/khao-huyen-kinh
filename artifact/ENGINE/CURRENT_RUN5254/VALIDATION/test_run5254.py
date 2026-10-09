import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5254'/'SEQUENCE'));from cycle_scan import *
def test_01_scan(): assert scan_periods([1,0,1,0],[2,3])
def test_02_exclude1(): assert all(p!=1 for _,p in scan_periods([1,2],[1,2]))
def test_03_freeze(): assert freeze_cycle([1,0,1,0],[2,3])['status']=='FROZEN_TRAIN_ONLY'
def test_04_period(): assert freeze_cycle([1,0,1,0],[2])['period']==2
def test_05_empty(): assert freeze_cycle([],[])['period'] is None
def test_06_phase(): assert phase_feature(5,3)==2
def test_07_none(): assert phase_feature(1,None) is None
def test_08_tuple(): assert isinstance(scan_periods([1,2],[2]),tuple)
def test_09_score_nonneg(): assert scan_periods([1,2,3],[2])[0][0]>=0
def test_10_train_only_label(): assert 'TRAIN_ONLY' in freeze_cycle([1,2],[2])['status']
def test_11_event_index(): assert phase_feature(10,4)==2
def test_12_not_physical_time(): assert phase_feature(10,4)==10%4
