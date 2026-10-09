import importlib.util,pathlib,sys,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'metrics_m1.py';s=importlib.util.spec_from_file_location('m2',P);m=importlib.util.module_from_spec(s);sys.modules['m2']=m;s.loader.exec_module(m)
def test_none(): assert m.mae([],[]) is None
def test_range():
 with pytest.raises(ValueError):m.brier_binary([1],[1.2])
def test_zero_base(): assert m.skill(1,0)['state']=='UNRESOLVED_ZERO_BASELINE'
def test_reverse_skill(): assert m.skill(2,1,False)['beats_baseline']
def test_logloss_good(): assert m.logloss_binary([1],[.9])<m.logloss_binary([1],[.6])
