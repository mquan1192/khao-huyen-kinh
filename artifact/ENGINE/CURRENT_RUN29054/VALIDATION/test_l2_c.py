import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'xuan_kong_semantic_l2.py';s=importlib.util.spec_from_file_location('xk1',P);m=importlib.util.module_from_spec(s);sys.modules['xk1']=m;s.loader.exec_module(m)
def test_upper(): assert m.period_semantic(2)['yuan']=='UPPER'
def test_middle(): assert m.period_semantic(5)['yuan']=='MIDDLE'
def test_lower(): assert m.period_semantic(8)['yuan']=='LOWER'
def test_gua(): assert m.period_semantic(9)['gua']=='離'
def test_semantic_only(): assert m.period_semantic(1)['state']=='SEMANTIC_ONLY'
