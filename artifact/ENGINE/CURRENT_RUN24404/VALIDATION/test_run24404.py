import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'spectral_g2.py';s=importlib.util.spec_from_file_location('p',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_short(): assert m.periodogram([1,2,3])==[]
def test_cycle(): assert abs(m.top_cycle([1,0,1,0,1,0,1,0])['candidate']['period']-2)<1e-9
def test_candidate_label(): assert m.top_cycle([1,0,1,0])['state']=='CYCLE_CANDIDATE'
def test_descriptive(): assert m.top_cycle([1,0,1,0])['claim']=='DESCRIPTIVE_ONLY'
def test_power_nonnegative(): assert all(x['power']>=0 for x in m.periodogram([1,2,3,4,5,6]))
