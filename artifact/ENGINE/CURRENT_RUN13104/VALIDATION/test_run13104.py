from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',ROOT/'CURRENT_RUN13104/DLR/special_path_c21_v3.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def test_direct_ke_precedence(): assert m.route(direct_ke=True)['path']=='DIRECT_KE'
def test_shehai_profile_gate(): assert m.route(multi_ke=True)['status']=='PROFILE_REQUIRED'
def test_bieze_eligibility_negative(): assert m.route(bieze=True,no_ke=True,eligibility=False)['status']=='BLOCKED_ELIGIBILITY'
def test_fuyin_profile_gate(): assert m.route(plate_state='FUYIN')['status']=='PROFILE_REQUIRED'
def test_no_jingyou_retrojection(): assert m.jingyou_may_use_later_depth_count() is False
