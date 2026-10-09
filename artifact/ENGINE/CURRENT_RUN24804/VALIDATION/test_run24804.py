import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'qualification_g3.py';s=importlib.util.spec_from_file_location('q',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_no_baseline(): assert m.qualify(10,1,1,True,.8)['state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_low_stability(): assert 'UNSTABLE_ACROSS_FOLDS' in m.qualify(10,2,1,True,.5)['reasons']
def test_oos_candidate(): assert m.qualify(10,2,1,True,.8)['state']=='OUT_OF_SAMPLE_SIGNAL_CANDIDATE'
def test_prospective(): assert m.qualify(10,2,1,True,.8,10)['state']=='PROSPECTIVE_SIGNAL_CANDIDATE'
def test_no_probability_claim(): assert m.qualify(10,2,1,True,.8)['probability_claim'] is False
