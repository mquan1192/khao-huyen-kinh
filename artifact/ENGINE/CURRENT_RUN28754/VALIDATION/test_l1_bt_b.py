import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'bat_trach_transform_l1.py';s=importlib.util.spec_from_file_location('bt_b',P);m=importlib.util.module_from_spec(s);sys.modules['bt_b']=m;s.loader.exec_module(m)
def test_kun_gen(): assert m.relation('坤','艮')['star']=='生氣'
def test_kan_xun(): assert m.relation('坎','巽')['star']=='生氣'
def test_li_zhen(): assert m.relation('離','震')['star']=='生氣'
def test_bad_input():
 import pytest
 with pytest.raises(ValueError): m.relation('X','乾')
def test_profile(): assert m.relation('乾','兌')['profile']=='XIEJI_DA_YOU_NIAN_L1'
