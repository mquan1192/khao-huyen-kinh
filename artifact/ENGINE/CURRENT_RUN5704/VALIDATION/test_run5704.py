import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5704'/'VALIDATION_ENGINE'))
from ablation_matrix import *
def test_01_subsets(): assert len(method_subsets(['A','B']))==3
def test_02_empty(): assert method_subsets([],include_empty=True)==((),)
def test_03_dedupe(): assert method_subsets(['A','A'])==(('A',),)
def rows(xs): return [{'fold_id':i,'score':x} for i,x in enumerate(xs)]
def test_04_align(): assert validate_fold_alignment({'a':rows([1,2]),'b':rows([2,3])})==(0,1)
def test_05_mismatch():
 try:validate_fold_alignment({'a':[{'fold_id':0,'score':1}],'b':[{'fold_id':1,'score':1}]})
 except ValueError:pass
 else:assert False
def test_06_matrix(): assert ablation_matrix({'b':rows([1,1]),'m':rows([2,2])},'b')['m']['mean_increment']==1
def test_07_base_zero(): assert ablation_matrix({'b':rows([1]),'m':rows([2])},'b')['b']['mean_increment']==0
def test_08_diff(): assert ablation_matrix({'b':rows([1,2]),'m':rows([2,1])},'b')['m']['diffs']==(1.0,-1.0)
def test_09_no_base():
 try:ablation_matrix({'m':rows([1])},'b')
 except ValueError:pass
 else:assert False
def test_10_dep_ok(): assert dependency_independence_claim({'A':['x'],'B':['y']})['independence_supported']
def test_11_dep_conflict(): assert not dependency_independence_claim({'A':['x'],'B':['x']})['independence_supported']
def test_12_dep_pair(): assert dependency_independence_claim({'A':['x'],'B':['x']})['dependency_conflicts'][0][:2]==('A','B')
def test_13_empty_alignment(): assert validate_fold_alignment({})==()
def test_14_all_subsets3(): assert len(method_subsets(['A','B','C']))==7
