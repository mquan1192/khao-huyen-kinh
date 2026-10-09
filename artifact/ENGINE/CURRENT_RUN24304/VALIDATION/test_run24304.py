import importlib.util,pathlib,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'markov_g2.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_counts(): assert m.transition_counts([1,2,1,2,3])[(1,)][2]==2
def test_distribution(): assert m.next_distribution([1,2,1,2,1],1)[2]==1
def test_unseen(): assert m.next_distribution([1,2,3],2)=={}
def test_motifs(): assert m.motifs([1,2,1,2],2)[(1,2)]==2
def test_bad_order():
 with pytest.raises(ValueError):m.transition_counts([1],0)
