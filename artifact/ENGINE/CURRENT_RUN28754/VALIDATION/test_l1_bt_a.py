import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'bat_trach_transform_l1.py';s=importlib.util.spec_from_file_location('bt_a',P);m=importlib.util.module_from_spec(s);sys.modules['bt_a']=m;s.loader.exec_module(m)
def test_qian_dui(): assert m.relation('乾','兌')['star']=='生氣'
def test_qian_gen(): assert m.relation('乾','艮')['star']=='天醫'
def test_qian_kun(): assert m.relation('乾','坤')['star']=='延年'
def test_self(): assert m.relation('乾','乾')['star']=='伏位'
def test_class(): assert m.relation('乾','離')['class']=='INAUSPICIOUS'
