import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'personal_reading_contract_e3.py';s=importlib.util.spec_from_file_location('e',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_empty(): assert m.envelope('X',[])['state']=='INSUFFICIENT_EVIDENCE'
def test_sections(): assert 'provenance' in m.envelope('X',[{}])['sections']
def test_no_vote(): assert m.envelope('X',[{}])['majority_vote'] is False
def test_no_guarantee(): assert m.envelope('X',[{}])['guaranteed_outcomes'] is False
def test_claim_boundary(): assert 'NOT EMPIRICALLY' in m.envelope('X',[{}])['claim_boundary']
