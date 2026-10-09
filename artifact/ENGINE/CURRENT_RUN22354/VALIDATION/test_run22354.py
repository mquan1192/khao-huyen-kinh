import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'ZIWEI/palace_focus_router_e1.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_career(): assert m.route_focus('career')['palaces'][0]=='官祿'
def test_wealth(): assert '財帛' in m.route_focus('wealth')['palaces']
def test_general(): assert m.route_focus('general')['palaces'][0]=='命宮'
def test_unknown(): assert m.route_focus('zzz')['status']=='UNSUPPORTED_INTENT'
def test_formal(): assert m.route_focus('career')['epistemic_class']=='FORMAL_MODEL'
