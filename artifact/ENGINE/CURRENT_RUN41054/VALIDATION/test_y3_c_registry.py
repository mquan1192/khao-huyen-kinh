from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y():return yaml.safe_load((ROOT/'CURRENT_RUN41054/REGISTRIES/OPERATIONAL_QUALIFICATION_RUN41054.yaml').read_text())
def test_01_run(): assert y()['run']==41054
def test_02_phase(): assert y()['phase']=='LR_Y_Y3_OPERATIONAL_QUALIFICATION'
def test_03_checks(): assert y()['expected_checks']==15
def test_04_release(): assert y()['release_action']=='NONE'
def test_05_canonical(): assert y()['canonical_promotion'] is False
def test_06_empirical(): assert y()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_07_target(): assert y()['lr_y_target']=='CLOSED_VERIFIED'
def test_08_next(): assert y()['run41055']=='UNOPENED'
def test_09_no_release_literal(): assert y()['release_action']!='RELEASE'
def test_10_no_canon_literal(): assert y()['canonical_promotion'] is not True
