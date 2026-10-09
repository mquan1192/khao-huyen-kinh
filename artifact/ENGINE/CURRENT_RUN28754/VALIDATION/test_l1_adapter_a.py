import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_v2_l1_adapter.py';s=importlib.util.spec_from_file_location('ad_a',P);m=importlib.util.module_from_spec(s);sys.modules['ad_a']=m;s.loader.exec_module(m)
def test_missing_house(): assert m.evaluate()['state'].startswith('BLOCKED')
def test_zone(): assert m.evaluate('乾',[{'zone_type':'MAIN_DOOR','direction':'兌'}])['zones'][0]['assessment']['star']=='生氣'
def test_water(): assert m.evaluate('乾',[],{'convergence':'GREAT','meeting':'BACK','has_divide':True,'has_join':True})['water']['state']=='SOURCE_BACKED_OBSERVATION'
def test_traditional(): assert m.evaluate('乾')['traditional_only']
def test_no_guarantee(): assert m.evaluate('乾')['guaranteed_outcomes'] is False
