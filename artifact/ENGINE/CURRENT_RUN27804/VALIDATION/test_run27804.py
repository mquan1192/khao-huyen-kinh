from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'ZIWEI/timing_advice_guard_k1.py';s=importlib.util.spec_from_file_location('k1guard',P);m=importlib.util.module_from_spec(s);sys.modules['k1guard']=m;s.loader.exec_module(m)
def test_block(): assert m.guard({'tags':['CERTAIN_DEATH']})['state']=='BLOCKED_OVERCLAIM'
def test_ok(): assert m.guard({'state':'FAVORABLE'})['state']=='READY_BOUNDED'
def test_no_fact(): assert m.guard({})['render_as_fact'] is False
def test_integrate(): assert m.integrate({}, {})['state']=='BOUNDED_PERSONAL_READING'
def test_no_guarantee(): assert m.integrate({}, {})['guarantees'] is False
