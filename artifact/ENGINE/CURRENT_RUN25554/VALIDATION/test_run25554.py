import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'provenance_trace_h3.py';s=importlib.util.spec_from_file_location('p',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.trace([{'method':'M','profile':'P','evidence_class':'TRADITIONAL_RULE'}])['complete']
def test_incomplete(): assert not m.trace([{'method':'M'}])['complete']
def test_preserve_source(): assert m.trace([{'method':'M','profile':'P','evidence_class':'X','source':'S'}])['entries'][0]['source']=='S'
def test_empty_complete(): assert m.trace([])['complete']
def test_state(): assert m.trace([])['state']=='TRACE_READY'
