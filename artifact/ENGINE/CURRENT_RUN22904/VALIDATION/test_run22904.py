import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'LIUYAO'/'useful_god_e3.py';s=importlib.util.spec_from_file_location('u',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_parent(): assert m.route('parent')['useful_god']=='父母'
def test_career(): assert m.route('career')['useful_god']=='官鬼'
def test_wealth(): assert m.route('wealth')['useful_god']=='妻財'
def test_medicine(): assert m.route('medicine')['useful_god']=='子孫'
def test_unknown_manual(): assert m.route('crypto')['state']=='REQUIRES_MANUAL_CATEGORY'
