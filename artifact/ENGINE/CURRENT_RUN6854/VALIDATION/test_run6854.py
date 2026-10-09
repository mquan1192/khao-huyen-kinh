import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6854'/'ZIWEI'))
from capability_closure import *
def test_01_allowed(): assert len(ALLOWED)==6
def test_02_complete(): assert close_capabilities({'A':'EXECUTABLE'}).safe_to_claim_complete
def test_03_complete_status(): assert close_capabilities({'A':'EXECUTABLE'}).status.startswith('CAPABILITY_COMPLETE')
def test_04_partial(): assert not close_capabilities({'A':'PARTIAL'}).safe_to_claim_complete
def test_05_open(): assert close_capabilities({'B':'BLOCKED','A':'EXECUTABLE'}).open_operators==('B',)
def test_06_counts(): assert close_capabilities({'A':'EXECUTABLE','B':'BLOCKED'}).counts['BLOCKED']==1
def test_07_no_predictive(): assert close_capabilities({}).predictive_claim is False
def test_08_empty_complete(): assert close_capabilities({}).safe_to_claim_complete
def test_09_invalid():
 try: close_capabilities({'A':'BAD'})
 except ValueError: pass
 else: raise AssertionError
def test_10_profile_open(): assert 'A' in close_capabilities({'A':'PROFILE_SPECIFIC'}).open_operators
def test_11_lead_open(): assert close_capabilities({'A':'LEAD_ONLY'}).status=='PARTIAL_CLOSURE_WITH_OPEN_OPERATORS'
def test_12_sorted(): assert close_capabilities({'Z':'BLOCKED','A':'PARTIAL'}).open_operators==('A','Z')
