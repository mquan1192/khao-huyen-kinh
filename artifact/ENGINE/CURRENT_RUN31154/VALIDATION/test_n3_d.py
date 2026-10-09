import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_session_n3.py';s=importlib.util.spec_from_file_location('cs4',P);m=importlib.util.module_from_spec(s);sys.modules['cs4']=m;s.loader.exec_module(m)
def p():return {'action_type':'OPEN','date_start':'A','date_end':'B','timezone':'Z'}
def test_conflict():
 r=m.build(['date'],p(),findings=[{'topic':'DATE','stance':'GO'},{'topic':'DATE','stance':'WAIT'}]);assert r['conflict_state']=='CONFLICTS_PRESENT'
def test_no_conflict(): assert m.build(['date'],p(),findings=[{'topic':'DATE','stance':'GO'}])['conflict_state']=='NO_MATERIAL_CONFLICT'
def test_multi():
 q={**p(),'birth_datetime':'X'};assert len(m.build(['date','destiny'],q)['lanes'])==2
def test_audit_trace(): assert m.build(['date'],p(),mode='AUDIT')['trace'] is not None
def test_dag_trace(): assert 'dag' in m.build(['date'],p(),mode='AUDIT')['trace']
