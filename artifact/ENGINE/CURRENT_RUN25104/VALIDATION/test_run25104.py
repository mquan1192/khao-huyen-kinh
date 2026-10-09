import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'execution_plan_h1.py';s=importlib.util.spec_from_file_location('e',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_destiny_firewall(): assert m.plan('PERSONAL_DESTINY')['steps'][-1]=='CLAIM_FIREWALL'
def test_feng_diag(): assert 'DIAGNOSIS' in m.plan('FENGSHUI')['steps']
def test_date_factors(): assert 'FACTORS' in m.plan('AUSPICIOUS_DATE')['steps']
def test_sequence_null(): assert 'NULL_VALIDATION' in m.plan('SEQUENCE_INTELLIGENCE')['steps']
def test_unknown(): assert m.plan('X')['state']=='UNSUPPORTED'
