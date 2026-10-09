from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/release_scope_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_clean_ready(): assert m.qualify()['status']=='C37_RELEASE_SCOPE_READY'
def test_p0_blocks(): assert m.qualify(p0=1)['reason']=='P0_REMAINS'
def test_enabled_p1_blocks(): assert m.qualify(enabled_p1=1)['reason']=='ENABLED_P1_REMAINS'
def test_memory_blocks(): assert m.qualify(chat_memory_dependency=True)['reason']=='CHAT_MEMORY_DEPENDENCY'
def test_no_promotion_or_prediction(): assert not m.release_scope()['canonical_promotion'] and not m.release_scope()['predictive_claim']
