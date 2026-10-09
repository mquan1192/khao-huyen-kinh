import importlib.util,pathlib,sys,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'set_calibration_m2.py';s=importlib.util.spec_from_file_location('cb',P);m=importlib.util.module_from_spec(s);sys.modules['cb']=m;s.loader.exec_module(m)
def test_bad_prob():
 with pytest.raises(ValueError):m.event_membership_brier({1:1.2},{1},{1})
def test_empty(): assert m.event_membership_brier({},set(),[]) is None
def test_zero_weights(): assert m.rescale_to_expected_k({1:0,2:0},1)=={1:0.0,2:0.0}
def test_kzero(): assert sum(m.rescale_to_expected_k({1:1},0).values())==0
def test_badk():
 with pytest.raises(ValueError):m.rescale_to_expected_k({1:1},-1)
