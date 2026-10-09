import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'serial_diagnostics_g1.py';s=importlib.util.spec_from_file_location('s',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_cycle_autocorr(): assert m.autocorr([1,2,1,2,1,2],2)>0
def test_constant_zero(): assert m.autocorr([3,3,3],1)==0
def test_runs(): assert m.runs_above_median([1,3,1,3])['runs']>=2
def test_pairs(): assert m.lag_pairs([1,2,3],1)==[(1,2),(2,3)]
def test_short(): assert m.autocorr([1],1)==0
