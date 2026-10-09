\
from pathlib import Path
import importlib.util,yaml,pytest
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ZIWEI/timely_star_profiles_c26.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_current_profile_zero(): assert m.timely_stars(0,m.CURRENT)['台輔']==6 and m.timely_stars(0,m.CURRENT)['封誥']==2
def test_current_profile_forward(): assert m.timely_stars(3,m.CURRENT)['台輔']==9 and m.timely_stars(3,m.CURRENT)['封誥']==5
def test_prior_doc_not_silently_executable():
    with pytest.raises(ValueError): m.timely_stars(1,'PRIOR_DOC_REVERSE_FROM_YIN')
def test_profile_required():
    with pytest.raises(ValueError): m.resolve_without_profile(1)
def test_jielan_still_blocked(): assert m.historical_jielan_ready() is False
