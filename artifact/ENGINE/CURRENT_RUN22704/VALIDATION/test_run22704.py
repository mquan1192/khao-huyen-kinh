import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'BAZI'/'profile_router_e2.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_auto_blocked(): assert m.route('AUTO',{})['state']=='PROFILE_REQUIRED'
def test_universal_blocked(): assert m.route('UNIVERSAL',{})['state']=='PROFILE_REQUIRED'
def test_known_route(): assert m.route('ZIPING_MONTH_COMMAND_V1',{'x':1})['state']=='ROUTED'
def test_unknown_profile(): assert m.route('X',{})['state']=='UNSUPPORTED_PROFILE'
def test_parallel_not_merged(): assert m.compose([{'profile':'A'},{'profile':'B'}])['merged_rule'] is False
