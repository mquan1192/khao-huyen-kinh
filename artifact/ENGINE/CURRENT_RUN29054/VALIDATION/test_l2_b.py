import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'sanhe_qingnang_profile_l2.py';s=importlib.util.spec_from_file_location('sh2',P);m=importlib.util.module_from_spec(s);sys.modules['sh2']=m;s.loader.exec_module(m)
def test_yang_left(): assert m.route('甲','亥')['rotation']=='LEFT'
def test_yin_right(): assert m.route('乙','午')['rotation']=='RIGHT'
def test_no_identity(): assert m.route('丙','寅')['historical_identity_claim'] is False
def test_unsupported_stem(): assert m.route('戊','辰')['state']=='BLOCKED_UNSUPPORTED_STEM'
def test_named_profile(): assert m.route('壬','子')['profile']=='SIKU_QINGNANG_INTERPRETIVE_L2'
