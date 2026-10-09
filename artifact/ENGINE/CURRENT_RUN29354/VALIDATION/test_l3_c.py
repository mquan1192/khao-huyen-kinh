import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_v2_advisory_l3.py';s=importlib.util.spec_from_file_location('adv3',P);m=importlib.util.module_from_spec(s);sys.modules['adv3']=m;s.loader.exec_module(m)
def test_xk_block(): assert m.advise({'family':'XUAN_KONG'})['state']=='BLOCKED_BY_EPOCH_PROFILE'
def test_xk_semantic(): assert m.advise({'family':'XUAN_KONG','period':8})['state']=='SEMANTIC_ONLY'
def test_fs_semantic(): assert m.advise({'family':'FLYING_STAR','period':9})['state']=='SEMANTIC_ONLY'
def test_xk_no_actions(): assert m.advise({'family':'XUAN_KONG','period':1})['actions']==[]
def test_period(): assert m.advise({'family':'XUAN_KONG','period':4})['result']['yuan']=='MIDDLE'
