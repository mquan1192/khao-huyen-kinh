from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/conversion_gate_c32.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C32_CONVERSION_GATE_V1.yaml').read_text())
def test_missing_table_blocks(): assert m.convert({'year':1849,'month':1},{'full_year_ready':False})['state']=='BLOCKED_BY_TABLE'
def test_wrong_year_blocks(): assert m.convert({'year':1849,'month':1},{'full_year_ready':True,'year':1850,'months':{1:'x'}})['state']=='BLOCKED_YEAR_NOT_LOADED'
def test_loaded_month_profile_specific(): assert m.convert({'year':1849,'month':1},{'full_year_ready':True,'year':1849,'months':{1:'x'}})['result']=='x'
def test_leap_requires_verified_structure(): assert not m.leap_allowed({'full_year_ready':True,'leap_structure_verified':False})
def test_no_extrapolation(): assert not m.extrapolate_missing_year() and d()['full_year_ready']==0
