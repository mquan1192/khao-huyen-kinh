import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7454'/'ZIWEI'))
from provenance_closure import *
def good():return {'witness':'W','locator':'L','claim_class':'HISTORICAL','evidence_tier':'DIRECT','profile_status':'PROFILED'}
def test_01_good():assert close({'A':good()}).status=='C2_CLOSED_CANDIDATE'
def test_02_count():assert close({'A':good()}).complete==1
def test_03_empty():assert close({}).complete==0
def test_04_gap():assert 'GAPS' in close({'A':{}}).status
def test_05_missing():assert len(close({'A':{}}).incomplete[0][1])==5
def test_06_nohistidentity():assert close({}).historical_identity_claim is False
def test_07_nopredictive():assert close({}).predictive_claim is False
def test_08_required():assert len(REQUIRED)==5
def test_09_partialmissing():
 g=good();g['locator']='';assert close({'A':g}).incomplete[0][1]==('locator',)
def test_10_two():assert close({'A':good(),'B':good()}).complete==2
def test_11_id():assert close({'Z':{}}).incomplete[0][0]=='Z'
def test_12_tuple():assert isinstance(close({'A':{}}).incomplete,tuple)
