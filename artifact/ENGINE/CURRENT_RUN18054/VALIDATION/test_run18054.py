from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/failure_safe.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_optional_source_disables(): assert m.handle('optional_source')['status']=='CAPABILITY_DISABLED'
def test_corrupt_registry_integrity_fail(): assert m.handle('corrupt_registry')['status']=='BOOT_INTEGRITY_FAIL'
def test_wrong_profile_rejects(): assert m.handle('incompatible_profile')['status']=='PROFILE_REJECTED'
def test_partial_rejects(): assert m.handle('partial_extraction')['status']=='PARTIAL_INPUT_REJECTED'
def test_fallback_never_silent(): assert not m.can_silently_fallback() and m.handle('optional_source','modern')['status']=='UNSAFE_FALLBACK_BLOCKED'
