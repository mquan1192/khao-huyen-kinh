import sys;from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'PRODUCTION'))
from stable_api import *
def req():return APIRequest('r1','forecast.generate',{'top_k':10})
def test_01_valid():assert req().validate()
def test_02_fp():assert req().fingerprint()==req().fingerprint()
def test_03_canonical():assert 'forecast.generate' in req().canonical()
def test_04_bad_schema():
 try:APIRequest('r','forecast.generate',{},'1').validate();assert False
 except ValueError:pass
def test_05_badop():
 try:APIRequest('r','x',{}).validate();assert False
 except ValueError:pass
def test_06_payload():
 try:APIRequest('r','forecast.generate',()).validate();assert False
 except TypeError:pass
def test_07_ok():assert response(req(),'OK',{})['status']=='OK'
def test_08_partial():assert response(req(),'PARTIAL',{},('gap',))['errors']==('gap',)
def test_09_okerrors():
 try:response(req(),'OK',{},('x',));assert False
 except ValueError:pass
def test_10_cap():assert operation_capability('forecast.generate',{'forecast.generate'})=='AVAILABLE'
def test_11_block():assert operation_capability('forecast.generate',set())=='BLOCKED_NOT_MATERIALIZED'
def test_12_unsupported():assert operation_capability('x',set())=='UNSUPPORTED'
