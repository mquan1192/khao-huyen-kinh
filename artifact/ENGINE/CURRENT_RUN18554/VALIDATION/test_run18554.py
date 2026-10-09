from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/module_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_calendar_disabled(): assert m.matrix()['historical_vietnam_calendar'][1] is False
def test_enabled_modules_explicit(): assert all(isinstance(x[1],bool) for x in m.matrix().values())
def test_no_enabled_p1(): assert m.enabled_p1_count()==0
def test_no_undocumented_path(): assert m.undocumented_enabled_path_count()==0
def test_ready(): assert m.qualify()['status']=='C39_MODULE_QUALIFICATION_READY'
