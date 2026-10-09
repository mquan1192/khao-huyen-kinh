import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8054'/'SEQUENCE'))
from forecast_artifact_v2 import *
def f():return freeze('abc','2026-01-01',('m1',),('p1',),10,'U',[(1,2)])
def test_01_id():assert len(f().forecast_id)==16
def test_02_hash():assert f().dataset_hash=='abc'
def test_03_sem():assert f().score_semantics=='RANKING_NOT_PROBABILITY'
def test_04_none():assert f().outcome is None
def test_05_attach():assert attach_outcome(f(),(1,2)).outcome==(1,2)
def test_06_immutable():
 x=f()
 try:x.dataset_hash='x'
 except Exception:pass
 else:raise AssertionError
def test_07_double():
 x=attach_outcome(f(),(1,2))
 try:attach_outcome(x,(2,3))
 except ValueError:pass
 else:raise AssertionError
def test_08_budget():assert f().search_budget==10
def test_09_space():assert f().candidate_space=='U'
def test_10_top():assert f().top==((1,2),)
def test_11_deterministic():assert f().forecast_id==f().forecast_id
def test_12_method():assert f().method_versions==('m1',)
