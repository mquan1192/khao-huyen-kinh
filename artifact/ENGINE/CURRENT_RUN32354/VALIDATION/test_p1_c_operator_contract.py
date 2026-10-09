import sys
from pathlib import Path
import yaml
sys.path.insert(0, str(Path(__file__).parents[1] / 'ORCHESTRATION'))
import practical_source_operator_gate_p1 as P

REG = yaml.safe_load((Path(__file__).parents[1] / 'REGISTRIES' / 'PRACTICAL_SOURCE_OPERATOR_CLOSURE_P1.yaml').read_text(encoding='utf-8'))
DEBT = yaml.safe_load((Path(__file__).parents[1] / 'REGISTRIES' / 'DEBT_REGISTRY_V7_RUN32354.yaml').read_text(encoding='utf-8'))


def test_21_trach_nhat_executable():
    assert P.executable('trach_nhat_future') is True


def test_22_san_he_not_executable():
    assert P.executable('feng_shui_san_he') is False


def test_23_xuan_kong_not_executable():
    assert P.executable('feng_shui_xuan_kong') is False


def test_24_historical_calendar_not_executable():
    assert P.executable('historical_vietnam_calendar') is False


def test_25_source_index_not_execution():
    assert P.audit()['claim_firewall']['source_indexed_implies_executable'] is False


def test_26_tests_not_empirical_validation():
    assert P.audit()['claim_firewall']['software_test_pass_implies_empirical_validation'] is False


def test_27_formal_not_traditional():
    assert P.audit()['claim_firewall']['formal_model_implies_traditional_rule'] is False


def test_28_debt_preserved():
    assert len(DEBT['debts']) == 6 and DEBT['external_evidence_debt_preserved'] is True


def test_29_no_release():
    assert REG['release_action'] == 'NONE'


def test_30_no_canonical_promotion():
    assert REG['canonical_promotion'] is False
