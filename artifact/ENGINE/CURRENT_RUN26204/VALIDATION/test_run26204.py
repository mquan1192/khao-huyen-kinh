import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SCENARIOS'/'personal_destiny_i2.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.run()['state']=='SCENARIO_COMPLETE'
def test_methods(): assert m.run()['methods']==['ZIWEI','BAZI']
def test_timing_profile(): assert m.run()['timing']['status']=='RESOLVED_WITHIN_MODERN_PROFILE'
def test_bazi_bounded(): assert m.run()['bazi']['state']=='BOUNDED_TRADITIONAL_READING'
def test_no_forecast_claim(): assert not m.run()['guaranteed_outcome']
