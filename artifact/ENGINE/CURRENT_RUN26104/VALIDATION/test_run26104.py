import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SCENARIOS'/'wedding_date_i2.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.run()['state']=='SCENARIO_COMPLETE'
def test_lane(): assert m.run()['lane']=='AUSPICIOUS_DATE'
def test_count(): assert m.run()['result']['evaluated_count']==10
def test_no_guarantee(): assert m.run()['guaranteed_outcome'] is False
def test_modern_only(): assert m.run()['historical_calendar_used'] is False
