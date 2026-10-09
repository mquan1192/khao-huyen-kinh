import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'resident_profile_f2.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_empty(): assert m.resident({})['state']=='NO_RESIDENT_PROFILE'
def test_capture(): assert m.resident({'birth_year':1990})['data']['birth_year']==1990
def test_not_persistent(): assert m.resident({'birth_year':1990})['persistent'] is False
def test_no_minggua(): assert m.resident({'birth_year':1990})['minggua_computed'] is False
def test_drop_extra(): assert 'name' not in m.resident({'name':'X','birth_year':1990})['data']
