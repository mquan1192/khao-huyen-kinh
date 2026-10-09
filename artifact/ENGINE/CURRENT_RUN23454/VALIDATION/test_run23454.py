import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'orientation_f2.py';s=importlib.util.spec_from_file_location('o',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_norm(): assert m.normalize(370)==10
def test_opposite(): assert m.opposite(10)==190
def test_axis_ok(): assert m.check_axis(10,190)['state']=='AXIS_OK'
def test_axis_tolerance(): assert m.check_axis(10,200,12)['state']=='AXIS_OK'
def test_axis_bad(): assert m.check_axis(10,240)['state']=='AXIS_INCONSISTENT'
