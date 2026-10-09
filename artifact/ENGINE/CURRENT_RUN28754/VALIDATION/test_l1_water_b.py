import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'luantou_water_observation_l1.py';s=importlib.util.spec_from_file_location('wt_b',P);m=importlib.util.module_from_spec(s);sys.modules['wt_b']=m;s.loader.exec_module(m)
def test_no_divide(): assert m.classify('SMALL','FRONT',False,True)['state']=='OBSERVATION_INCOMPLETE_FORM'
def test_no_join(): assert m.classify('SMALL','FRONT',True,False)['state']=='OBSERVATION_INCOMPLETE_FORM'
def test_unknown_conv(): assert m.classify('X','FRONT',True,True)['state']=='REVIEW_REQUIRED'
def test_unknown_meet(): assert m.classify('SMALL','X',True,True)['state']=='REVIEW_REQUIRED'
def test_profile(): assert m.classify('SMALL','FRONT',True,True)['profile']=='RUDIYAN_WATER_L1'
