import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'LIUYAO'/'six_kin_e3.py';s=importlib.util.spec_from_file_location('k',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_qian_metal_peer(): assert m.kin('METAL','METAL')=='兄弟'
def test_qian_earth_parent(): assert m.kin('METAL','EARTH')=='父母'
def test_qian_water_child(): assert m.kin('METAL','WATER')=='子孫'
def test_qian_fire_ghost(): assert m.kin('METAL','FIRE')=='官鬼'
def test_qian_wood_wealth(): assert m.kin('METAL','WOOD')=='妻財'
