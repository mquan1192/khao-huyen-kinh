import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN4904'/'SEQUENCE'))
from feature_store import *
def r(k='2026-01-01T00:00:00+00:00',a='2026-01-01T00:00:00+00:00'): return FeatureRecord('e','x',1,k,a)
def test_01_visible(): assert len(visible([r()],'2026-01-02T00:00:00+00:00'))==1
def test_02_known_future_hidden(): assert not visible([r(k='2026-02-01T00:00:00+00:00')],'2026-01-02T00:00:00+00:00')
def test_03_available_future_hidden(): assert not visible([r(a='2026-02-01T00:00:00+00:00')],'2026-01-02T00:00:00+00:00')
def test_04_missing(): assert require_feature([], 'x','2026-01-01T00:00:00+00:00').status=='MISSING'
def test_05_present(): assert require_feature([r()],'x','2026-01-02T00:00:00+00:00').value==1
def test_06_fp_len(): assert len(fingerprint({'a':1}))==64
def test_07_fp_stable(): assert fingerprint({'a':1})==fingerprint({'a':1})
def test_08_fp_diff(): assert fingerprint({'a':1})!=fingerprint({'a':2})
def test_09_status(): assert r().status=='RESOLVED'
def test_10_prov(): assert r().provenance==''
def test_11_event(): assert r().event_id=='e'
def test_12_name(): assert r().name=='x'
