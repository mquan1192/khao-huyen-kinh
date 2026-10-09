import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'luantou_water_observation_l1.py';s=importlib.util.spec_from_file_location('wt_a',P);m=importlib.util.module_from_spec(s);sys.modules['wt_a']=m;s.loader.exec_module(m)
def test_small(): assert m.classify('SMALL','FRONT',True,True)['convergence']=='小分合'
def test_secondary(): assert m.classify('SECONDARY','SIDE',True,True)['convergence']=='次分合'
def test_great(): assert m.classify('GREAT','BACK',True,True)['convergence']=='大分合'
def test_rank(): assert m.classify('GREAT','BACK',True,True)['meeting_rank_in_witness']==3
def test_no_guarantee(): assert not m.classify('GREAT','BACK',True,True)['guaranteed_outcome']
