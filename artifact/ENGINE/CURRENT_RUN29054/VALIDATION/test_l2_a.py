import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'sanhe_qingnang_profile_l2.py';s=importlib.util.spec_from_file_location('sh1',P);m=importlib.util.module_from_spec(s);sys.modules['sh1']=m;s.loader.exec_module(m)
def test_wood(): assert m.branch_group('亥')=='WOOD'
def test_fire(): assert m.branch_group('午')=='FIRE'
def test_metal(): assert m.branch_group('酉')=='METAL'
def test_water(): assert m.branch_group('子')=='WATER'
def test_groups_cover12(): assert len(set(sum((list(v) for v in m.TRINES.values()),[])))==12
