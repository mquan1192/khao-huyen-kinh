from pathlib import Path
import importlib.util,math
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QIZHENG/ziqi_relative_c34.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_29_days_one_degree(): assert math.isclose(m.relative_degrees(29)['degrees'],1.0)
def test_58_days_two_degrees(): assert math.isclose(m.relative_degrees(58)['degrees'],2.0)
def test_tushubian_not_degree_exec(): assert m.relative_degrees(29,'TUSHUBIAN_28Y_CYCLE')['status'].startswith('PROFILE_NOT')
def test_cycles_preserved_distinct(): assert m.cycle_years('XINGYAO_29D_PER_DEGREE')==29 and m.cycle_years('TUSHUBIAN_28Y_CYCLE')==28
def test_no_astronomical_identity(): assert m.astronomical_identity_claimed() is False
