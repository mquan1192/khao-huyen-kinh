import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'ensemble_null_g2.py';s=importlib.util.spec_from_file_location('e',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ensemble_top(): assert m.ensemble({'a':[(1,2),(3,4)],'b':[(1,2)]})[0]['candidate']==(1,2)
def test_models_count(): assert m.ensemble({'a':[(1,2)],'b':[(1,2)]})[0]['models']==2
def test_no_null(): assert m.equal_budget_gate(1,[])['state']=='UNRESOLVED_NO_NULL'
def test_null_eval(): assert m.equal_budget_gate(3,[1,2,4])['state']=='EVALUATED'
def test_no_predict_claim(): assert m.equal_budget_gate(3,[1,2,4])['predictive_claim'] is False
