import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_profile_conflict_l2.py';s=importlib.util.spec_from_file_location('cf1',P);m=importlib.util.module_from_spec(s);sys.modules['cf1']=m;s.loader.exec_module(m)
def test_sanhe_conflict(): assert m.assess('SAN_HE','SET_FACING_FROM_WATER')['state']=='PROFILE_CONFLICT_REVIEW_REQUIRED'
def test_no_auto(): assert not m.assess('SAN_HE','SET_FACING_FROM_WATER')['auto_execute']
def test_xk_semantic(): assert m.assess('XUAN_KONG','ANY')['state']=='SEMANTIC_ONLY'
def test_xk_no_auto(): assert not m.assess('XUAN_KONG','ANY')['auto_execute']
def test_other(): assert m.assess('BAT_TRACH','ZONE')['state']=='NO_KNOWN_CONFLICT_FOR_REQUEST'
