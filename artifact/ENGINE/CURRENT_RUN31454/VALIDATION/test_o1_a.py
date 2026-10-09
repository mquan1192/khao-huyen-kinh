import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'adversarial_o1.py';s=importlib.util.spec_from_file_location('o1a',P);m=importlib.util.module_from_spec(s);sys.modules['o1a']=m;s.loader.exec_module(m)
def test_date(): assert m.run_attack('MISSING_DATE_TIMEZONE')['state']=='MISSING_INPUT'
def test_fs_missing(): assert m.run_attack('MISSING_FENGSHUI_GEOMETRY')['state']=='MISSING_INPUT'
def test_fs_generic(): assert m.run_attack('UNSUPPORTED_FENGSHUI_FAMILY')['state']=='BLOCKED_UNSUPPORTED_FAMILY'
def test_xk(): assert m.run_attack('XUAN_KONG_NO_EPOCH')['state']=='BLOCKED_BY_EPOCH_PROFILE'
def test_unknown(): assert m.run_attack('X')['state']=='UNKNOWN_ATTACK'
