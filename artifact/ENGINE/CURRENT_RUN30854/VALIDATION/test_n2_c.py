import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'risk_countermeasure_n2.py';s=importlib.util.spec_from_file_location('rk',P);m=importlib.util.module_from_spec(s);sys.modules['rk']=m;s.loader.exec_module(m)
def test_attach(): assert m.attach([{'id':'A'}],[{'action_id':'A','risk':'X'}])[0]['risks'][0]['risk']=='X'
def test_global(): assert len(m.attach([{'id':'A'}],[{'risk':'X'}])[0]['risks'])==1
def test_invalid_ready(): assert m.require_invalidation({'invalidation':['X']})['state']=='READY'
def test_invalid_review(): assert m.require_invalidation({})['state'].startswith('REVIEW')
def test_fallback(): assert m.attach([{'fallback':'B'}],[])[0]['fallback']=='B'
