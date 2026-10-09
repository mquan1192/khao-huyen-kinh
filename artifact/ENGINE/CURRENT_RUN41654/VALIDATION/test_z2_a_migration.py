from pathlib import Path
import importlib.util,copy
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41654/MIGRATION/migration_rehearsal_z2.py';s=importlib.util.spec_from_file_location('z2a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_40154_ready(): assert M.rehearse(40154)['state']=='MIGRATION_REHEARSAL_READY'
def test_02_41054_ready(): assert M.rehearse(41054)['state']=='MIGRATION_REHEARSAL_READY'
def test_03_41354_ready(): assert M.rehearse(41354)['state']=='MIGRATION_REHEARSAL_READY'
def test_04_old_line_preserved(): assert M.rehearse(40154)['source_line']=='V0.25.x-DEV'
def test_05_target_current(): assert M.rehearse(40154)['target_line']=='V0.26.x-DEV'
def test_06_no_release(): assert M.rehearse(41354)['release_action']=='NONE'
def test_07_no_canonical(): assert M.rehearse(41354)['canonical_promotion'] is False
def test_08_empirical_unchanged(): assert M.rehearse(41354)['empirical_state']==M.EMPIRICAL
def test_09_unknown_run_blocked(): assert M.rehearse(1)['state']=='MIGRATION_BLOCKED'
def test_10_deterministic(): assert M.digest(M.rehearse(40154))==M.digest(M.rehearse(40154))
