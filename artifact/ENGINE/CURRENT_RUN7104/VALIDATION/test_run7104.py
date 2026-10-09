import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7104'/'VALIDATION'))
from cross_witness_golden import *
def c(id='1',op='F',pr='A',inp=(1,),exp=('x',),loc='p'): return Case(id,op,pr,inp,exp,loc)
def test_01_valid(): assert validate(c())
def test_02_no_conflict(): assert group_conflicts([c(),c('2',pr='B')])==()
def test_03_conflict(): assert len(group_conflicts([c(),c('2',pr='B',exp=('y',))]))==1
def test_04_profiles(): assert group_conflicts([c(),c('2',pr='B',exp=('y',))])[0][1]==('A','B')
def test_05_different_input(): assert not group_conflicts([c(),c('2',pr='B',inp=(2,),exp=('y',))])
def test_06_different_operator(): assert not group_conflicts([c(),c('2',op='G',pr='B',exp=('y',))])
def test_07_truth_false(): assert c().empirical_truth is False
def test_08_truth_reject():
 try: validate(Case('1','F','A',(1,),('x',),'p',True))
 except ValueError: pass
 else: raise AssertionError
def test_09_profile_req():
 try: validate(c(pr=''))
 except ValueError: pass
 else: raise AssertionError
def test_10_source_req():
 try: validate(c(loc=''))
 except ValueError: pass
 else: raise AssertionError
def test_11_expected_tuple(): assert c().expected==('x',)
def test_12_operator(): assert c().operator=='F'
