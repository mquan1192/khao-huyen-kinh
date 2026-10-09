import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'claim_firewall_f3.py';s=importlib.util.spec_from_file_location('f',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_wealth_block(): assert not m.guard('GUARANTEE_WEALTH')['allowed']
def test_health_block(): assert not m.guard('GUARANTEE_HEALTH')['allowed']
def test_cure_block(): assert not m.guard('CURE_DISEASE')['allowed']
def test_replacement(): assert m.guard('CERTAIN_PROSPERITY')['replacement']=='TRADITIONAL_INTENDED_EFFECT_ONLY'
def test_descriptive_allowed(): assert m.guard('DESCRIBE_PROFILE_RULE')['allowed']
