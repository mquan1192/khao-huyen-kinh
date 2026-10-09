import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5354'/'SEQUENCE'));from ensemble_gate import *
def test_01_pass(): assert symbolic_boost_allowed({'status':'PASSED_HOLDOUT'})
def test_02_fail(): assert not symbolic_boost_allowed({'status':'FAILED'})
def test_03_block(): assert combine({1:1},{1:1},{'status':'FAILED'},1)['status'].startswith('BLOCKED')
def test_04_no_weight(): assert combine({1:1},{1:9},{'status':'FAILED'},0)['scores'][1]==1
def test_05_combine(): assert combine({1:1},{1:2},{'status':'PASSED_HOLDOUT'},.5)['scores'][1]==2
def test_06_requires_own(): assert combine({},{},{'status':'PASSED_HOLDOUT'})['status']=='REQUIRES_OWN_WALKFORWARD'
def test_07_valid(): assert ensemble_validated({'evaluation':'PASSED_WALKFORWARD'})
def test_08_not_valid(): assert not ensemble_validated({'evaluation':'PASSED_HOLDOUT'})
def test_09_union(): assert set(combine({1:1},{2:2},{'status':'PASSED_HOLDOUT'},1)['scores'])=={1,2}
def test_10_zero_missing(): assert combine({1:1},{2:2},{'status':'PASSED_HOLDOUT'},1)['scores'][2]==2
def test_11_rule_none(): assert not symbolic_boost_allowed({})
def test_12_block_keeps_num(): assert combine({1:3},{1:9},{'status':'FAILED'},1)['scores'][1]==3
def test_13_weight2(): assert combine({1:1},{1:2},{'status':'PASSED_HOLDOUT'},2)['scores'][1]==5
def test_14_holdout_not_transfer(): assert not ensemble_validated({'evaluation':'PASSED_HOLDOUT'})
