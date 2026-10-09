import sys
from pathlib import Path
from datetime import datetime, timezone, timedelta
import yaml
ROOT=Path(__file__).resolve().parents[1]
sys.path[:0]=[str(ROOT/'TRACH_NHAT'),str(ROOT/'DLR'),str(ROOT/'CALENDAR')]
from factor_engine_v2 import XJBFFactorEngineV2
from modern_solar_terms import resolve_xjbf_solar_month, find_longitude_crossing
from modern_calendar_state import day_ganzhi_for_local_civil_date, resolve_modern_state
from dlr_special import fuyin_no_ke, bazhuan_yang_no_ke
from dlr_engine_v3 import route


def test_factor_registry_v3_count():
    d=yaml.safe_load((ROOT/'REGISTRIES/FACTOR_REGISTRY_XJBF_V3.yaml').read_text(encoding='utf-8'))
    assert d['factor_count']==129
    assert d['materialized_factor_count']==75
    assert d['not_materialized_factor_count']==54


def test_tianyuan_uses_editorial_corrected_reading():
    e=XJBFFactorEngineV2()
    x=e.generate(month_index=1,day_stem='乙',day_branch='亥')
    assert '天願' in x['factors']
    y=e.generate(month_index=1,day_stem='甲',day_branch='午')
    assert '天願' not in y['factors']


def test_high_degree_factor_examples():
    e=XJBFFactorEngineV2()
    assert '四廢' in e.generate(month_index=1,day_stem='庚',day_branch='申')['factors']
    assert '五墓' in e.generate(month_index=1,day_stem='乙',day_branch='未')['factors']
    assert '六合' in e.generate(month_index=1,day_stem='癸',day_branch='亥')['factors']
    assert '往亡' in e.generate(month_index=1,day_stem='甲',day_branch='寅')['factors']
    assert '地囊' in e.generate(month_index=2,day_stem='乙',day_branch='未')['factors']


def test_sanhe_month12_conflict_is_not_hidden():
    e=XJBFFactorEngineV2()
    x=e.generate(month_index=12,day_stem='辛',day_branch='酉')
    assert '三合' in x['factors']
    assert any(w['factor']=='三合' and w['type']=='OPEN_TEXT_TABLE_CONFLICT' for w in x['warnings'])


def test_modern_fixed_qi_lichun_2026_boundary():
    # External astronomical regression fixture: Li Chun 2026 is near 2026-02-03 20:02 UTC.
    a=datetime(2026,2,3,19,30,tzinfo=timezone.utc)
    b=datetime(2026,2,3,20,30,tzinfo=timezone.utc)
    cross=find_longitude_crossing(a,b,315.0)
    assert abs((cross-datetime(2026,2,3,20,2,tzinfo=timezone.utc)).total_seconds()) < 300
    hkt=timezone(timedelta(hours=8))
    before=resolve_xjbf_solar_month(datetime(2026,2,4,3,50,tzinfo=hkt))
    after=resolve_xjbf_solar_month(datetime(2026,2,4,4,10,tzinfo=hkt))
    assert before['month_index']==12
    assert after['month_index']==1


def test_modern_day_ganzhi_external_fixtures():
    assert day_ganzhi_for_local_civil_date(2026,1,1)=='乙亥'
    assert day_ganzhi_for_local_civil_date(2026,3,20)=='癸巳'


def test_modern_state_has_historical_block_warning():
    tz=timezone(timedelta(hours=7))
    x=resolve_modern_state(datetime(2026,9,8,8,0,tzinfo=tz))
    assert x['historical_jurisdiction_asserted'] is False
    assert 'Not a historical' in x['warning']


def test_fuyin_worked_cases():
    assert fuyin_no_ke('壬','辰')['three_transmissions']==['亥','辰','戌']
    assert fuyin_no_ke('丁','卯')['three_transmissions']==['卯','子','午']


def test_bazhuan_yang_worked_case_profile():
    # 六壬大全 example: 甲寅, 辰時丑將 => 干上亥; count forward three -> 丑, middle/end亥.
    x=bazhuan_yang_no_ke('甲','寅','丑','辰')
    assert x['three_transmissions']==['丑','亥','亥']


def test_dlr_v3_shehai_remains_explicit_blocker():
    # Search a deterministic small set for at least one case requiring 涉害 under the current skeleton.
    stems=list('甲乙丙丁戊己庚辛壬癸'); branches=list('子丑寅卯辰巳午未申酉戌亥')
    found=None
    for s in stems:
      for d in branches:
       for mg in branches:
        x=route(s,d,mg,'子')
        if x['status']=='BLOCKED_NEEDS_SHEHAI': found=x; break
       if found: break
      if found: break
    assert found is not None
    assert 'depth-count profile' in found['blocker']

def test_partial_modern_end_to_end_calendar_to_action():
    from trach_nhat_engine_v3 import TrachNhatEngineV3
    tz=timezone(timedelta(hours=7))
    state=resolve_modern_state(datetime(2026,9,8,8,0,tzinfo=tz))
    x=TrachNhatEngineV3().evaluate_resolved_modern_state('祈福',state)
    assert x['pipeline_status']=='PARTIAL_EXECUTABLE_V3'
    assert x['factor_state']['day_ganzhi']==state['day_ganzhi']
    assert '54/129' in x['coverage_warning']

def test_hko_feb2026_daily_ganzhi_fixture():
    assert day_ganzhi_for_local_civil_date(2026,2,4)=='己酉'
