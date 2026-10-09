import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from c7_closure import *
def test_01_allowed():assert valid_state('PROFILE_SPLIT')
def test_02_invalid():assert not valid_state('RESOLVED')
def test_03_preserve_split():assert must_preserve('PROFILE_SPLIT')
def test_04_preserve_drift():assert must_preserve('DOC_CODE_DRIFT')
def test_05_preserve_block():assert must_preserve('BLOCKED_PRIMARY_PASSAGE')
def test_06_not_preserve_resolved():assert not must_preserve('RESOLVED_WITHIN_RECEIVED_PROFILE')
def test_07_no_universal_received():assert not universalizable(['RESOLVED_WITHIN_RECEIVED_PROFILE'])
def test_08_hist_universal():assert universalizable(['RESOLVED_WITHIN_HISTORICAL_PROFILE'])
def test_09_mixed_no():assert not universalizable(['RESOLVED_WITHIN_HISTORICAL_PROFILE','PROFILE_SPLIT'])
def test_10_cycle():assert cycle_closed({'a':'PROFILE_SPLIT','b':'BLOCKED'})
def test_11_badcycle():assert not cycle_closed({'a':'OTHER'})
def test_12_next():assert next_cycle(8954)==8955
