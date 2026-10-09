from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y():return yaml.safe_load((ROOT/'CURRENT_RUN41654/REGISTRIES/MIGRATION_POLICY_RUN41654.yaml').read_text())
def test_01_run():assert y()['run']==41654
def test_02_phase():assert y()['phase']=='LR_Z_Z2_MIGRATION_REHEARSAL'
def test_03_mode():assert y()['mode']=='REHEARSAL_ONLY'
def test_04_sources():assert y()['supported_source_runs']==[40154,41054,41354]
def test_05_old_line():assert 'V0.25.x-DEV' in y()['supported_source_lines']
def test_06_current_line():assert y()['target_line']=='V0.26.x-DEV'
def test_07_release():assert y()['release_action']=='NONE'
def test_08_canonical():assert y()['canonical_promotion'] is False
def test_09_empirical():assert y()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_10_next():assert y()['run41655']=='UNOPENED'
