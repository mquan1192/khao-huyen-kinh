import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path[:0]=[str(ROOT/'TRACH_NHAT'),str(ROOT/'DLR'),str(ROOT/'CALENDAR')]
import yaml
from factor_engine import XJBFFactorEngine
from trach_nhat_engine_v2 import TrachNhatEngineV2
from dlr_four_lessons import DLRPlate, construct_features, three_transmissions_normal
from dlr_engine_v2 import route


def test_full_v11_action_coverage():
    d=yaml.safe_load((ROOT/'TRACH_NHAT/ACTION_RULES_V11_FULL_CANDIDATE.yaml').read_text(encoding='utf-8'))
    assert d['coverage']['rule_sections']==73
    assert d['coverage']['source_action_nodes']==93
    assert d['coverage']['covered_action_nodes']==93
    assert d['coverage']['uncovered_action_nodes']==[]


def test_month_factor_core_month1():
    e=XJBFFactorEngine()
    # 正月/寅 month, 丁卯 day: Tian De + 除日 according to Vol.20 table header/day sequence.
    x=e.generate(month_index=1,day_stem='丁',day_branch='卯')
    assert '天徳' in x['factors']
    assert '除日' in x['factors']
    assert '月建' not in x['factors']


def test_month_factor_trigram_selector():
    e=XJBFFactorEngine()
    # 二月 天徳在坤; profile resolves 坤 to 申 branch selector.
    x=e.generate(month_index=2,day_stem='庚',day_branch='申')
    assert '天徳' in x['factors']


def test_trach_nhat_partial_pipeline():
    e=TrachNhatEngineV2()
    # 正月甲寅 => 建日 + 月建; no generated Yi factor in the current partial layer.
    x=e.evaluate_calendar_state('求嗣',month_index=1,day_stem='甲',day_branch='寅')
    assert x['pipeline_status']=='PARTIAL_END_TO_END'
    assert '月建' in x['matched_ji']
    assert x['raw_state']=='JI'


def test_conditions_are_not_silently_resolved():
    e=TrachNhatEngineV2()
    x=e.evaluate_calendar_state('頒詔',month_index=1,day_stem='丁',day_branch='卯')
    assert x['status']=='PARTIAL_CONDITIONS'
    assert any(c['type']=='COMPOUND_YI' for c in x['unresolved_conditions'])


def test_dlr_plate_and_four_lessons():
    p=DLRPlate('亥','午')
    assert p.heaven_at('午')=='亥'
    ls=p.four_lessons('甲','子')
    assert len(ls)==4
    assert ls[0].lower_symbol=='甲'
    assert ls[0].upper_branch==p.heaven_at('寅')


def test_dlr_fuyin_with_ke_no_longer_special_first():
    # 乙丑 under a伏吟 plate has a direct lower-ke-upper in lesson 1.
    x=route('乙','丑','子','子')
    assert x['special_plate']=='FUYIN'
    assert x['status']=='ROUTED_INITIAL_USE'
    assert x['method']=='ZEIKE_DIRECT'
    assert x['initial']=='辰'
    assert x['three_transmissions'] is None


def test_dlr_three_transmissions_normal_chain():
    p=DLRPlate('亥','午')
    t=three_transmissions_normal('寅','亥','午')
    assert t[1]==p.heaven_at('寅')
    assert t[2]==p.heaven_at(t[1])

def test_all_12_month_historical_jianchu_fixtures():
    fx=yaml.safe_load((ROOT/'VALIDATION/HISTORICAL_MONTH_TABLE_FIXTURES_V1.yaml').read_text(encoding='utf-8'))
    e=XJBFFactorEngine()
    for row in fx['fixtures']:
        x=e.generate(month_index=row['month_index'],day_stem='甲',day_branch='子')
        assert row['expected_jianchu'] in x['factors'], row


def test_factor_registry_v2_counts_and_nonclaim():
    d=yaml.safe_load((ROOT/'REGISTRIES/FACTOR_REGISTRY_XJBF_V2.yaml').read_text(encoding='utf-8'))
    assert d['factor_count'] >= 120
    assert 0 < d['materialized_factor_count'] < d['factor_count']


def test_hiep_ky_witness_registry_not_conversion_claim():
    d=yaml.safe_load((ROOT/'CALENDAR/VN_HIEP_KY_WITNESS_REGISTRY_V2.yaml').read_text(encoding='utf-8'))
    assert d['conversion_readiness']['official_series_start']=='SUPPORTED'
    assert d['conversion_readiness']['historical_gregorian_lunar_conversion'].startswith('BLOCKED_')
