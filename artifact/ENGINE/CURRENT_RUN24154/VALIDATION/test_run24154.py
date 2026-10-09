import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'change_point_g1.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_short(): assert m.best_mean_shift([1,2])['state']=='INSUFFICIENT_DATA'
def test_shift(): assert m.best_mean_shift([1,1,1,10,10,10])['index']==3
def test_candidate_only(): assert m.best_mean_shift([1,1,1,2,2,2])['state']=='CANDIDATE_ONLY'
def test_label_shift(): assert m.regime_label([1,1,1,10,10,10],5)=='POSSIBLE_SHIFT'
def test_no_strong(): assert m.regime_label([1,1,1,1,1,1],1)=='NO_STRONG_SHIFT'
