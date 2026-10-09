from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/alpha_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ready(): assert m.qualify()['status']=='V0.8.0-ALPHA_INTERNAL_READY'
def test_boot_failure_blocks(): assert m.qualify(boot=False)['reason']=='STANDALONE_BOOT_FAIL'
def test_memory_blocks(): assert m.qualify(chat_memory=True)['reason']=='CHAT_MEMORY_DEPENDENCY'
def test_fallback_blocks(): assert m.qualify(silent_fallback=True)['reason']=='SILENT_FALLBACK'
def test_no_promotion_prediction(): assert m.authority()=={'canonical_promotion':False,'predictive_claim':False}
