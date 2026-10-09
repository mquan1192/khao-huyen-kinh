import importlib.util,pathlib,sys,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'nested_selection_m1.py';s=importlib.util.spec_from_file_location('n2',P);m=importlib.util.module_from_spec(s);sys.modules['n2']=m;s.loader.exec_module(m)
def test_protocol(): assert m.nested_protocol(60,['A'])['state']=='READY'
def test_selection_scope(): assert m.nested_protocol(60,['A'])['selection_scope']=='INNER_ONLY'
def test_eval_scope(): assert m.nested_protocol(60,['A'])['final_evaluation_scope']=='OUTER_ONLY'
def test_short(): assert m.nested_protocol(20,['A'])['state']=='INSUFFICIENT_DATA'
def test_invalid():
 with pytest.raises(ValueError):m.outer_splits(50,5)
