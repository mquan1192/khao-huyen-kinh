import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SCENARIOS'/'question_divination_i2.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.run()['state']=='SCENARIO_COMPLETE'
def test_methods(): assert m.run()['methods']==['LIUYAO','MEIHUA']
def test_reading(): assert m.run()['reading']['state']=='BOUNDED_READING'
def test_no_vote(): assert not m.run()['majority_vote']
def test_missing(): assert m.run({'category':'DOCUMENT'})['state']=='BLOCKED_INPUT'
