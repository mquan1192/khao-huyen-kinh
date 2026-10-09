import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'action_planner_h2.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_action(): assert m.plan([{'practical_action':'MOVE'}])['actions'][0]['action']=='MOVE'
def test_no_guarantee(): assert m.plan([{'practical_action':'MOVE'}])['actions'][0]['guaranteed_outcome'] is False
def test_separate(): assert m.plan([])['metaphysical_claim_separate']
def test_not_ready_empty(): assert m.plan([])['execution_ready'] is False
def test_sort_cost(): assert m.sort_actions([{'cost':2},{'cost':1}])[0]['cost']==1
