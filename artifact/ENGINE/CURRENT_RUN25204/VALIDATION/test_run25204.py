import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'evidence_class_h2.py';s=importlib.util.spec_from_file_location('e',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_known(): assert m.normalize({'evidence_class':'TRADITIONAL_RULE'})['state']=='OK'
def test_unknown(): assert m.normalize({'evidence_class':'MAGIC'})['state'].startswith('BLOCKED')
def test_provenance(): assert m.normalize({'evidence_class':'SOURCE_WITNESS_CLAIM','provenance':'W'})['provenance']=='W'
def test_no_rule_to_predictive(): assert not m.can_upgrade('TRADITIONAL_RULE','PREDICTIVE_CLAIM')
def test_predictive_can_describe(): assert m.can_upgrade('PREDICTIVE_CLAIM','EMPIRICAL_CLAIM')
