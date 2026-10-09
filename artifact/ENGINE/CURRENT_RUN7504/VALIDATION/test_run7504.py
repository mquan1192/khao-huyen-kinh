import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7504'/'ADAPTERS'))
from dlr_capability import *
def s():return {'four_lessons':[1,2,3,4],'three_transmissions':[5,6,7],'profile':'P'}
def test_01_required():assert len(REQUIRED)==3
def test_02_open():assert len(OPEN_PATHS)==7
def test_03_resolved():assert envelope(s())['status']=='RESOLVED_PROFILE_SPECIFIC'
def test_04_full():assert can_claim_full(envelope(s()))
def test_05_partial():assert envelope({**s(),'unresolved':['SHEHAI_DEPTH']})['status']=='PARTIAL'
def test_06_notfull():assert not can_claim_full(envelope({**s(),'unresolved':['SHEHAI_DEPTH']}))
def test_07_missing():assert envelope({})['status']=='BLOCKED_MISSING_STATE'
def test_08_missing_profile():assert 'profile' in envelope({'four_lessons':[],'three_transmissions':[]})['missing']
def test_09_features():assert envelope(s())['features']['three_transmissions']==(5,6,7)
def test_10_nopredictive():assert envelope(s())['predictive_claim'] is False
def test_11_union():assert envelope({**s(),'unresolved':['A'],'required_open_paths':['B']})['unresolved']==('A','B')
def test_12_profile():assert envelope(s())['profile']=='P'
