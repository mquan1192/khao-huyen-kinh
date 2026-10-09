from pathlib import Path
import importlib.util,copy
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41354/RECOVERY/recovery_gate_z1.py';s=importlib.util.spec_from_file_location('z1b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def base():return M.snapshot_frozen()
def test_01_rollback_run(): assert M.recover(M.mutate(base(),'manifest.through_run',0))['rollback_run']==41054
def test_02_rollback_line(): assert M.recover(M.mutate(base(),'manifest.through_run',0))['rollback_line']=='V0.26.x-DEV'
def test_03_corrupt_blocks_open(): assert M.recover(M.mutate(base(),'manifest.through_run',0))['open_next_allowed'] is False
def test_04_no_release(): assert M.recover(base())['release_action']=='NONE'
def test_05_no_canonical(): assert M.recover(base())['canonical_promotion'] is False
def test_06_digest_deterministic(): assert M.digest(base())==M.digest(base())
def test_07_mutate_no_input_change():
 x=base();h=M.digest(x);M.mutate(x,'manifest.through_run',0);assert M.digest(x)==h
def test_08_safe_allows_open():
 x=base();x['dev']['guardian']='SAFE';assert M.recover(x)['open_next_allowed']
def test_09_bad_sequence(): assert 'RUN_SEQUENCE_CORRUPTION' in M.recover(M.mutate(base(),'dev.next_run',999))['issues']
def test_10_multiple_issues(): assert len(M.recover(M.mutate(M.mutate(base(),'manifest.through_run',0),'manifest.release_action','RELEASE'))['issues'])>=2
