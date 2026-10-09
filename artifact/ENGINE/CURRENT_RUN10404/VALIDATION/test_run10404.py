import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from output_guard_v3 import *
def test_01_full_ok(): assert strong_output_allowed(True,['FULL'])
def test_02_integrity(): assert not strong_output_allowed(False,['FULL'])
def test_03_block(): assert not strong_output_allowed(True,['BLOCKED_X'])
def test_04_unknown(): assert not strong_output_allowed(True,['UNKNOWN'])
def test_05_partial_no(): assert not strong_output_allowed(True,['PARTIAL_PROFILE_SPECIFIC'])
def test_06_partial_yes(): assert strong_output_allowed(True,['PARTIAL_PROFILE_SPECIFIC'],partial_disclosed=True)
def test_07_emp_data_only(): assert not strong_output_allowed(True,['FULL'],empirical_claim=True,real_dataset=True)
def test_08_emp_yes(): assert strong_output_allowed(True,['FULL'],empirical_claim=True,real_dataset=True,empirical_validated=True)
def test_09_emp_nodata(): assert not strong_output_allowed(True,['FULL'],empirical_claim=True,real_dataset=False,empirical_validated=True)
def test_10_labelp(): assert label('X_PARTIAL_Y')=='PARTIAL'
def test_11_labelb(): assert label('BLOCKED_X')=='BLOCKED'
def test_12_priority(): assert not strong_output_allowed(False,['PARTIAL_PROFILE_SPECIFIC'],partial_disclosed=True)
