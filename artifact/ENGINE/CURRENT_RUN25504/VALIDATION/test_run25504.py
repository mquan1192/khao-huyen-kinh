import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'response_mode_h3.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_concise(): assert m.render({'conclusion':'x'})['mode']=='CONCISE'
def test_audit_has_provenance(): assert 'provenance' in m.render({},'AUDIT')
def test_concise_no_provenance(): assert 'provenance' not in m.render({},'CONCISE')
def test_actions(): assert m.render({'actions':[1]})['actions']==[1]
def test_bad_mode(): assert m.render({},'LONG')['state']=='UNSUPPORTED_MODE'
