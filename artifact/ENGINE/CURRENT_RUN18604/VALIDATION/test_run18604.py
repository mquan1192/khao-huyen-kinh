from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2];s=importlib.util.spec_from_file_location('m',R/'RELEASE_RUNTIME/public_api.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_start_docs_exist(): assert (R/'START_HERE.md').is_file() and (R/'RELEASE/BOOT_GUIDE.md').is_file()
def test_health_not_predictive(): assert m.health()['predictive_claim'] is False
def test_calendar_disabled(): assert m.route('historical_vietnam_calendar')['status']=='DISABLED_BLOCKED_BY_TABLE'
def test_profile_required(): assert m.route('ziwei')['status']=='PROFILE_REQUIRED'
def test_profile_route_ready(): assert m.route('ziwei','P')['status']=='RELEASE_ROUTE_READY'
