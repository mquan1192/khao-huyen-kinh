from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'ORCHESTRATION/event_divination_synthesis_k3.py';s=importlib.util.spec_from_file_location('k3syn',P);m=importlib.util.module_from_spec(s);sys.modules['k3syn']=m;s.loader.exec_module(m)
def test_liuyao(): assert m.synthesize('LIUYAO',{'state':'A'})['state']=='BOUNDED_EVENT_READING'
def test_meihua(): assert m.synthesize('MEIHUA',{'state':'A'})['primary_method']=='MEIHUA'
def test_conflict(): assert m.synthesize('LIUYAO',{'state':'A'},[{'state':'B'}])['state']=='PROFILE_OR_METHOD_CONFLICT_PRESERVED'
def test_no_vote(): assert m.synthesize('LIUYAO',{'state':'A'})['majority_vote'] is False
def test_no_prob(): assert m.synthesize('LIUYAO',{'state':'A'})['probability'] is None
