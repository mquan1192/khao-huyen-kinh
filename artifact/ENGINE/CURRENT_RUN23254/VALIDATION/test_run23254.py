import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'form_observation_f1.py';s=importlib.util.spec_from_file_location('o',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing_all(): assert len(m.assess({})['missing'])==4
def test_missing_water(): assert m.assess({'dragon':1,'site':1,'sand':1})['missing']==['water']
def test_complete(): assert m.assess({'dragon':'A','site':'B','sand':'C','water':'D'})['state']=='OBSERVATION_COMPLETE'
def test_no_empirical_claim(): assert m.assess({'dragon':1,'site':1,'sand':1,'water':1})['empirical_claim'] is False
def test_interpretation_not_invented(): assert m.assess({'dragon':1,'site':1,'sand':1,'water':1})['traditional_interpretation']=='REQUIRES_PROFILE_RULE_BODY'
