import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[
 str(ROOT/'CURRENT_RUN4554'/'ZIWEI'),str(ROOT/'CURRENT_RUN4554'/'SEQUENCE'),
 str(ROOT/'CURRENT_RUN4504'/'SEQUENCE'),str(ROOT/'CURRENT_RUN4454'/'ZIWEI'),
 str(ROOT/'CURRENT_RUN4404'/'ZIWEI'),str(ROOT/'CURRENT_RUN4354'/'ZIWEI'),
 str(ROOT/'CURRENT_RUN4304'/'ZIWEI')]
from ziwei_birth_input import *
from natal_chart_engine import build_natal_chart
from state_serialization import *
from synthetic_benchmark import run_alternating_synthetic_benchmark
from ziwei_auxiliary import sihua


def _birth(*, day=5, month=12, leap=False, hour='子', status='RESOLVED'):
    return ZiweiBirthInput(
        civil_datetime='1990-01-01T23:30:00+07:00',timezone_name='Asia/Ho_Chi_Minh',
        calendar_resolution=CalendarResolution(status,'MANUAL_WITNESS_RESOLUTION_V1','VN','fixture:resolved-lunar-state'),
        lunar_state=LunarState('己','巳',month,day,leap,'QUANSHU_FOLLOWING_MONTH'),
        hour_state=HourState(hour,'DOUBLE_HOUR_ZI_23_00',False),sex_profile_input='M')


def test_end_to_end_natal_nonleap():
    r=build_natal_chart(_birth())
    s=r.value
    assert s['namespace']=='NATAL' and s['輔曜神煞四化']['status']=='RESOLVED'
    assert len(s['十四主星']['stars'])==14
    assert s['profiles']['四化']=='QUANSHU_WIKISOURCE_CURRENT'
    assert_natal_provenance(s)
    assert len(state_sha256(s))==64

def test_unresolved_calendar_blocks_end_to_end():
    try: build_natal_chart(_birth(status='UNVERIFIED'))
    except RuntimeError: pass
    else: raise AssertionError('unresolved calendar must block natal chart')

def test_leap_month_does_not_generalize_ming_rule_to_aux():
    r=build_natal_chart(_birth(leap=True))
    aux=r.value['輔曜神煞四化']
    assert aux['status']=='PARTIAL_BLOCKED_LEAP_MONTH_AUX_PROFILE'
    assert set(aux['unresolved'])=={'左輔右弼','天刑天姚'}
    assert any('not generalized' in w for w in r.warnings)

def test_lunar_day_mutation_only_changes_main_seed_not_ming_bureau():
    a=build_natal_chart(_birth(day=5)).value; b=build_natal_chart(_birth(day=6)).value
    assert a['命身']==b['命身'] and a['十二宮']==b['十二宮'] and a['五行局']==b['五行局']
    assert a['十四主星']!=b['十四主星']

def test_wrong_sihua_profile_is_blocked():
    try: build_natal_chart(_birth(),sihua_profile='QUANSHU_WENGUANGTANG_SECONDARY')
    except RuntimeError: pass
    else: raise AssertionError('unverified Sihua profile must be blocked by default')

def test_sihua_profile_difference_is_localized_when_direct_function_used():
    a=sihua('庚').value
    b=sihua('庚',profile='QUANSHU_WENGUANGTANG_SECONDARY',allow_unverified=True).value
    assert a['化祿']==b['化祿'] and a['化權']==b['化權']
    assert a['化科']!=b['化科'] and a['化忌']!=b['化忌']

def test_canonical_serialization_stable():
    s=build_natal_chart(_birth()).value
    assert canonical_state_json(s)==canonical_state_json(s)
    assert state_sha256(s)==state_sha256(s)

def test_synthetic_benchmark_wiring_only():
    r=run_alternating_synthetic_benchmark(n=30,n_permutations=99,seed=7)
    assert r.status=='SYNTHETIC_SOFTWARE_VALIDATION_ONLY'
    assert r.observed_accuracy==1.0
    assert r.null_mean_accuracy < 1.0
    assert 0 < r.permutation_pvalue <= 1
