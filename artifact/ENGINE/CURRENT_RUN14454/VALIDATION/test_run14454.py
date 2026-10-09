\
from pathlib import Path
import importlib.util,yaml,pytest,math
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QIZHENG/ziqi_profiles_c26.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def reg():return yaml.safe_load((R/'REGISTRIES/C26_QIZHENG_ZIQI_PROFILES_V1.yaml').read_text(encoding='utf-8'))
def test_29_days_one_degree(): assert math.isclose(m.relative_displacement_deg(29,'ZHANGGUO_29_DAY_PER_DEGREE'),1.0)
def test_cycle_modulo_only_relative(): assert math.isclose(m.relative_displacement_deg(29*361,'ZHANGGUO_29_DAY_PER_DEGREE'),1.0)
def test_tushubian_absolute_blocked(): assert m.absolute_position(profile='TUSHUBIAN_MING',historical_date='x')['state']=='BLOCKED_BY_EPOCH_CALENDAR_PROFILE'
def test_profile_conflict_preserved(): assert 'PRESERVED' in reg()['profile_conflict']
def test_generic_prohibited():
    with pytest.raises(ValueError): m.generic_ziqi('2026-01-01')
