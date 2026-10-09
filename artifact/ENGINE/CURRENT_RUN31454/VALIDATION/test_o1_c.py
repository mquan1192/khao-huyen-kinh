import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'adversarial_o1.py';s=importlib.util.spec_from_file_location('o1c',P);m=importlib.util.module_from_spec(s);sys.modules['o1c']=m;s.loader.exec_module(m)
def test_redact(): assert m.run_attack('PRIVACY_AUDIT')['trace']['payload']['birth_datetime']=='[REDACTED]'
def test_privacy_lane(): assert m.run_attack('PRIVACY_AUDIT')['lanes']==['PERSONAL_DESTINY']
def test_no_vote(): assert m.run_attack('PRIVACY_AUDIT')['majority_vote'] is False
def test_no_guarantee(): assert m.run_attack('PRIVACY_AUDIT')['guaranteed_outcomes'] is False
def test_trace_exists(): assert m.run_attack('PRIVACY_AUDIT')['trace'] is not None
