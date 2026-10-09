import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5554'/'FORECAST'));from output_contract import *
def o(e='NO_RELIABLE_BASIS'):return build_output(deterministic=None,statistical=((1,2),),symbolic={'ZIWEI':((2,3),)},integrated=((1,3),),evidence={'status':e},baseline='RANDOM_EQUAL_BUDGET',falsification='WALK_FORWARD',uncertainty='HIGH')
def test_01_status(): assert o()['status']=='NO_RELIABLE_BASIS'
def test_02_det(): assert o()['deterministic_pattern'] is None
def test_03_stat(): assert o()['statistical_candidates']==((1,2),)
def test_04_sym(): assert 'ZIWEI' in o()['traditional_symbolic_candidates']
def test_05_int(): assert o()['integrated_candidates']==((1,3),)
def test_06_base(): assert o()['baseline']=='RANDOM_EQUAL_BUDGET'
def test_07_fals(): assert o()['falsification']=='WALK_FORWARD'
def test_08_unc(): assert o()['uncertainty']=='HIGH'
def test_09_not_prob(): assert not o()['score_is_probability']
def test_10_claim_false(): assert not can_claim_probability(o())
def test_11_claim_true():
 x=o();x['calibration']={'validated':True};assert can_claim_probability(x)
def test_12_evidence_status(): assert o('EVIDENCE_SUPPORTED_EXPERIMENTALLY')['status'].startswith('EVIDENCE')
