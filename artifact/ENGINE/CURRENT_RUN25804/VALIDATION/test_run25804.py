import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'wrong_profile_i1.py';s=importlib.util.spec_from_file_location('w',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_wrong_profile(): assert not m.inject('X',{'A'})['executed']
def test_good_profile(): assert m.inject('A',{'A'})['executed']
def test_wrong_lane(): assert m.cross_domain('ZIWEI','FENGSHUI')['state'].startswith('FAIL_CLOSED')
def test_right_lane(): assert m.cross_domain('ZIWEI','PERSONAL_DESTINY')['state']=='OK'
def test_unknown_method(): assert m.cross_domain('X','PERSONAL_DESTINY')['state'].startswith('FAIL_CLOSED')
