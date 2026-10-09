import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'multi_goal_router_n1.py';s=importlib.util.spec_from_file_location('r1',P);m=importlib.util.module_from_spec(s);sys.modules['r1']=m;s.loader.exec_module(m)
def test_norm(): assert m.normalize(['destiny','date'])==['PERSONAL_DESTINY','AUSPICIOUS_DATE']
def test_dedupe(): assert m.normalize(['date','DATE'])==['AUSPICIOUS_DATE']
def test_empty(): assert m.route([],{})['state']=='INTENT_REQUIRED'
def test_missing(): assert m.route(['date'],{})['state']=='MISSING_INPUT'
def test_vote(): assert m.route(['date'],{})['majority_vote'] is False
