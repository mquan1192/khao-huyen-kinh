import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'bat_trach_f1.py';s=importlib.util.spec_from_file_location('b',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_qian_dui_shengqi(): assert m.sector('乾','兌')['star']=='生氣'
def test_qian_gen_tianyi(): assert m.sector('乾','艮')['star']=='天醫'
def test_qian_kun_yannian(): assert m.sector('乾','坤')['star']=='延年'
def test_qian_li_jueming(): assert m.sector('乾','離')['star']=='絕命'
def test_self_fuwei(): assert m.sector('坎','坎')['star']=='伏位'
