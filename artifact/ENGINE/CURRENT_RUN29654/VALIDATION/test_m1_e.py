import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'sequence_v4_m1.py';s=importlib.util.spec_from_file_location('o1',P);m=importlib.util.module_from_spec(s);sys.modules['o1']=m;s.loader.exec_module(m)
def test_type(): assert m.plan('SCALAR_TIME_SERIES',60,['AR1'])['state']=='READY'
def test_set(): assert m.plan('UNORDERED_NUMBER_SET',60,['FREQ'])['state']=='READY'
def test_bad(): assert m.plan('IMAGE',60,['X'])['state'].startswith('BLOCKED')
def test_no_claim(): assert m.plan('SCALAR_TIME_SERIES',60,['AR1'])['predictive_claim'] is False
def test_policy(): assert 'INNER_ONLY' in m.plan('SCALAR_TIME_SERIES',60,['AR1'])['leakage_policy']
