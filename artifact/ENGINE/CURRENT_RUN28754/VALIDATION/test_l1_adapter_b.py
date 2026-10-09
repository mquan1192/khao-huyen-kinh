import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_v2_l1_adapter.py';s=importlib.util.spec_from_file_location('ad_b',P);m=importlib.util.module_from_spec(s);sys.modules['ad_b']=m;s.loader.exec_module(m)
def test_missing_direction(): assert m.evaluate('乾',[{'zone_type':'BED'}])['state']=='BLOCKED_MISSING_ZONE_DIRECTION'
def test_multiple_zones(): assert len(m.evaluate('乾',[{'direction':'兌'},{'direction':'艮'}])['zones'])==2
def test_profile(): assert m.evaluate('乾')['profile']=='XIEJI_DA_YOU_NIAN_L1'
def test_direction_result(): assert m.evaluate('坤',[{'direction':'艮'}])['zones'][0]['assessment']['state']=='PROFILE_SPECIFIC_RESULT'
def test_no_generic_claim(): assert 'generic' not in str(m.evaluate('乾')).lower()
