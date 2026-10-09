from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'COMPOSITION/conflict_safe_composer_c27.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_explicit_conflict_blocks(): assert m.compose([{'id':'a','conflict':'AUTHORITY_CONFLICT'}])['state']=='BLOCKED_CONFLICT'
def test_same_family_profile_split(): assert m.compose([{'id':'a','family':'F','profile':'P1'},{'id':'b','family':'F','profile':'P2'}])['state']=='PROFILE_SPLIT'
def test_no_silent_profile_choice(): assert set(m.compose([{'id':'a','family':'F','profile':'P1'},{'id':'b','family':'F','profile':'P2'}])['profiles'])=={'P1','P2'}
def test_independent_families_can_remain_components(): assert m.compose([{'id':'a','family':'F1','profile':'P1'},{'id':'b','family':'F2','profile':'P2'}])['state']=='COMPOSABLE_COMPONENTS'
def test_unknown_conflict_not_upgraded(): assert m.compose([{'id':'a','conflict':'UNVERIFIED'}])['state']=='COMPOSABLE_COMPONENTS'
