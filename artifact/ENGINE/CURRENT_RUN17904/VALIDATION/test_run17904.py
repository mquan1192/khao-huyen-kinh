from pathlib import Path
import importlib.util,tempfile
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/dependency_audit.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_mandatory_missing_blocks(): assert m.missing_effect('root_manifest')=='BOOT_BLOCKED'
def test_optional_missing_disables(): assert m.missing_effect('historical_calendar_tables')=='CAPABILITY_DISABLED_OR_REDUCED'
def test_unknown_fail_closed(): assert m.missing_effect('mystery')=='FAIL_CLOSED_UNKNOWN_DEPENDENCY'
def test_no_chat_memory(): assert m.requires_chat_memory() is False
def test_path_escape_blocked():
 with tempfile.TemporaryDirectory() as d: assert m.deterministic_path(d,'../escape') is None
