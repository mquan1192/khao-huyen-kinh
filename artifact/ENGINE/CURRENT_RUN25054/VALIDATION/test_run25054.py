import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'privacy_minimizer_h1.py';s=importlib.util.spec_from_file_location('p',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_drop_name(): assert 'name' not in m.minimize('PERSONAL_DESTINY',{'name':'A','birth_datetime':'x'})
def test_keep_birth(): assert 'birth_datetime' in m.minimize('PERSONAL_DESTINY',{'birth_datetime':'x'})
def test_feng_zones(): assert 'zones' in m.minimize('FENGSHUI',{'zones':[]})
def test_no_raw_persist(): assert m.retention_policy()['persist_raw_personal_input'] is False
def test_unknown_lane(): assert m.minimize('X',{'a':1})=={}
