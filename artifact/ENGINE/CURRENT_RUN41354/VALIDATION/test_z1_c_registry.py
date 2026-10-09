from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y():return yaml.safe_load((ROOT/'CURRENT_RUN41354/REGISTRIES/RECOVERY_POLICY_RUN41354.yaml').read_text())
def test_01_run():assert y()['run']==41354
def test_02_phase():assert y()['phase']=='LR_Z_Z1_RECOVERY_HARDENING'
def test_03_base():assert y()['rollback_base']==41054
def test_04_policy():assert y()['rollback_policy']=='LAST_HANDOFF_VERIFIED_ONLY'
def test_05_release():assert y()['release_action']=='NONE'
def test_06_canonical():assert y()['canonical_promotion'] is False
def test_07_next():assert y()['run41355']=='UNOPENED'
def test_08_no_auto_release():assert y()['release_action']!='AUTO'
def test_09_base_positive():assert y()['rollback_base']>0
def test_10_no_canon_literal():assert not y()['canonical_promotion']
