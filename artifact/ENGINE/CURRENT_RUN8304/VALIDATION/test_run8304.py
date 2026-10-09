import sys,math
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8304'/'SEQUENCE'))
from calibration_v2 import *
def test_01_brierperfect():assert brier([0,1],[0,1])==0
def test_02_brierbad():assert brier([1,0],[0,1])==1
def test_03_loggood():assert logloss([.9],[1])<.2
def test_04_align():
 try:brier([.5],[1,0])
 except ValueError:pass
 else:raise AssertionError
def test_05_empty():
 try:logloss([],[])
 except ValueError:pass
 else:raise AssertionError
def test_06_gate():assert probability_gate({'calibrated':True,'proper_score_beats_baseline':True,'prospective_or_holdout':True})
def test_07_nocal():assert not probability_gate({'calibrated':False,'proper_score_beats_baseline':True,'prospective_or_holdout':True})
def test_08_nobase():assert not probability_gate({'calibrated':True,'proper_score_beats_baseline':False,'prospective_or_holdout':True})
def test_09_nohold():assert not probability_gate({'calibrated':True,'proper_score_beats_baseline':True,'prospective_or_holdout':False})
def test_10_missing():assert not probability_gate({})
def test_11_logfinite():assert math.isfinite(logloss([0],[0]))
def test_12_brierhalf():assert brier([.5],[1])==.25
