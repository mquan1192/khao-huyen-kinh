import importlib.util,pathlib,pytest
P=pathlib.Path(__file__).parents[1]/'BAZI'/'strength_profile_e2.py';s=importlib.util.spec_from_file_location('sp',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_strong(): assert m.assess_strength('STRONG')['traditional_tendency']=='宜洩宜傷'
def test_weak(): assert m.assess_strength('WEAK')['traditional_tendency']=='喜幫喜助'
def test_extreme_strong_review(): assert m.assess_strength('EXTREME_STRONG')['review_required']
def test_unresolved_review(): assert m.assess_strength('UNRESOLVED')['review_required']
def test_invalid():
 with pytest.raises(ValueError): m.assess_strength('VERY_STRONG')
