import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7904'/'SEQUENCE'))
from cycle_engine_v2 import *
def test_01_badlag():assert autocorr([1,2],0) is None
def test_02_lagtoo():assert autocorr([1,2],2) is None
def test_03_const():assert autocorr([1,1,1],1) is None
def test_04_corr():assert round(autocorr([1,2,3,4],1),6)==1.0
def test_05_scan():assert scan_train([1,2,3,4],2)['train_only']
def test_06_lags():assert scan_train([1,2,3,4],2)['scanned_lags']==(1,2)
def test_07_freeze():assert freeze({'best':(2,.5)})['period']==2
def test_08_basis():assert freeze({'best':(2,.5)})['index_basis']=='EVENT_INDEX'
def test_09_physical():assert freeze({'best':(2,.5)},'PHYSICAL_TIME')['index_basis']=='PHYSICAL_TIME'
def test_10_frozen():assert freeze({'best':None})['frozen']
def test_11_noneperiod():assert freeze({'best':None})['period'] is None
def test_12_strength():assert freeze({'best':(3,-.7)})['strength']==-.7
