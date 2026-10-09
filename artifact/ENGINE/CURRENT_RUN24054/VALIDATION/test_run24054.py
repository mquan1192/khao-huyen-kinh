import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'unordered_diagnostics_g1.py';s=importlib.util.spec_from_file_location('u',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
R=[[1,2,3],[1,3,4],[2,3,5]]
def test_freq(): assert m.frequencies(R)[3]==3
def test_pair(): assert m.pair_frequencies(R)[(1,3)]==2
def test_gap(): assert sum(m.gap_distribution(R).values())==6
def test_entropy_nonnegative(): assert m.membership_entropy(R)>=0
def test_empty_entropy(): assert m.membership_entropy([])==0
