import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5954'/'VALIDATION_ENGINE'))
from qualification_matrix import *
def good(**kw):
 d=dict(clean_holdout=True,walkforward_stable=True,baseline_beaten=True,multiple_testing_controlled=True,dependency_accounted=True,prospective_evidence=True);d.update(kw);return d
def test_01_prospective(): assert qualify_method(good())['status']=='QUALIFIED_PROSPECTIVE_CANDIDATE'
def test_02_claim(): assert qualify_method(good())['predictive_claim']
def test_03_no_holdout(): assert qualify_method(good(clean_holdout=False))['status']=='NO_RELIABLE_BASIS'
def test_04_no_baseline(): assert 'baseline_beaten' in qualify_method(good(baseline_beaten=False))['missing']
def test_05_no_multi(): assert 'multiple_testing_controlled' in qualify_method(good(multiple_testing_controlled=False))['missing']
def test_06_no_dep(): assert 'dependency_accounted' in qualify_method(good(dependency_accounted=False))['missing']
def test_07_no_prospective(): assert qualify_method(good(prospective_evidence=False))['status']=='QUALIFIED_EXPERIMENTAL_CANDIDATE'
def test_08_no_prospective_claim(): assert not qualify_method(good(prospective_evidence=False))['predictive_claim']
def test_09_prob_na(): assert probability_qualification({})['status']=='NOT_APPLICABLE'
def test_10_prob_fail(): assert probability_qualification({'probabilistic_output':True})['status']=='PROBABILITY_NOT_QUALIFIED'
def test_11_prob_cal_only(): assert probability_qualification({'probabilistic_output':True,'calibration_validated':True})['status']=='PROBABILITY_NOT_QUALIFIED'
def test_12_prob_ok(): assert probability_qualification({'probabilistic_output':True,'calibration_validated':True,'proper_score_baseline_beaten':True})['status']=='PROBABILITY_QUALIFIED'
def test_13_prob_missing(): assert 'proper_score_baseline_beaten' in probability_qualification({'probabilistic_output':True,'calibration_validated':True})['missing']
def test_14_walkforward(): assert 'walkforward_stable' in qualify_method(good(walkforward_stable=False))['missing']
