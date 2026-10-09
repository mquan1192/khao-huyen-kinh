import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8104'/'SEQUENCE'))
from hypothesis_freeze_v2 import *
def test_01_stages():assert len(STAGES)==5
def test_02_freeze():assert freeze({'rule':{'x':1}})['stage']=='FROZEN'
def test_03_copy():
 h={'rule':{'x':1}};f=freeze(h);h['rule']['x']=2;assert f['frozen_rule']['x']==1
def test_04_badfreeze():
 try:freeze({'stage':'FROZEN'})
 except ValueError:pass
 else:raise AssertionError
def test_05_advance():assert advance({'stage':'FROZEN'},'HOLDOUT_EVALUATED')['stage']=='HOLDOUT_EVALUATED'
def test_06_skip():
 try:advance({'stage':'DISCOVERY'},'HOLDOUT_EVALUATED')
 except ValueError:pass
 else:raise AssertionError
def test_07_badtarget():
 try:advance({'stage':'DISCOVERY'},'BAD')
 except ValueError:pass
 else:raise AssertionError
def test_08_noboost_disc():assert not may_use_for_candidate_boost({'stage':'DISCOVERY','holdout_pass':True})
def test_09_noboost_fail():assert not may_use_for_candidate_boost({'stage':'HOLDOUT_EVALUATED','holdout_pass':False})
def test_10_boost_hold():assert may_use_for_candidate_boost({'stage':'HOLDOUT_EVALUATED','holdout_pass':True})
def test_11_boost_pros():assert may_use_for_candidate_boost({'stage':'PROSPECTIVE_REGISTERED','holdout_pass':True})
def test_12_default():assert not may_use_for_candidate_boost({})
