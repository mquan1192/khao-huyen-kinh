import sys;from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'PRODUCTION'))
from horizon_replan import *
def st():return {'current_run':8654,'c6_tests_pass':True,'empirical_status':'NO_RELIABLE_BASIS_NO_REAL_DATASET','open_items':['x']}
def test_01_close():assert horizon_close(st())['status']=='HORIZON_CLOSED_CANDIDATE'
def test_02_noauto():assert not horizon_close(st())['auto_extend']
def test_03_replan():assert horizon_close(st())['next_plan']=='REPLAN_REQUIRED'
def test_04_wrongrun():
 x=st();x['current_run']=8653
 try:horizon_close(x);assert False
 except ValueError:pass
def test_05_failtests():
 x=st();x['c6_tests_pass']=False;assert horizon_close(x)['status']=='HORIZON_NOT_CLOSED'
def test_06_realpriority():assert prioritize({'real_dataset':False})[0]=='REAL_DATASET_PROSPECTIVE_EVAL'
def test_07_no_realpriority():assert 'REAL_DATASET_PROSPECTIVE_EVAL' not in prioritize({'real_dataset':True})
def test_08_blockerpriority():assert 'DLR_SPECIALS' in prioritize({'real_dataset':True,'blockers':['DLR_SPECIALS']})
def test_09_wait():assert next_horizon({})['status']=='WAIT_REPLAN'
def test_10_plan():assert next_horizon({'explicit_replan_approved':True,'approved_span':300})['end_run']==8954
def test_11_small():
 try:next_horizon({'explicit_replan_approved':True,'approved_span':1});assert False
 except ValueError:pass
def test_12_open():assert horizon_close(st())['open_items']==('x',)
