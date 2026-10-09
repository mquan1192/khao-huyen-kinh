import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[str(ROOT/'CURRENT_RUN4504'/'ZIWEI'),str(ROOT/'CURRENT_RUN4504'/'SEQUENCE')]
from ziwei_dynamic import *
from chart_state import ZiweiChartState
from null_eval import *
from candidate_fusion import *


def test_major_direction_direct_profile():
    # Yang male: forward/father side (+1 branch under current branch convention)
    r=quanshu_major_limit_direction('卯',sex='M',year_stem='甲')
    assert r.value['direction']=='順' and r.value['adjacent_limit_palace']=='辰'
    r2=quanshu_major_limit_direction('卯',sex='F',year_stem='甲')
    assert r2.value['direction']=='逆' and r2.value['adjacent_limit_palace']=='寅'

def test_common_decadal_profile_separate():
    spans=common_bureau_decadal_limits('卯',bureau=3,sex='M',year_stem='甲',count=3)
    assert spans.profile_id=='COMMON_BUREAU_AGE_DECADAL_PROFILE_V1'
    assert spans.value[0]=={'index':0,'age_start':3,'age_end':12,'palace':'卯'}
    assert spans.value[1]['palace']=='辰' and spans.value[1]['age_start']==13

def test_major_at_age():
    assert major_limit_at_age('卯',bureau=3,sex='M',year_stem='甲',nominal_age=25).value['palace']=='巳'

def test_minor_limit():
    assert minor_limit_start('寅',sex='M').value=={'start':'辰','direction':'順'}
    assert minor_limit_at_nominal_age('寅',sex='M',nominal_age=2).value['palace']=='巳'

def test_doujun_examples():
    # current year 子, birth month 1 and 子 hour => remains 子
    assert annual_doujun('子',birth_lunar_month=1,birth_hour_branch='子').value['斗君']=='子'
    # birth month 2 moves one reverse to 亥, then 丑 hour moves +1 -> 子
    assert annual_doujun('子',birth_lunar_month=2,birth_hour_branch='丑').value['斗君']=='子'

def test_annual_flow_lu_yang_tuo():
    assert annual_lucun_yang_tuo('癸').value=={'流祿':'子','流羊':'丑','流陀':'亥'}

def test_dynamic_state_keeps_unresolved_layers():
    d=dynamic_state(ming_branch='卯',bureau=3,sex='M',birth_year_stem='甲',birth_year_branch='寅',current_year_stem='癸',current_year_branch='卯',birth_lunar_month=4,birth_hour_branch='辰',nominal_age=25)
    assert d.value['namespace']=='DYNAMIC'
    assert d.value['流月']['status']=='UNRESOLVED_PROFILE'
    assert '大限_common_profile' in d.value

def test_chart_state_namespace_guard():
    z=ZiweiChartState({'namespace':'NATAL','x':1},{'namespace':'DYNAMIC','y':2},('N1',),('D1',)); z.validate()
    try: ZiweiChartState({'namespace':'DYNAMIC'},{'namespace':'DYNAMIC'},('N1',),('D1',)).validate()
    except ValueError: pass
    else: raise AssertionError('namespace contamination must fail')

def test_permutation_reproducible_and_pvalue():
    a=permute_outcomes([1,2,3,4],seed=1); b=permute_outcomes([1,2,3,4],seed=1)
    assert a==b and sorted(a)==[1,2,3,4]
    p=empirical_permutation_pvalue(0.8,[0.1,0.3,0.9,0.2])
    assert abs(p-0.4)<1e-12

def test_permutation_scores_count():
    s=permutation_scores([1,2,3],lambda x: float(x[0]),n_permutations=7,seed=3)
    assert len(s)==7

def test_dependency_aware_support():
    sig=[MethodSignal('freq','NUM',(1,2,3)),MethodSignal('pair','NUM',(1,2,3)),MethodSignal('zw','ZW',(1,2,3)),MethodSignal('cycle','CYCLE',(4,5,6))]
    r=dependency_aware_support(sig)
    top=next(x for x in r if x['candidate']==(1,2,3))
    assert top['independent_support_count']==2 and len(top['methods'])==3
