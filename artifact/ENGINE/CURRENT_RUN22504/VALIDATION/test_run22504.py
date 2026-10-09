import importlib.util, pathlib
P=pathlib.Path(__file__).parents[1]/'BAZI'/'ten_gods_e2.py'; s=importlib.util.spec_from_file_location('tg',P); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
def test_jia_self_and_peer(): assert m.ten_god('甲','甲')=='比肩' and m.ten_god('甲','乙')=='劫財'
def test_jia_outputs(): assert m.ten_god('甲','丙')=='食神' and m.ten_god('甲','丁')=='傷官'
def test_jia_wealth(): assert m.ten_god('甲','戊')=='偏財' and m.ten_god('甲','己')=='正財'
def test_jia_officer_and_seal(): assert m.ten_god('甲','庚')=='七殺' and m.ten_god('甲','辛')=='正官' and m.ten_god('甲','壬')=='偏印' and m.ten_god('甲','癸')=='正印'
def test_unknown_fails_closed():
 import pytest
 with pytest.raises(ValueError): m.ten_god('甲','X')
