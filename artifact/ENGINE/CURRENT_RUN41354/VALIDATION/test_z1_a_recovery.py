from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41354/RECOVERY/recovery_gate_z1.py';s=importlib.util.spec_from_file_location('z1a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def s(): return M.snapshot_frozen()
def test_01_current_valid(): assert M.recover(s())['state']=='CURRENT_STATE_VALID'
def test_02_current_no_issues(): assert M.recover(s())['issues']==[]
def test_03_handoff_blocks_open(): assert M.recover(s())['open_next_allowed'] is False
def test_04_manifest_pointer_corrupt(): assert M.recover(M.mutate(s(),'manifest.through_run',1))['state']=='ROLLBACK_TO_LAST_VERIFIED'
def test_05_horizon_pointer_corrupt(): assert M.recover(M.mutate(s(),'horizon.next_run',1))['state']=='ROLLBACK_TO_LAST_VERIFIED'
def test_06_line_corrupt(): assert 'ACTIVE_LINE_MISMATCH' in M.recover(M.mutate(s(),'manifest.active_line','BAD'))['issues']
def test_07_release_corrupt(): assert 'RELEASE_AUTHORITY_CORRUPTION' in M.recover(M.mutate(s(),'manifest.release_action','RELEASE'))['issues']
def test_08_canonical_corrupt(): assert 'CANONICAL_AUTHORITY_CORRUPTION' in M.recover(M.mutate(s(),'manifest.canonical_promotion',True))['issues']
def test_09_empirical_corrupt(): assert 'EMPIRICAL_STATE_CORRUPTION' in M.recover(M.mutate(s(),'manifest.empirical_state','VALIDATED'))['issues']
def test_10_unknown_guardian(): assert 'UNKNOWN_GUARDIAN_STATE' in M.recover(M.mutate(s(),'dev.guardian','MAGIC'))['issues']
