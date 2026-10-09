import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'metrics_m1.py';s=importlib.util.spec_from_file_location('m1',P);m=importlib.util.module_from_spec(s);sys.modules['m1']=m;s.loader.exec_module(m)
def test_mae(): assert m.mae([1,2],[1,4])==1
def test_rmse(): assert round(m.rmse([1,2],[1,4]),6)==round(2**0.5,6)
def test_brier(): assert m.brier_binary([1,0],[1,0])==0
def test_logloss(): assert m.logloss_binary([1,0],[.9,.1])>0
def test_skill(): assert m.skill(.8,1)['beats_baseline']
