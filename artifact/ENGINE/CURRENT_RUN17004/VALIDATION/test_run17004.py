from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QIZHENG/ziqi_absolute_gate_c34.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_empty_blocks(): assert m.qualify_absolute({})['absolute_operator'] is False
def test_epoch_alone_blocks(): assert m.qualify_absolute({'epoch_date':'x'})['status']=='BLOCKED_BY_EPOCH_CALENDAR_PROFILE'
def test_all_fields_but_unverified_calendar_blocks():
 c={k:'x' for k in m.REQUIRED}; c['calendar_profile_status']='BLOCKED'; assert m.qualify_absolute(c)['status']=='BLOCKED_BY_CALENDAR_PROFILE'
def test_all_verified_eligible():
 c={k:'x' for k in m.REQUIRED}; c['calendar_profile_status']='EXECUTABLE_VERIFIED'; assert m.qualify_absolute(c)['absolute_operator'] is True
def test_current_state_blocked(): assert m.current_state()=='BLOCKED_BY_EPOCH_CALENDAR_PROFILE'
