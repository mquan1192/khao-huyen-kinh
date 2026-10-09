from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y():return yaml.safe_load((ROOT/'CURRENT_RUN41954/REGISTRIES/PORTABILITY_POLICY_RUN41954.yaml').read_text())
def test_01_run():assert y()['run']==41954
def test_02_phase():assert y()['phase']=='LR_Z_Z3_PORTABILITY_QUALIFICATION'
def test_03_qualification():assert y()['qualification']=='CONTENT_MANIFEST_REPRODUCIBILITY'
def test_04_zip_identity_not_required():assert y()['zip_byte_identity_required'] is False
def test_05_cache_not_required():assert y()['cache_files_required_for_runtime'] is False
def test_06_release():assert y()['release_action']=='NONE'
def test_07_canonical():assert y()['canonical_promotion'] is False
def test_08_empirical():assert y()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_09_next():assert y()['run41955']=='UNOPENED'
def test_10_mode_not_release():assert 'RELEASE' not in y()['qualification']
