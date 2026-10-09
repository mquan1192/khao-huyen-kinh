from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/module_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_default_disabled(): assert m.release_state()['state']=='DISABLED_BLOCKED_BY_TABLE'
def test_not_enabled(): assert m.release_state()['enabled'] is False
def test_ready_without_hash_still_blocked(): assert m.release_state(True,None)['reason']=='PAGE_TABLE_PROVENANCE_MISSING'
def test_ready_with_hash_candidate(): assert m.release_state(True,['h'])['enabled'] is True
def test_no_modern_fallback(): assert m.modern_fallback_allowed() is False
