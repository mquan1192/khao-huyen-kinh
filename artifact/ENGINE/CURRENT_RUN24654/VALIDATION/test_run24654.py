import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'multiple_testing_g3.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_small_reject(): assert m.holm([.001,.2])['reject'][0]
def test_large_not(): assert not m.holm([.1,.2])['reject'][0]
def test_method(): assert m.holm([.1])['method']=='HOLM_BONFERRONI'
def test_gate(): assert m.min_corrected_gate([.001,.5])
def test_empty(): assert m.holm([])['reject']==[]
