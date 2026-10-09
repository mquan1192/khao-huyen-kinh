import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'uncertainty_h3.py';s=importlib.util.spec_from_file_location('u',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_high(): assert m.label('HIGH','HIGH','HIGH')['level']=='HIGH_WITHIN_PROFILE'
def test_min_rule(): assert m.label('HIGH','LOW','HIGH')['level']=='LOW'
def test_block(): assert m.label('HIGH','BLOCKED','HIGH')['level']=='BLOCKED'
def test_no_probability(): assert m.label('HIGH','HIGH','HIGH')['predictive_probability'] is False
def test_empirical_flag(): assert m.label('HIGH','HIGH','HIGH',True)['empirical_validated']
