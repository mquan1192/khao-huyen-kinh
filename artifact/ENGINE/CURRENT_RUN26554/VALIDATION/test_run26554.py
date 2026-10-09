import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'continuity_i3.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_pass(): assert m.audit()['state']=='PASS'
def test_v0(): assert m.audit()['active_line'].startswith('V0.')
def test_chat(): assert m.audit()['primary_environment']=='GPT_CHAT'
def test_work_fallback(): assert m.audit()['work_policy']=='FALLBACK_ONLY'
def test_not_promoted(): assert not m.audit()['canonical_promotion']
