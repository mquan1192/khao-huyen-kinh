import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from jielan_boundaries import *
def test_01_leap_block(): assert route_birth_boundary(is_leap_month=True,late_zi=False)['axis']=='LEAP_MONTH'
def test_02_zi_block(): assert route_birth_boundary(is_leap_month=False,late_zi=True)['axis']=='LATE_ZI'
def test_03_normal(): assert route_birth_boundary(is_leap_month=False,late_zi=False)['state']=='ROUTABLE'
def test_04_leap_named(): assert route_birth_boundary(is_leap_month=True,late_zi=False,leap_profile='A')['state']=='ROUTABLE'
def test_05_zi_named(): assert route_birth_boundary(is_leap_month=False,late_zi=True,late_zi_profile='B')['state']=='ROUTABLE'
def test_06_none_leap(): assert jielan_explicit_leap_policy() is None
def test_07_none_zi(): assert jielan_explicit_late_zi_policy() is None
def test_08_both_first(): assert route_birth_boundary(is_leap_month=True,late_zi=True)['axis']=='LEAP_MONTH'
def test_09_both_one(): assert route_birth_boundary(is_leap_month=True,late_zi=True,leap_profile='A')['axis']=='LATE_ZI'
def test_10_both_named(): assert route_birth_boundary(is_leap_month=True,late_zi=True,leap_profile='A',late_zi_profile='B')['state']=='ROUTABLE'
def test_11_preserve(): assert route_birth_boundary(is_leap_month=False,late_zi=False)['leap_profile'] is None
def test_12_no_default(): assert route_birth_boundary(is_leap_month=True,late_zi=False).get('leap_profile') is None
