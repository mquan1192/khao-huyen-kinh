import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'candidate_generation_g2.py';s=importlib.util.spec_from_file_location('g',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_deterministic(): assert m.weighted_sample_without_replacement({1:1,2:2,3:3},2,7)==m.weighted_sample_without_replacement({1:1,2:2,3:3},2,7)
def test_unique(): assert len(set(m.weighted_sample_without_replacement({1:1,2:1,3:1},3,1)))==3
def test_generate(): assert len(m.generate({i:1 for i in range(1,10)},3,4,1))==4
def test_jaccard(): assert m.jaccard((1,2),(2,3))==1/3
def test_diverse(): assert len(m.diversify([(1,2,3),(1,2,4),(5,6,7)],.49))==2
