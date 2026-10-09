from pathlib import Path
import yaml

ROOT = Path(__file__).resolve().parents[2]
REG = ROOT / 'CURRENT_RUN12304/REGISTRIES/C19_PRESERVED_DEBT_CLASSIFICATION_V1.yaml'

def load(): return yaml.safe_load(REG.read_text(encoding='utf-8'))

def test_six_blocker_classes_present():
    d=load(); assert set(d['classification']) == {'SOURCE_MISSING','TRANSCRIPTION_MISSING','OPERATOR_MISSING','PROFILE_CONFLICT','COMPUTATION_MISSING','EMPIRICAL_BLOCKED'}

def test_empirical_gate_preserved():
    assert load()['empirical_state'] == 'NO_RELIABLE_BASIS_NO_REAL_DATASET'

def test_no_canonical_promotion_policy():
    assert 'NO_CANONICAL_PROMOTION' in load()['policy']

def test_expected_calendar_table_block_present():
    assert 'HISTORICAL_CALENDAR_FULL_YEAR_MACHINE_TABLE' in load()['classification']['COMPUTATION_MISSING']
