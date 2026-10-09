import sys
sys.path.insert(0, '../ZIWEI')
from ziwei_core import *


def test_ming_shen_source_examples():
    r = ming_shen_palaces(1, '子')
    assert r.value['命'] == '寅' and r.value['身'] == '寅'
    r = ming_shen_palaces(1, '丑')
    assert r.value['命'] == '丑' and r.value['身'] == '卯'


def test_leap_month_following_profile():
    normal2 = ming_shen_palaces(2, '子').value
    leap1 = ming_shen_palaces(1, '子', is_leap=True).value
    assert leap1['命'] == normal2['命']


def test_palace_order_reverse():
    p = twelve_palaces('寅').value
    assert p['命'] == '寅'
    assert p['兄弟'] == '丑'
    assert p['父母'] == '卯'


def test_source_example_jia_ming_yin_is_fire_bureau():
    r = five_element_bureau('甲', '寅').value
    assert r['palace_ganzhi'] == '丙寅'
    assert r['nayin_element'] == '火'
    assert r['bureau'] == 6


def test_sihua_conflict_warning():
    r = sihua('庚')
    assert r.value == {'祿':'太陽','權':'武曲','科':'太陰','忌':'天同'}
    assert any('conflicted' in w for w in r.warnings)


def test_unverified_sihua_blocked_by_default():
    try:
        sihua('庚', profile='QUANSHU_WENGUANGTANG_SECONDARY')
    except RuntimeError:
        pass
    else:
        raise AssertionError('unverified profile must be blocked')


def test_auxiliary_operators():
    assert wenchang_wenqu('子') == {'文昌':'戌','文曲':'辰'}
    assert zuofu_youbi(1) == {'左輔':'辰','右弼':'戌'}
    assert qingyang_tuoluo('癸') == {'祿存':'子','擎羊':'丑','陀羅':'亥'}
    assert tianma('寅') == '申'


def test_limits_direction():
    assert major_limit_direction('寅', sex='M', year_yang=True) == {'direction':'順','first_limit_palace':'丑'}
    assert major_limit_direction('寅', sex='F', year_yang=True) == {'direction':'逆','first_limit_palace':'卯'}
    assert minor_limit_start('寅', sex='M') == {'start':'辰','direction':'順'}
    assert minor_limit_start('寅', sex='F') == {'start':'辰','direction':'逆'}
