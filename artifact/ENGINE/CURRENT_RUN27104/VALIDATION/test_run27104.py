import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'personal_time_compat_j2.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_tianbi_dichong(): assert m.relation('甲子','甲午')['relation']=='天比地衝'
def test_tianke_dichong(): assert m.relation('甲子','庚午')['relation']=='天剋地衝'
def test_liuhe(): assert m.relation('甲子','乙丑')['relation']=='六合'
def test_trine(): assert m.relation('甲子','丙申')['relation']=='三合'
def test_severity_order():
 x=m.evaluate('甲子',{'year':'庚午','hour':'甲午'}); assert x['components'][0]['traditional_severity_order']>x['components'][1]['traditional_severity_order']
