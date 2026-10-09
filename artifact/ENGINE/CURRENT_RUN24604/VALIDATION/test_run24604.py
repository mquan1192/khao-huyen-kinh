import importlib.util,pathlib,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'rolling_origin_g3.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_first(): assert m.splits(10,4,2,2,1)[0]==((0,1,2,3),(5,6))
def test_leakage(): assert all(m.leakage_free(x) for x in m.splits(20,5,2,2,1))
def test_no_split(): assert m.splits(4,4)==[]
def test_gap(): assert min(m.splits(8,3,1,1,2)[0][1])-max(m.splits(8,3,1,1,2)[0][0])==3
def test_bad():
 with pytest.raises(ValueError):m.splits(10,0)
