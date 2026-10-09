from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/context_conflict_c36.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing_era(): assert m.route(jurisdiction='X')['status']=='CONTEXT_INCOMPLETE'
def test_profile_conflict(): assert m.route(era='Ming',jurisdiction='X',profile='A',required_profile='B')['status']=='PROFILE_CONFLICT'
def test_calendar_table_block(): assert m.route(era='Nguyen',jurisdiction='HISTORICAL_VIETNAM_CALENDAR',table_ready=False)['status']=='BLOCKED_BY_TABLE'
def test_context_ready(): assert m.route(era='Ming',jurisdiction='X',profile='A',required_profile='A')['status']=='CONTEXT_ROUTE_READY'
def test_no_modern_fallback(): assert m.fallback_to_modern_allowed() is False
