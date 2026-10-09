import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SCENARIOS'/'fengshui_home_i2.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.run()['state']=='SCENARIO_COMPLETE'
def test_advisory(): assert m.run()['advisory']['state']=='BOUNDED_FENGSHUI_ADVISORY'
def test_traditional(): assert m.run()['traditional_only']
def test_no_guarantee(): assert not m.run()['guaranteed_outcome']
def test_missing_orientation(): assert m.run({'zones':[{'zone_type':'BED','bearing':90}]})['state']=='BLOCKED_INPUT'
