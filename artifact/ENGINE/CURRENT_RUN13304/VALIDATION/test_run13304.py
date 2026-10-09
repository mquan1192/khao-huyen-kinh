from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'CURRENT_RUN13304/QIMEN/qimen_boundary_gate_c22.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def test_good(): assert m.validate_output({'status':'EXECUTABLE_NAMED_PROFILE','profile':'QIMEN_FAQIAO_CTEXT_V1','relation':'超','dun':'YANG','ju':1})
def test_bad_ju(): assert not m.validate_output({'status':'EXECUTABLE_NAMED_PROFILE','profile':'QIMEN_FAQIAO_CTEXT_V1','relation':'超','dun':'YANG','ju':0})
def test_cross_profile(): assert not m.cross_profile_allowed('QIMEN_FAQIAO_CTEXT_V1','OTHER')
def test_same_profile(): assert m.cross_profile_allowed('QIMEN_FAQIAO_CTEXT_V1','QIMEN_FAQIAO_CTEXT_V1')
