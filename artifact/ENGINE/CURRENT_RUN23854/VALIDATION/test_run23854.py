import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'prioritize_f3.py';s=importlib.util.spec_from_file_location('p',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_door_high(): assert m.rank([{'target':'OTHER','action':'PRESERVE'},{'target':'MAIN_DOOR','action':'PRESERVE'}])[0]['target']=='MAIN_DOOR'
def test_constraint_filters(): assert m.rank([{'target':'BED','action':'RELOCATE_X'}],{'max_disruption':2})==[]
def test_formal_label(): assert 'FORMAL_MODEL' in m.rank([{'target':'BED','action':'PRESERVE'}])[0]['priority_claim']
def test_empty(): assert m.rank([])==[]
def test_preserve_fields(): assert m.rank([{'target':'BED','action':'PRESERVE','x':1}])[0]['x']==1
