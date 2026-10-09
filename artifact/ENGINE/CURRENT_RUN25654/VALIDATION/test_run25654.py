import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'privacy_redaction_h3.py';s=importlib.util.spec_from_file_location('p',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_remove_concise(): assert 'full_name' not in m.redact({'full_name':'A'})
def test_redact_audit(): assert m.redact({'full_name':'A'},True)['full_name']=='[REDACTED]'
def test_keep_normal(): assert m.redact({'focus':'career'})['focus']=='career'
def test_session_only(): assert m.persistence_contract()['raw_personal_data_default']=='SESSION_ONLY'
def test_explicit_only(): assert m.persistence_contract()['artifact_persistence']=='EXPLICIT_REQUEST_ONLY'
