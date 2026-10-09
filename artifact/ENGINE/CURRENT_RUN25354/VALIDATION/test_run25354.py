import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'doctrine_synthesis_h2.py';s=importlib.util.spec_from_file_location('s',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_stage_order(): assert m.STAGES[0]=='MULTI_SCHOOL_KNOWLEDGE' and m.STAGES[-1]=='EXECUTION'
def test_context(): assert m.synthesize([],context={'x':1})['context']['x']==1
def test_state(): assert m.synthesize([])['state']=='SYNTHESIS_SCAFFOLD_READY'
def test_add_action(): assert m.add_action(m.synthesize([]),'A','R')['strategy'][0]['action']=='A'
def test_default_evidence(): assert m.add_action(m.synthesize([]),'A','R')['strategy'][0]['evidence_class']=='FORMAL_MODEL'
