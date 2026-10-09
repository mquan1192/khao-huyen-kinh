import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'advanced_family_gate_f1.py';s=importlib.util.spec_from_file_location('g',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_sanhe_block(): assert m.gate('SAN_HE')['state']=='BLOCKED_BY_PROFILE_OR_WITNESS'
def test_xk_block(): assert m.gate('SAN_YUAN_XUAN_KONG')['state']=='BLOCKED_BY_PROFILE_OR_WITNESS'
def test_flying_block(): assert m.gate('FLYING_STAR')['state']=='BLOCKED_BY_PROFILE_OR_WITNESS'
def test_research_profile_not_exec(): assert m.gate('SAN_HE','P','W')['executable'] is False
def test_other(): assert m.gate('BAT_TRACH')['state']=='NOT_THIS_GATE'
