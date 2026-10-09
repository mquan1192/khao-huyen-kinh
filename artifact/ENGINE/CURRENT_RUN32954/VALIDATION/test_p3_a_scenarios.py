import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'QUALIFICATION'))
import lr_p_grand_closure_p3 as P

def test_01_source_required_blocks(): assert P.scenario('DATE_SOURCE_REQUIRED')['selection_state']=='BLOCKED_SOURCE_TABLE_REQUIRED'
def test_02_bounded_labeled(): assert P.scenario('DATE_BOUNDED')['claim']=='FORMAL_BOUNDED_FALLBACK'
def test_03_ziwei_bounded(): assert P.scenario('ZIWEI')['state']=='BOUNDED_TIMING_SIGNAL'
def test_04_ziwei_no_prob(): assert P.scenario('ZIWEI')['probability'] is None
def test_05_bazi_mixed(): assert P.scenario('BAZI')['state']=='MIXED_TIMING_SIGNAL'
def test_06_bazi_no_guarantee(): assert P.scenario('BAZI')['guaranteed_outcome'] is False
def test_07_liuyao_conflict(): assert P.scenario('LIUYAO')['state']=='PROFILE_OR_METHOD_CONFLICT_PRESERVED'
def test_08_liuyao_no_vote(): assert P.scenario('LIUYAO')['majority_vote'] is False
def test_09_sanhe_no_auto(): assert P.scenario('FS_SAN_HE')['auto_execute'] is False
def test_10_xk_no_auto(): assert P.scenario('FS_XK')['auto_execute'] is False
