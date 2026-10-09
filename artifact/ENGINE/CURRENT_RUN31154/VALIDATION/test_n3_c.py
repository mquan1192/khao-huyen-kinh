import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_session_n3.py';s=importlib.util.spec_from_file_location('cs3',P);m=importlib.util.module_from_spec(s);sys.modules['cs3']=m;s.loader.exec_module(m)
def test_redact_birth(): assert m.redact_payload({'birth_datetime':'X'})['birth_datetime']=='[REDACTED]'
def test_redact_addr(): assert m.redact_payload({'address':'X'})['address']=='[REDACTED]'
def test_redact_rows(): assert m.redact_payload({'rows':[1,2]})['rows']=='[REDACTED]'
def test_keep_timezone(): assert m.redact_payload({'timezone':'Z'})['timezone']=='Z'
def test_audit_redacted():
 p={'birth_datetime':'X','timezone':'Z'};r=m.build(['destiny'],p,mode='AUDIT');assert r['trace']['payload']['birth_datetime']=='[REDACTED]'
