import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'family_router_f1.py';s=importlib.util.spec_from_file_location('f',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_bat_trach(): assert m.route('bat_trach')['state']=='ROUTED'
def test_form(): assert m.route('form')['profile']=='LUAN_TOU_FORM'
def test_24shan(): assert m.route('24shan')['state']=='ROUTED'
def test_xuan_kong_block(): assert m.route('xuan_kong')['state']=='BLOCKED_BY_PROFILE_BODY'
def test_unknown(): assert m.route('x')['state']=='UNSUPPORTED_FAMILY'
