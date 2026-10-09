import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6204'/'PRODUCTION'));from benchmark_bundle import *
def f():return {'null_small':{'x':1},'injected_small':{'x':2},'chronology_guard':{'x':3}}
def test_01_manifest(): assert len(fixture_manifest(f()))==3
def test_02_sorted(): assert [x['name'] for x in fixture_manifest({'b':{},'a':{}})]==['a','b']
def test_03_hashlen(): assert all(len(x['sha256'])==64 for x in fixture_manifest(f()))
def test_04_stable(): assert fixture_manifest(f())==fixture_manifest(f())
def test_05_bundlehash(): assert len(bundle_fingerprint(f(),'1'))==64
def test_06_runner_changes(): assert bundle_fingerprint(f(),'1')!=bundle_fingerprint(f(),'2')
def test_07_valid(): assert validate_bundle(f())['status']=='VALID'
def test_08_missing(): assert validate_bundle({})['status']=='INVALID'
def test_09_missing_names(): assert 'null_small' in validate_bundle({})['missing']
def test_10_payload_change():
 a=f();b=f();b['null_small']={'x':9};assert bundle_fingerprint(a,'1')!=bundle_fingerprint(b,'1')
def test_11_tuple(): assert isinstance(fixture_manifest(f()),tuple)
def test_12_no_missing(): assert validate_bundle(f())['missing']==()
