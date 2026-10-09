import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SCENARIOS'/'construction_date_i2.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.run()['state']=='SCENARIO_COMPLETE'
def test_action(): assert m.run()['result']['action']=='修造動土'
def test_count(): assert m.run()['result']['evaluated_count']==14
def test_no_guarantee(): assert not m.run()['guaranteed_outcome']
def test_bad_input(): assert m.run({'action_type':'修造動土','date_start':'2027-02-01','date_end':'2027-02-03'})['state']=='BLOCKED_INPUT'
