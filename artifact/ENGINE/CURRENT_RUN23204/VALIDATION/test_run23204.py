import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'compass_sector_f1.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_north(): assert m.trigram_for_bearing(0)=='坎'
def test_east(): assert m.trigram_for_bearing(90)=='震'
def test_south(): assert m.trigram_for_bearing(180)=='離'
def test_west(): assert m.trigram_for_bearing(270)=='兌'
def test_wrap(): assert m.trigram_for_bearing(359)=='坎'
