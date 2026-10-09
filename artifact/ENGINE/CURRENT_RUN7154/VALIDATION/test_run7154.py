import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7154'/'ZIWEI'))
from c1_closure import *
def test_01_empty_complete(): assert close({}).universal_complete
def test_02_exec(): assert close({'A':'EXECUTABLE'}).executable==1
def test_03_open(): assert close({'A':'BLOCKED'}).open_count==1
def test_04_status_open(): assert 'WITH_OPEN' in close({'A':'BLOCKED'}).status
def test_05_status_closed(): assert close({'A':'EXECUTABLE'}).status=='C1_CLOSED_CANDIDATE'
def test_06_no_empirical(): assert close({}).empirical_claim is False
def test_07_sorted(): assert close({'Z':'BLOCKED','A':'PARTIAL'}).open_items==('A','Z')
def test_08_profile_open(): assert not close({'A':'PROFILE_SPECIFIC'}).universal_complete
def test_09_lead_open(): assert close({'A':'LEAD_ONLY'}).open_count==1
def test_10_partial_open(): assert close({'A':'PARTIAL'}).open_count==1
def test_11_unresolved_open(): assert close({'A':'UNRESOLVED'}).open_count==1
def test_12_mix():
 x=close({'A':'EXECUTABLE','B':'BLOCKED'}); assert x.executable==1 and x.open_count==1
