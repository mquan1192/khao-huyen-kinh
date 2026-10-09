import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'countermeasure_planner_n2.py';s=importlib.util.spec_from_file_location('cp1',P);m=importlib.util.module_from_spec(s);sys.modules['cp1']=m;s.loader.exec_module(m)
def test_trad_source(): assert m.gate_action({'evidence_class':'TRADITIONAL_RULE','profile_or_source':'X'})['state']=='ACCEPTED'
def test_trad_missing(): assert m.gate_action({'evidence_class':'TRADITIONAL_RULE'})['state']=='BLOCKED_MISSING_PROFILE_SOURCE'
def test_unknown(): assert m.gate_action({'evidence_class':'MAGIC'})['state']=='BLOCKED_UNSUPPORTED_EVIDENCE'
def test_guarantee(): assert m.gate_action({'evidence_class':'FORMAL_MODEL','guaranteed_outcome':True})['state']=='BLOCKED_GUARANTEE_CLAIM'
def test_practical(): assert m.gate_action({'evidence_class':'PRACTICAL_CONSTRAINT'})['state']=='ACCEPTED'
