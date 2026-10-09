from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'EVIDENCE/dependency_control_c35.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_dedup_same_root(): assert len(m.independent_units([{'source_root':'A'},{'source_root':'A'}]))==1
def test_keep_independent_roots(): assert len(m.independent_units([{'source_root':'A'},{'source_root':'B'}]))==2
def test_profile_conflict_stops(): assert m.aggregate([{'source_root':'A','profile':'P1'},{'source_root':'B','profile':'P2'}])['status']=='PROFILE_CONFLICT'
def test_descriptive_count(): assert m.aggregate([{'source_root':'A','profile':'P1'},{'source_root':'B','profile':'P1'}])['score']==2
def test_no_probability(): assert m.probability_claim_allowed() is False
