import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'scenario_truth_i3.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_pass(): assert m.audit()['state']=='PASS'
def test_six(): assert m.audit()['scenario_count']==6
def test_no_guarantees(): assert all(not x['guaranteed'] for x in m.audit()['rows'])
def test_no_probability_claims(): assert all(not x['probability_claim'] for x in m.audit()['rows'])
def test_no_vote(): assert not m.audit()['majority_vote']
