import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'set_metrics_m2.py';s=importlib.util.spec_from_file_location('sm',P);m=importlib.util.module_from_spec(s);sys.modules['sm']=m;s.loader.exec_module(m)
def test_hits(): assert m.set_metrics((1,2),(2,3))['hits']==1
def test_precision(): assert m.set_metrics((1,2),(2,3))['precision']==.5
def test_jaccard(): assert round(m.set_metrics((1,2),(2,3))['jaccard'],6)==round(1/3,6)
def test_diverse(): assert m.diversity([(1,2),(3,4)])==1
def test_single(): assert m.diversity([(1,2)])==1
