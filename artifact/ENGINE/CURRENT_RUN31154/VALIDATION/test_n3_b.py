import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_session_n3.py';s=importlib.util.spec_from_file_location('cs2',P);m=importlib.util.module_from_spec(s);sys.modules['cs2']=m;s.loader.exec_module(m)
def test_missing(): assert m.build(['date'],{})['state']=='MISSING_INPUT'
def test_missing_fields(): assert 'AUSPICIOUS_DATE' in m.build(['date'],{})['missing_by_lane']
def test_action():
 p={'action_type':'OPEN','date_start':'A','date_end':'B','timezone':'Z'};r=m.build(['date'],p,actions=[{'action':'WAIT','evidence_class':'PRACTICAL_CONSTRAINT'}]);assert r['actions'][0]['action']=='WAIT'
def test_block_action():
 p={'action_type':'OPEN','date_start':'A','date_end':'B','timezone':'Z'};r=m.build(['date'],p,actions=[{'action':'MAGIC','evidence_class':'MAGIC'}]);assert len(r['blocked_actions'])==1
def test_mode():
 p={'action_type':'OPEN','date_start':'A','date_end':'B','timezone':'Z'};assert m.build(['date'],p,mode='AUDIT')['mode']=='AUDIT'
