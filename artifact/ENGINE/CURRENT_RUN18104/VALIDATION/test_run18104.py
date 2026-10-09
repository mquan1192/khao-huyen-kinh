from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/profile_isolation.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_profile_required(): assert m.select('ziwei')['status']=='PROFILE_REQUIRED'
def test_named_profile_selected(): assert m.select('ziwei','P',['P'])['status']=='PROFILE_SELECTED'
def test_unknown_profile_rejected(): assert m.select('ziwei','Q',['P'])['status']=='PROFILE_NOT_AVAILABLE'
def test_cross_profile_merge_blocked():
 a=m.select('ziwei','A',['A']);b=m.select('ziwei','B',['B']);assert m.merge_state(a,b)['status']=='CROSS_PROFILE_MERGE_BLOCKED'
def test_calendar_disabled(): assert m.select('historical_vietnam_calendar')['status']=='MODULE_DISABLED_BLOCKED_BY_TABLE'
