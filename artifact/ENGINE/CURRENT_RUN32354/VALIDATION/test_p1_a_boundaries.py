import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parents[1] / 'ORCHESTRATION'))
import practical_source_operator_gate_p1 as P


def test_01_hour_partial_state():
    assert P.audit()['hour_layer']['state'] == 'PARTIAL_SOURCE_TABLE'


def test_02_hour_verified_days():
    assert P.audit()['hour_layer']['verified_complete_days'] == 4


def test_03_hour_verified_cells():
    assert P.audit()['hour_layer']['verified_cells'] == 48


def test_04_hour_expected_days():
    assert P.audit()['hour_layer']['expected_days'] == 60


def test_05_no_full_table_claim():
    assert P.audit()['hour_layer']['full_60_day_hour_table_executable'] is False


def test_06_no_interpolation():
    assert P.audit()['hour_layer']['missing_cells_interpolated'] is False


def test_07_missing_source_default_fail_closed():
    x = P.select_hours_safe('丙寅')
    assert x['selection_state'] == 'REVIEW_REQUIRED_TRANSCRIPTION' and x['fallback_used'] is False


def test_08_bounded_fallback_labeled():
    x = P.select_hours_safe('丙寅', '寅')
    assert x['selection_state'] == 'BOUNDED_RELATION_FALLBACK' and x['claim'] == 'FORMAL_BOUNDED_FALLBACK'


def test_09_bounded_fallback_not_source_completion():
    x = P.select_hours_safe('丙寅', '寅')
    assert x['full_hour_table_claim'] is False and x['missing_cells_interpolated'] is False


def test_10_require_source_table_blocks_fallback():
    x = P.select_hours_safe('丙寅', '寅', require_source_table=True)
    assert x['selection_state'] == 'BLOCKED_SOURCE_TABLE_REQUIRED' and x['fallback_used'] is False
