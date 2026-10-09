import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'calibration_g3.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_brier_perfect(): assert m.brier([0,1],[0,1])==0
def test_brier_none(): assert m.brier([],[]) is None
def test_bins(): assert sum(x['n'] for x in m.calibration_bins([.1,.9],[0,1],2))==2
def test_stability(): assert m.fold_stability([1,-1,2,3])==.75
def test_empty_stability(): assert m.fold_stability([])==0
