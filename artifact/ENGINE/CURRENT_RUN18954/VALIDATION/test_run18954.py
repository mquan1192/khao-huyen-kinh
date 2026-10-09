from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/defect_triage.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_current_clean(): assert m.triage(m.current_defects())['release_blocked'] is False
def test_p0_blocks(): assert m.triage([{'severity':'P0','open':True,'change_class':'P0_FIX'}])['release_blocked']
def test_enabled_p1_blocks(): assert m.triage([{'severity':'P1','enabled_scope':True,'open':True,'change_class':'P1_ENABLED_SCOPE_FIX'}])['release_blocked']
def test_disabled_p1_not_block(): assert not m.triage([{'severity':'P1','enabled_scope':False,'open':True,'change_class':'P1_ENABLED_SCOPE_FIX'}])['release_blocked']
def test_feature_creep_blocks(): assert m.triage([{'severity':'P2','open':False,'change_class':'NEW_FEATURE'}])['feature_creep']==1
