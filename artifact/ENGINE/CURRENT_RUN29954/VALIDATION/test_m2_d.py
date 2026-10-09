import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'budget_null_m2.py';s=importlib.util.spec_from_file_location('bn',P);m=importlib.util.module_from_spec(s);sys.modules['bn']=m;s.loader.exec_module(m)
def test_len(): assert len(m.null_best_distribution(range(1,11),3,{1,2,3},5,20,0))==20
def test_deterministic(): assert m.null_best_distribution(range(1,11),3,{1,2,3},5,20,0)==m.null_best_distribution(range(1,11),3,{1,2,3},5,20,0)
def test_gate(): assert m.budget_matched_gate(3,[0,1,2])['beats_null_mean']
def test_noclaim(): assert m.budget_matched_gate(3,[0,1,2])['predictive_claim'] is False
def test_empty(): assert m.budget_matched_gate(1,[])['state']=='UNRESOLVED_NO_NULL'
