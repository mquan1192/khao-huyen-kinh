import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'advisory_contract_f3.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_no_source_block(): assert m.wrap('X',None,'Y')['state'].startswith('BLOCKED')
def test_source_ok(): assert m.wrap('X','P','Y')['state']=='ADVISORY_CANDIDATE'
def test_no_causality(): assert m.wrap('X','P','Y')['empirical_causality_claim'] is False
def test_no_guarantee(): assert m.wrap('X','P','Y')['guarantee'] is False
def test_intent_preserved(): assert m.wrap('X','P','wealth')['traditional_intended_effect']=='wealth'
