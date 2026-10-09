import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_advisor_f3.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_no_diag(): assert m.build(None,[])['state'].startswith('BLOCKED')
def test_bounded(): assert m.build({'x':1},[])['state']=='BOUNDED_FENGSHUI_ADVISORY'
def test_traditional_only(): assert m.build({'x':1},[])['traditional_only']
def test_no_guarantee(): assert m.build({'x':1},[])['guaranteed_outcomes'] is False
def test_unsupported_preserved(): assert 'SAN_HE' in m.build({'x':1},[])['unsupported_families']
