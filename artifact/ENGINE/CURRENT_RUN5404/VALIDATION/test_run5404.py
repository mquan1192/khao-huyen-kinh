import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5404'/'FORECAST'));from forecast_job import *
def j():return create_job('d','m',[(1,2)],'2026-01-01T00:00:00Z')
def test_01_status(): assert j()['status']=='FROZEN_PRE_OUTCOME'
def test_02_id(): assert len(j()['forecast_id'])==64
def test_03_stable(): assert j()['forecast_id']==j()['forecast_id']
def test_04_diff_data(): assert create_job('x','m',[(1,2)],'t')['forecast_id']!=create_job('d','m',[(1,2)],'t')['forecast_id']
def test_05_cands(): assert j()['candidates']==[[1,2]]
def test_06_attach(): assert attach_outcome(j(),(1,3),'t')['status']=='EVALUATED_POST_OUTCOME'
def test_07_outcome(): assert attach_outcome(j(),(1,3),'t')['outcome']==[1,3]
def test_08_preserve(): assert attach_outcome(j(),(1,3),'t')['forecast']['forecast_id']==j()['forecast_id']
def test_09_bad():
 try:attach_outcome({'status':'X'},(), 't')
 except ValueError:pass
 else:assert False
def test_10_model(): assert j()['model_fingerprint']=='m'
def test_11_data(): assert j()['dataset_fingerprint']=='d'
def test_12_created(): assert j()['created_at'].startswith('2026')
