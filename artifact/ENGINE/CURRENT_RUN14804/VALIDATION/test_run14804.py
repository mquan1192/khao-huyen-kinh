from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'COMPOSITION/double_vote_guard_c27.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_same_witness_duplicate(): assert len(m.dependent_pairs([{'id':'a','witness':'W'},{'id':'b','witness':'W'}]))==1
def test_independent_no_pair(): assert not m.dependent_pairs([{'id':'a','witness':'W1'},{'id':'b','witness':'W2'}])
def test_effective_votes_collapses(): assert m.effective_votes([{'id':'a','work':'W'},{'id':'b','work':'W'},{'id':'c','work':'X'}])==2
def test_transitive_collapse(): assert m.effective_votes([{'id':'a','work':'W','profile':'P1'},{'id':'b','work':'W','profile':'P2'},{'id':'c','profile':'P2'}])==1
def test_no_weight_boost(): assert yaml.safe_load((R/'REGISTRIES/C27_DOUBLE_VOTE_GUARD_V1.yaml').read_text())['weight_boost_from_duplicate_count']=='FORBIDDEN'
