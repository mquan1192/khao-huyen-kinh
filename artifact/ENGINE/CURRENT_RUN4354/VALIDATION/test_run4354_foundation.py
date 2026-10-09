import sys
sys.path.insert(0,'../ZIWEI')
sys.path.insert(0,'../SEQUENCE')
from ziwei_birth_input import *
from sequence_core import *
from symbolic_adapter import SymbolicFeatureEnvelope
from experiment import ExperimentSpec, ablation_plan


def _birth(status='RESOLVED'):
    return ZiweiBirthInput(
        civil_datetime='1990-01-01T23:30:00+07:00', timezone_name='Asia/Ho_Chi_Minh',
        calendar_resolution=CalendarResolution(status,'MANUAL_WITNESS_RESOLUTION_V1','VN','fixture'),
        lunar_state=LunarState('己','巳',12,5,False,'QUANSHU_FOLLOWING_MONTH'),
        hour_state=hour_branch_from_local_clock('1990-01-01T23:30:00+07:00'),
        sex_profile_input='M')


def test_birth_requires_aware_datetime_and_preserves_day_boundary_warning():
    b=_birth(); warnings=b.validate()
    assert b.hour_state.hour_branch == '子'
    assert any('day-boundary' in w for w in warnings)
    try:
        ZiweiBirthInput('1990-01-01T23:30:00','Asia/Ho_Chi_Minh',b.calendar_resolution,b.lunar_state,b.hour_state,'M').validate()
    except ValueError: pass
    else: raise AssertionError('naive civil datetime must fail')


def test_unresolved_calendar_blocks_core_arguments():
    b=_birth('UNVERIFIED')
    assert not b.ready_for_current_natal_core
    try: current_core_arguments(b)
    except RuntimeError: pass
    else: raise AssertionError('unresolved calendar must block current core')


def test_double_hour_boundaries_do_not_change_date_semantics():
    assert hour_branch_from_local_clock('2026-09-08T22:59:00+07:00').hour_branch == '亥'
    assert hour_branch_from_local_clock('2026-09-08T23:00:00+07:00').hour_branch == '子'
    assert hour_branch_from_local_clock('2026-09-09T00:59:00+07:00').hour_branch == '子'
    assert hour_branch_from_local_clock('2026-09-09T01:00:00+07:00').hour_branch == '丑'


def _dataset(process='UNKNOWN'):
    obs=tuple(Observation(f'e{i}',f'2026-01-{i:02d}T12:00:00+07:00',tuple(vals)) for i,vals in [
        (1,[1,4,7]),(2,[2,4,8]),(3,[1,5,9]),(4,[2,6,10]),(5,[3,7,10])])
    return Dataset('D1','UNORDERED_NUMBER_SET',obs,'fixture','REGULAR',process,NumberSpace(1,10,True,True,3))


def test_dataset_validation_and_conservative_routing():
    ds=_dataset(); assert ds.validate() == ()
    r=route_dataset(ds); assert r['primary_route']=='UNKNOWN' and r['route_status']=='UNRESOLVED'
    claimed=_dataset('CYCLIC'); r=route_dataset(claimed)
    assert r['route_status']=='DECLARED_UNVERIFIED'


def test_number_features_frequency_pairs_and_overlap():
    ds=_dataset(); f=number_set_features(ds.observations[0].values)
    assert f['sum']==12 and f['odd_count']==2 and f['sorted_gaps']==(3,3)
    freq=frequency_table(ds.observations); assert freq[4]==2 and freq[10]==2
    pairs=pair_frequency(ds.observations); assert pairs[(1,4)]==1
    ov=set_overlap_series(ds.observations); assert len(ov)==4


def test_autocorrelation_descriptive():
    assert round(autocorrelation([1,2,1,2,1,2],2),6) > 0
    assert autocorrelation([3,3,3,3],1)==0.0


def test_rolling_origin_has_no_future_leakage():
    splits=rolling_origin_splits(10,min_train_size=4,horizon=2,step=2,gap=1)
    assert splits[0] == ((0,1,2,3),(5,6))
    for train,test in splits:
        assert max(train) < min(test)
        assert set(train).isdisjoint(test)


def test_uniform_membership_baseline():
    assert naive_uniform_membership_probability(45,6) == 6/45


def test_symbolic_adapter_requires_profile_and_blocks_probability_label():
    e=SymbolicFeatureEnvelope('ZIWEI','0.1','PROFILE_A','witness:X',{'palace_code':3})
    e.validate()
    try:
        SymbolicFeatureEnvelope('ZIWEI','0.1','PROFILE_A','witness:X',{'probability':0.7}).validate()
    except ValueError: pass
    else: raise AssertionError('raw adapter probability label must be blocked')


def test_experiment_freeze_and_ablation_plan():
    e=ExperimentSpec('E1','H1','2026-09-08T12:00:00+07:00','D1',('NUMERICAL','ZIWEI_A'),'UNIFORM',('LOGLOSS',),'LEDGER1',20)
    e.validate()
    plan=ablation_plan('NUMERICAL',('CYCLE','ZIWEI_A','NUMEROLOGY_P'))
    assert ('NUMERICAL',) in plan
    assert ('NUMERICAL','ZIWEI_A') in plan
    assert plan[-1] == ('NUMERICAL','CYCLE','ZIWEI_A','NUMEROLOGY_P')
