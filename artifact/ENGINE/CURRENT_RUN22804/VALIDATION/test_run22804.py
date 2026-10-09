import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ADAPTERS'/'meihua_body_use_e3.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_same(): assert m.relation(1,2)['relation']=='比和'
def test_use_generates_body(): assert m.relation(1,7)['relation']=='用生體'
def test_body_generates_use(): assert m.relation(4,3)['relation']=='體生用'
def test_body_controls_use(): assert m.relation(4,7)['relation']=='體克用'
def test_use_controls_body(): assert m.relation(1,3)['relation']=='用克體'
