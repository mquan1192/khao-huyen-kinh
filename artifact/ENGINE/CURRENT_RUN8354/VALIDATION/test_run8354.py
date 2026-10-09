import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8354'/'SEQUENCE'))
from qualification_gate_v2 import *
def base():return {'real_frozen_dataset':True,'frozen_before_holdout':True,'walkforward_complete':True,'baseline_superiority':True,'multiple_testing_controlled':True}
def test_01_nodata():assert qualify({})['status']=='NO_RELIABLE_BASIS'
def test_02_reason():assert 'dataset' in qualify({})['reason']
def test_03_missing():assert qualify({'real_frozen_dataset':True})['status']=='EXPERIMENTAL_UNQUALIFIED'
def test_04_missingfields():assert len(qualify({'real_frozen_dataset':True})['missing'])==4
def test_05_exp():assert qualify(base())['status']=='QUALIFIED_EXPERIMENTAL_CANDIDATE'
def test_06_pros():assert qualify({**base(),'prospective_complete':True})['status']=='QUALIFIED_PROSPECTIVE_CANDIDATE'
def test_07_probfalse():assert qualify({**base(),'prospective_complete':True})['probability_claim'] is False
def test_08_probtrue():assert qualify({**base(),'prospective_complete':True,'probability_gate':True})['probability_claim']
def test_09_exp_probfalse():assert qualify({**base(),'probability_gate':True})['probability_claim'] is False
def test_10_onefail():assert qualify({**base(),'baseline_superiority':False})['status']=='EXPERIMENTAL_UNQUALIFIED'
def test_11_no_data_prob():assert qualify({'probability_gate':True})['probability_claim'] is False
def test_12_statusstr():assert isinstance(qualify(base())['status'],str)
