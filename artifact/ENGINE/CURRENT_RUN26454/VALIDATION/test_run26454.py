import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'capability_matrix_i3.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ready(): assert m.matrix()['state']=='CAPABILITY_TRUTH_READY'
def test_date(): assert m.matrix()['capabilities']['AUSPICIOUS_DATE']['state']=='PROFILE_SPECIFIC_END_TO_END'
def test_sequence_not_empirical(): assert not m.matrix()['capabilities']['SEQUENCE_INTELLIGENCE']['empirical']
def test_calendar_blocked(): assert m.matrix()['blocked']['HISTORICAL_VN_CALENDAR']=='BLOCKED_BY_TABLE'
def test_not_all_full(): assert not m.matrix()['all_full']
