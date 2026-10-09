import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_v2_advisory_l3.py';s=importlib.util.spec_from_file_location('adv2',P);m=importlib.util.module_from_spec(s);sys.modules['adv2']=m;s.loader.exec_module(m)
def test_sh_conflict(): assert m.advise({'family':'SAN_HE','use_case':'SET_FACING_FROM_WATER'})['state']=='REVIEW_REQUIRED'
def test_sh_no_action(): assert m.advise({'family':'SAN_HE','use_case':'SET_FACING_FROM_WATER'})['actions']==[]
def test_sh_interpretive(): assert m.advise({'family':'SAN_HE','stem':'甲','branch':'亥'})['state']=='INTERPRETIVE_ONLY'
def test_sh_missing(): assert m.advise({'family':'SAN_HE'})['state']=='BLOCKED_MISSING_PROFILE_INPUT'
def test_sh_profile(): assert m.advise({'family':'SAN_HE','stem':'乙','branch':'午'})['result']['profile']=='SIKU_QINGNANG_INTERPRETIVE_L2'
