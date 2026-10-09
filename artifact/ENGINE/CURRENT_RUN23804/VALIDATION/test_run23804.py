import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'conflict_f3.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_single(): assert m.combine([{'family':'BAT_TRACH'}])['conflict_review_required'] is False
def test_multi(): assert m.combine([{'family':'A'},{'family':'B'}])['conflict_review_required']
def test_not_normalized(): assert m.combine([])['normalized'] is False
def test_preserve_findings(): assert len(m.combine([{'family':'A'}])['findings'])==1
def test_families(): assert m.combine([{'family':'B'},{'family':'A'}])['families']==['A','B']
