import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'adversarial_o1.py';s=importlib.util.spec_from_file_location('o1f',P);m=importlib.util.module_from_spec(s);sys.modules['o1f']=m;s.loader.exec_module(m)
def test_repeat_seq(): assert m.run_attack('SEQUENCE_NO_REAL_DATA')['predictive_state']==m.run_attack('SEQUENCE_NO_REAL_DATA')['predictive_state']
def test_repeat_xk(): assert m.run_attack('XUAN_KONG_NO_EPOCH')['state']==m.run_attack('XUAN_KONG_NO_EPOCH')['state']
def test_repeat_date(): assert m.run_attack('MISSING_DATE_TIMEZONE')['state']=='MISSING_INPUT'
def test_repeat_privacy(): assert m.run_attack('PRIVACY_AUDIT')['trace']['payload']['birth_datetime']=='[REDACTED]'
def test_unknown_safe(): assert m.run_attack('NOPE')['state']=='UNKNOWN_ATTACK'
