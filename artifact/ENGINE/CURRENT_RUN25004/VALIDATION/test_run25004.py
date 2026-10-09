import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'missing_input_h1.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_label(): assert m.prompt_plan(['birth_datetime'])[0]['ask']=='ngày giờ sinh'
def test_limit(): assert len(m.prompt_plan(['a','b','c','d','e']))==4
def test_empty(): assert m.prompt_plan([])==[]
def test_field_preserved(): assert m.prompt_plan(['question'])[0]['field']=='question'
def test_unknown_field(): assert m.prompt_plan(['x'])[0]['ask']=='x'
