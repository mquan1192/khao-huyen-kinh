import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'random_pattern_i1.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_random_best_above_half(): assert m.apparent_best(1,200)>.5
def test_uncorrected_rejected(): assert m.gate(.9,[.5,.6],False)['state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_corrected_threshold(): assert 'threshold' in m.gate(.9,[.5,.6],True)
def test_deterministic(): assert m.null_trials(1,5)==m.null_trials(1,5)
def test_trials_count(): assert len(m.null_trials(1,7))==7
