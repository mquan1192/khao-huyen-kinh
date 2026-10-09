import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'BAZI'/'tongguan_e2.py';s=importlib.util.spec_from_file_location('tg2',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_wood_earth(): assert m.mediator('WOOD','EARTH')['mediator']=='FIRE'
def test_fire_metal(): assert m.mediator('FIRE','METAL')['mediator']=='EARTH'
def test_earth_water(): assert m.mediator('EARTH','WATER')['mediator']=='METAL'
def test_metal_wood_blocked(): assert m.mediator('METAL','WOOD')['state']=='BLOCKED_SOURCE_VARIANT'
def test_unsupported(): assert m.mediator('WOOD','WATER')['state']=='UNSUPPORTED_PAIR'
