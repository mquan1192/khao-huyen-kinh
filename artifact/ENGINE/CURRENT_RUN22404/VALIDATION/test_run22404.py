import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'ZIWEI/personal_advice_envelope_e1.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def base(status='PROVIDED'):return {'sections':[{'target':'命宮','status':status,'signals':['x']}],'bounded_grade':{'grade':None}}
def test_ready(): assert m.synthesize(structural=base(),focus={})['status']=='READY_BOUNDED'
def test_partial(): assert m.synthesize(structural=base('UNRESOLVED_INTERPRETATION'),focus={})['status']=='PARTIAL'
def test_forbid_guarantee(): assert 'guaranteed_future' in m.synthesize(structural=base(),focus={})['advice_contract']['forbidden']
def test_epistemic(): assert 'not empirical' in m.synthesize(structural=base(),focus={})['epistemic_note']
def test_timing_default(): assert m.synthesize(structural=base(),focus={})['timing_status']=='NOT_REQUESTED'
