from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y():return yaml.safe_load((ROOT/'CURRENT_RUN42554/REGISTRIES/RC_REHEARSAL_POLICY_RUN42554.yaml').read_text())
def test_01_run():assert y()['run']==42554
def test_02_phase():assert y()['phase']=='LR_AA_AA2_RC_DRY_RUN_REHEARSAL'
def test_03_mode():assert y()['mode']=='DRY_RUN_ONLY'
def test_04_artifact_none():assert y()['release_artifact_action']=='NONE'
def test_05_release_none():assert y()['release_action']=='NONE'
def test_06_canonical():assert y()['canonical_promotion'] is False
def test_07_empirical():assert y()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_08_authority():assert y()['explicit_release_authority_required'] is True
def test_09_six_debts():assert y()['unresolved_debts_preserved']==6
def test_10_next():assert y()['run42555']=='UNOPENED'
