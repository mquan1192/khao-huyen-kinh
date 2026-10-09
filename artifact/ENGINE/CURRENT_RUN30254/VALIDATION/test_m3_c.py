import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'qualification_v4_m3.py';s=importlib.util.spec_from_file_location('q1',P);m=importlib.util.module_from_spec(s);sys.modules['q1']=m;s.loader.exec_module(m)
def test_nodata(): assert m.qualify(10,.1,True,.8,20,False)['state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_no_skill(): assert 'NO_BASELINE_SKILL' in m.qualify(10,0,True,.8,20,True)['reasons']
def test_multi(): assert 'MULTIPLE_TESTING_GATE_FAIL' in m.qualify(10,.1,False,.8,20,True)['reasons']
def test_stable(): assert 'UNSTABLE_ACROSS_FOLDS' in m.qualify(10,.1,True,.5,20,True)['reasons']
def test_outer(): assert 'INSUFFICIENT_OUTER_FOLDS' in m.qualify(1,.1,True,.8,20,True)['reasons']
