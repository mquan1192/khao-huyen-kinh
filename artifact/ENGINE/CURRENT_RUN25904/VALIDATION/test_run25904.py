import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'input_boundary_i1.py';s=importlib.util.spec_from_file_location('i',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_geom(): assert m.geometry({})['state'].startswith('FAIL_CLOSED')
def test_geom_ok(): assert m.geometry({'sitting_bearing':0,'facing_bearing':180})['state']=='OK'
def test_timezone(): assert m.date_boundary('2027-01-01T12:00','',None)['state']=='FAIL_CLOSED_TIMEZONE'
def test_zi_boundary(): assert m.date_boundary('2027-01-01T23:10','Asia/Ho_Chi_Minh',None)['state']=='FAIL_CLOSED_DAY_BOUNDARY_AMBIGUITY'
def test_history(): assert m.historical_calendar('HISTORICAL_VN',False)['state'].endswith('BLOCKED_BY_TABLE')
