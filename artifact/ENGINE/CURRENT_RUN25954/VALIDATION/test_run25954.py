import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'dependency_conflict_i1.py';s=importlib.util.spec_from_file_location('d',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_dup(): assert m.vote_attempt([{'roots':['A']},{'roots':['A']}])['state']=='FAIL_CLOSED_DEPENDENT_VOTE'
def test_independent(): assert m.vote_attempt([{'roots':['A']},{'roots':['B']}])['state']=='INDEPENDENT_OUTPUTS'
def test_no_majority(): assert m.vote_attempt([])['majority_score'] is None
def test_conflict(): assert m.contradiction({'profile':'A','finding':'X'},{'profile':'B','finding':'Y'})['state']=='PROFILE_SPLIT_REQUIRED'
def test_same(): assert m.contradiction({'profile':'A','finding':'X'},{'profile':'A','finding':'X'})['resolved']
