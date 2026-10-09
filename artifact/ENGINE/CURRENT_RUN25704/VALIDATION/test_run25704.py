import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'user_answer_h3.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ready(): assert m.answer('X','c',[],[],{},[])['state']=='ANSWER_READY'
def test_concise_trace_hidden(): assert m.answer('X','c',[],[],{},[1])['trace'] is None
def test_audit_trace(): assert m.answer('X','c',[],[],{},[1],'AUDIT')['trace']==[1]
def test_no_guarantee(): assert m.answer('X','c',[],[],{},[])['guaranteed_outcomes'] is False
def test_classes_separate(): assert m.answer('X','c',[],[],{},[])['claim_classes_separated']
