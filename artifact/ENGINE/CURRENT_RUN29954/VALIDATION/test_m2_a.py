import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'set_calibration_m2.py';s=importlib.util.spec_from_file_location('ca',P);m=importlib.util.module_from_spec(s);sys.modules['ca']=m;s.loader.exec_module(m)
def test_brier_zero(): assert m.event_membership_brier({1:1,2:0},{1},{1,2})==0
def test_expected(): assert m.expected_set_size({1:.2,2:.3})==.5
def test_rescale_sum(): assert round(sum(m.rescale_to_expected_k({1:1,2:1,3:1},2).values()),6)==2
def test_nonnegative(): assert min(m.rescale_to_expected_k({1:-1,2:2},1).values())>=0
def test_cap(): assert max(m.rescale_to_expected_k({1:100,2:1,3:1},2).values())<=1
