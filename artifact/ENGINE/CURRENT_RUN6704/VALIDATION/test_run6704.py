import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6704'/'VALIDATION'))
from source_reproduction import *
def c(**kw):
 d=dict(case_id='G1',witness_profile='Q',input={'a':1},expected={'x':2},source_locator='p.1');d.update(kw);return GoldenCase(**d)
def test_01_valid(): assert validate_case(c())
def test_02_pass(): assert evaluate(c(),{'x':2})['passed']
def test_03_fail(): assert not evaluate(c(),{'x':3})['passed']
def test_04_emp_false(): assert evaluate(c(),{'x':2})['empirical_truth'] is False
def test_05_purpose(): assert evaluate(c(),{'x':2})['purpose']=='SOURCE_REPRODUCTION'
def test_06_profile(): assert evaluate(c(),{'x':2})['profile']=='Q'
def test_07_truth_rejected():
 try: validate_case(c(empirical_truth=True))
 except ValueError: pass
 else: raise AssertionError
def test_08_badpurpose():
 try: validate_case(c(purpose='PREDICTION'))
 except ValueError: pass
 else: raise AssertionError
def test_09_missingprofile():
 try: validate_case(c(witness_profile=''))
 except ValueError: pass
 else: raise AssertionError
def test_10_missingloc():
 try: validate_case(c(source_locator=''))
 except ValueError: pass
 else: raise AssertionError
def test_11_input_kept(): assert c().input['a']==1
def test_12_expected_kept(): assert c().expected['x']==2
