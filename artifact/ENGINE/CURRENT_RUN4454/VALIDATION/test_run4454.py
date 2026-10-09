import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[str(ROOT/'CURRENT_RUN4454'/'ZIWEI'),str(ROOT/'CURRENT_RUN4454'/'SEQUENCE'),str(ROOT/'CURRENT_RUN4404'/'ZIWEI')]
from ziwei_auxiliary import *
from ziwei_natal_core import main_stars_from_bureau_day
from ziwei_feature_adapter import ziwei_symbolic_features
from results import ExperimentResult,candidate_diversity


def test_wenchang_wenqu():
    assert wenchang_wenqu('子').value=={'文昌':'戌','文曲':'辰'}
    assert wenchang_wenqu('丑').value=={'文昌':'酉','文曲':'巳'}

def test_zuofu_youbi():
    assert zuofu_youbi(1).value=={'左輔':'辰','右弼':'戌'}
    assert zuofu_youbi(2).value=={'左輔':'巳','右弼':'酉'}

def test_tianma():
    assert tianma('寅').value['天馬']=='申'
    assert tianma('子').value['天馬']=='寅'

def test_lucun_sheep_tuo_example():
    x=lucun_yang_tuo('癸').value
    assert x=={'祿存':'子','擎羊':'丑','陀羅':'亥'}

def test_dikong_dijie():
    assert dikong_dijie('子').value=={'地劫':'亥','天空':'亥'}
    assert dikong_dijie('丑').value=={'地劫':'子','天空':'戌'}

def test_month_aux():
    assert tianxing_tianyao(1).value=={'天刑':'酉','天姚':'丑'}

def test_year_aux():
    assert longchi_fengge('子').value=={'龍池':'辰','鳳閣':'戌'}
    assert hongluan_tianxi('子').value=={'紅鸞':'卯','天喜':'酉'}

def test_hour_aux():
    assert taifu_fenggao('子').value=={'台輔':'午','封誥':'寅'}

def test_changsheng_direction():
    m=changsheng_cycle(6,sex='M').value; f=changsheng_cycle(6,sex='F').value
    assert m['長生']=='寅' and m['沐浴']=='卯'
    assert f['長生']=='寅' and f['沐浴']=='丑'

def test_sihua_conflict_profiles():
    assert sihua('庚').value['化科']=='太陰'
    try: sihua('庚',profile='QUANSHU_WENGUANGTANG_SECONDARY')
    except RuntimeError: pass
    else: raise AssertionError('unverified profile must be blocked')
    alt=sihua('庚',profile='QUANSHU_WENGUANGTANG_SECONDARY',allow_unverified=True)
    assert alt.value['化科']=='天同' and alt.value['化忌']=='太陰'

def test_aux_snapshot_and_adapter():
    main=main_stars_from_bureau_day(6,1)
    aux=auxiliary_snapshot(year_stem='甲',year_branch='子',lunar_month=1,hour_branch='子',bureau=6,sex='M')
    feat=ziwei_symbolic_features(main_star_result=main,aux_result=aux)
    assert feat['ZW.ZIWEI_BRANCH']=='酉'
    assert feat['ZW.SIHUA.化祿']=='廉貞'
    assert not any('prob' in k.lower() for k in feat)

def test_experiment_result_guard():
    r=ExperimentResult('E','a'*64,'b'*64,('ZW',),{'jaccard':0.2},{'random':0.1},'2026-09-08T22:00:00+07:00')
    assert len(r.digest())==64
    try:
        ExperimentResult('E','a'*64,'b'*64,('ZW',),{'win_probability':0.2},{},'2026-09-08T22:00:00+07:00').validate()
    except ValueError: pass
    else: raise AssertionError('probability field without calibration must fail')

def test_diversity():
    d=candidate_diversity([[1,2,3],[1,2,4],[7,8,9]])
    assert d['unique_candidate_count']==3 and d['mean_pairwise_jaccard_distance']>0
