import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_session_n3.py';s=importlib.util.spec_from_file_location('cs1',P);m=importlib.util.module_from_spec(s);sys.modules['cs1']=m;s.loader.exec_module(m)
def p():return {'action_type':'OPEN','date_start':'A','date_end':'B','timezone':'Z'}
def test_ready(): assert m.build(['date'],p())['state']=='CONSULTATION_READY'
def test_lane(): assert m.build(['date'],p())['lanes']==['AUSPICIOUS_DATE']
def test_concise(): assert m.build(['date'],p())['trace'] is None
def test_no_vote(): assert m.build(['date'],p())['majority_vote'] is False
def test_no_guarantee(): assert m.build(['date'],p())['guaranteed_outcomes'] is False
