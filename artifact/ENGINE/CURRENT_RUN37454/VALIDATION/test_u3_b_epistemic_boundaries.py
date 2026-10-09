from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
s=importlib.util.spec_from_file_location('u3b',R/'CURRENT_RUN37454/QUALIFICATION/grand_qualification_viii.py');M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
CAP=yaml.safe_load((R/'CURRENT_RUN37454/REGISTRIES/CAPABILITY_MATRIX_V24_RUN37454.yaml').read_text())
def h(): return M.capability_honesty()
def test_01_bounded_exec_true(): assert h()['bounded_operator_execution'] is True
def test_02_universal_advisory_false(): assert h()['universal_advisory'] is False
def test_03_empirical_false(): assert h()['empirical_validation'] is False
def test_04_probability_false(): assert h()['probability_claim'] is False
def test_05_release_false(): assert h()['release'] is False
def test_06_canonical_false(): assert h()['canonical_promotion'] is False
def test_07_sanhe_full_blocked(): assert CAP['capabilities']['san_he_full_advisory']['usable'] is False
def test_08_xk_router_blocked(): assert CAP['capabilities']['xuan_kong_year_router']['usable'] is False
def test_09_hour_full_blocked(): assert CAP['capabilities']['trach_nhat_full_60_day_table']['usable'] is False
def test_10_empirical_forecast_blocked(): assert CAP['capabilities']['canonical_empirical_forecast']['usable'] is False
