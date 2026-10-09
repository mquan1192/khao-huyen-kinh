import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'dependency_fusion_h2.py';s=importlib.util.spec_from_file_location('d',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_independent_kept(): assert len(m.fuse([{'dependency_roots':['A']},{'dependency_roots':['B']}])['accepted'])==2
def test_duplicate_removed(): assert len(m.fuse([{'dependency_roots':['A']},{'dependency_roots':['A']}])['duplicates'])==1
def test_no_majority(): assert m.fuse([])['majority_vote'] is False
def test_no_vote_count(): assert m.fuse([])['vote_count'] is None
def test_root_subset_dup(): assert len(m.fuse([{'dependency_roots':['A','B']},{'dependency_roots':['A']}])['duplicates'])==1
