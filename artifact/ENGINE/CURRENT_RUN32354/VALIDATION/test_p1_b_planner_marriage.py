import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parents[1] / 'ORCHESTRATION'))
import practical_source_operator_gate_p1 as P


def _search():
    return P.search_dates_safe(start_date='2027-02-10', end_date='2027-02-10', action='祭祀')


def test_11_search_runs():
    assert _search()['evaluated_count'] == 1


def test_12_historical_calendar_not_used():
    assert _search()['historical_calendar_used'] is False


def test_13_historical_fallback_not_allowed():
    assert _search()['historical_calendar_fallback_allowed'] is False


def test_14_ranking_not_probability():
    assert _search()['ranking_claim'] == 'FORMAL_MODEL_NOT_PROBABILITY'


def test_15_modern_profile_present():
    assert _search()['profile'].startswith('MODERN_VIETNAM_FUTURE_DATE_')


def test_16_marriage_shortcut_not_supported():
    assert P.audit()['marriage']['partner_age_shortcut_supported'] is False


def test_17_marriage_exclusion_present():
    assert P.audit()['marriage']['profile_exclusion_present'] is True


def test_18_marriage_filter_no_partner_matching():
    x = P.marriage_filter_safe(generic_calendar_state={'decision':'REVIEW'}, selection_pillars={'day':'乙丑'})
    assert x['marriage_partner_matching_used'] is False


def test_19_marriage_filter_reports_no_age_shortcut():
    x = P.marriage_filter_safe(generic_calendar_state={}, selection_pillars={'day':'乙丑'})
    assert x['partner_age_shortcut_supported'] is False


def test_20_claim_boundary_stays_non_empirical():
    x = P.marriage_filter_safe(generic_calendar_state={}, selection_pillars={'day':'乙丑'})
    assert 'NO_CAUSAL_OR_EMPIRICAL_CLAIM' in x['claim_boundary']
