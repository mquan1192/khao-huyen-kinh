import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'nested_selection_m1.py';s=importlib.util.spec_from_file_location('n1',P);m=importlib.util.module_from_spec(s);sys.modules['n1']=m;s.loader.exec_module(m)
def test_outer(): assert len(m.outer_splits(50,30,1,5))==4
def test_order(): assert max(m.outer_splits(50,30)[0][0])<min(m.outer_splits(50,30)[0][1])
def test_inner(): assert m.inner_splits(tuple(range(30)))[0][0][-1]==14
def test_select(): assert m.select_model({'A':[1,2],'B':[2,3]})['model']=='B'
def test_block(): assert m.select_model({})['state'].startswith('BLOCKED')
