import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_dag_n1.py';s=importlib.util.spec_from_file_location('d1',P);m=importlib.util.module_from_spec(s);sys.modules['d1']=m;s.loader.exec_module(m)
def test_ready(): assert m.build(['PERSONAL_DESTINY'])['state']=='READY'
def test_firewall(): assert 'GLOBAL:CLAIM_FIREWALL' in m.build(['PERSONAL_DESTINY'])['nodes']
def test_answer(): assert m.build(['PERSONAL_DESTINY'])['nodes'][-1]=='GLOBAL:USER_ANSWER'
def test_no_vote(): assert m.build(['PERSONAL_DESTINY','FENGSHUI'])['majority_vote'] is False
def test_dedup(): assert m.build(['PERSONAL_DESTINY'])['dependency_dedup_required']
