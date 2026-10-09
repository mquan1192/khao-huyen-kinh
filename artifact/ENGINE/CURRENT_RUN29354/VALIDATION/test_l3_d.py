import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_v2_advisory_l3.py';s=importlib.util.spec_from_file_location('adv4',P);m=importlib.util.module_from_spec(s);sys.modules['adv4']=m;s.loader.exec_module(m)
def test_luantou_obs(): assert m.advise({'family':'LUAN_TOU','water_observation':{'convergence':'GREAT','meeting':'BACK','has_divide':True,'has_join':True}})['state']=='OBSERVATION_ONLY'
def test_luantou_verify(): assert m.advise({'family':'LUAN_TOU','water_observation':{'convergence':'GREAT','meeting':'BACK','has_divide':True,'has_join':True}})['actions'][0]['type']=='FIELD_VERIFY_GEOMETRY'
def test_luantou_no_water(): assert m.advise({'family':'LUAN_TOU'})['actions']==[]
def test_unsupported(): assert m.advise({'family':'GENERIC'})['state']=='BLOCKED_UNSUPPORTED_FAMILY'
def test_no_generic_action(): assert m.advise({'family':'GENERIC'})['actions']==[]
