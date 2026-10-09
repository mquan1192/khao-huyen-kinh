import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5854'/'VALIDATION_ENGINE'))
from model_selection_control import *
def test_01_holm_none(): assert holm_bonferroni([.5,.6])['n_rejected']==0
def test_02_holm_one(): assert holm_bonferroni([.001,.9])['n_rejected']==1
def test_03_holm_method(): assert holm_bonferroni([])['method']=='HOLM_BONFERRONI'
def test_04_holm_len(): assert len(holm_bonferroni([.1,.2])['rejected'])==2
def test_05_badp():
 try:holm_bonferroni([2])
 except ValueError:pass
 else:assert False
def test_06_badalpha():
 try:holm_bonferroni([.1],1)
 except ValueError:pass
 else:assert False
def test_07_boundary(): assert selection_record(['a','b'],'a','train','holdout')['status']=='CLEAN_SELECTION_BOUNDARY'
def test_08_reuse(): assert selection_record(['a'],'a','same','same')['status']=='INVALID_HOLDOUT_REUSE'
def test_09_selected(): assert selection_record(['a'],'a','x','y')['selected_id']=='a'
def test_10_n(): assert selection_record(['a','b'],'a','x','y')['n_candidates']==2
def test_11_badselect():
 try:selection_record(['a'],'b','x','y')
 except ValueError:pass
 else:assert False
def test_12_holm_strong(): assert holm_bonferroni([.001,.002,.9],.05)['n_rejected']==2
