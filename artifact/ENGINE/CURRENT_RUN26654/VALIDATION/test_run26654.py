import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'terminal_contract_i3.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_run(): assert m.contract()['through_run']==26654
def test_next(): assert m.contract()['next_run']==26655
def test_unopened(): assert not m.contract()['run26655_opened']
def test_replan(): assert m.contract()['continuation']=='REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def test_v0(): assert m.contract()['active_line']=='V0.15.x-DEV'
