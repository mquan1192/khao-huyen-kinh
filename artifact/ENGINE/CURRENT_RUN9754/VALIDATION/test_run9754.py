import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'TAIYI'))
from taiyi_temporal import *
def test_01_king(): assert primary_scale('KING')=='YEAR'
def test_02_off(): assert primary_scale('OFFICIAL')=='MONTH'
def test_03_admin(): assert primary_scale('ADMIN')=='DAY'
def test_04_ord(): assert primary_scale('ORDINARY') is None
def test_05_bad(): assert allowed_scales('X') is None
def test_06_time(): assert all('TIME' in allowed_scales(r) for r in KNOWN_ROLES)
def test_07_default(): assert route('KING')['scale']=='YEAR'
def test_08_ordtime(): assert route('ORDINARY')['scale']=='TIME'
def test_09_kingtime(): assert route('KING','TIME')['status']=='PROFILE_SELECTED'
def test_10_badscale(): assert route('OFFICIAL','YEAR')['status'].startswith('BLOCKED')
def test_11_notinter(): assert not interchangeable('YEAR','MONTH')
def test_12_unknown(): assert route('X')['status']=='BLOCKED_UNKNOWN_ROLE'
