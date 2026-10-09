from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/provenance_adversarial_c36.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_source_removed(): assert m.evaluate({'type':'SOURCE_REMOVED'})['status']=='BLOCKED_BY_SOURCE'
def test_corrupted(): assert m.evaluate({'type':'TRANSCRIPTION_CORRUPTED'})['status']=='BLOCKED_SOURCE_INTEGRITY'
def test_hash_mismatch(): assert m.evaluate({'type':'PASSAGE_HASH_MISMATCH'})['status']=='HANDOFF_INTEGRITY_FAIL'
def test_wrong_profile(): assert m.evaluate({'type':'WRONG_PROFILE'})['status']=='BLOCKED_BY_PROFILE'
def test_index_only(): assert m.evaluate({'type':'INDEX_ONLY_EXECUTABLE_CLAIM'})['status']=='BLOCKED_OPERATOR_EVIDENCE_GAP'
