import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'BAZI'/'personal_envelope_e2.py';s=importlib.util.spec_from_file_location('e',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_empty_blocked(): assert m.build([])['state']=='INSUFFICIENT_PROFILE_OUTPUT'
def test_bounded_state(): assert m.build([{'profile':'P','state':'OK'}])['state']=='BOUNDED_TRADITIONAL_READING'
def test_no_guarantee(): assert m.build([{'profile':'P'}])['guarantees'] is False
def test_claim_boundary(): assert 'NOT_FACT' in m.build([{'profile':'P'}])['claim_boundary']
def test_unresolved_preserved(): assert len(m.build([{'profile':'P','state':'BLOCKED_X'}])['unresolved'])==1
