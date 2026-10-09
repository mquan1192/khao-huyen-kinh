import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'cooccurrence_g2.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);G=m.graph([[1,2],[1,2],[1,3]])
def test_nodes(): assert G['nodes'][1]==3
def test_edges(): assert G['edges'][(1,2)]==2
def test_neighbors(): assert G and m.neighbors(G,1)[0][0]==2
def test_lift(): assert m.pair_lift(G,1,2,3)>0
def test_missing_lift(): assert m.pair_lift(G,2,3,3)==0
