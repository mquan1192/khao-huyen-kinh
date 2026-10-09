import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'multi_goal_router_n1.py';s=importlib.util.spec_from_file_location('r2',P);m=importlib.util.module_from_spec(s);sys.modules['r2']=m;s.loader.exec_module(m)
def test_ready_date(): assert m.route(['date'],{'action_type':'OPEN','date_start':'A','date_end':'B','timezone':'Z'})['state']=='READY'
def test_fields_union():
 f=m.minimal_fields(['destiny','date']);assert 'birth_datetime' in f and 'action_type' in f
def test_seq(): assert 'rows' in m.minimal_fields(['sequence'])
def test_fs(): assert set(m.minimal_fields(['feng_shui']))=={'facing_bearing','sitting_bearing'}
def test_timing_alias(): assert m.normalize(['timing'])==['TIMING_STRATEGY']
