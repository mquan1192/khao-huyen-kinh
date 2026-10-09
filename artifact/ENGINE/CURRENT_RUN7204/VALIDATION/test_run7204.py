import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7204'/'ZIWEI'))
from witness_fields import *
def e(v,t='REPOSITORY_DIRECT',f='printer'):return Evidence(f,v,'s',t,'l')
def test_01_tiers():assert TIER['REPOSITORY_DIRECT']>TIER['PRACTITIONER_LEAD']
def test_02_pref():assert preferred([e('A','PRACTITIONER_LEAD'),e('B')]).value=='B'
def test_03_empty():assert preferred([]) is None
def test_04_conflict_top():assert conflict([e('A'),e('B')])
def test_05_low_conflict_not_top():assert not conflict([e('A'),e('B','PRACTITIONER_LEAD')])
def test_06_same():assert not conflict([e('A'),e('A')])
def test_07_field():assert e('A').field=='printer'
def test_08_locator():assert e('A').locator=='l'
def test_09_source():assert e('A').source=='s'
def test_10_unverified():assert TIER['UNVERIFIED']==0
def test_11_catalog():assert TIER['CATALOG_DIRECT']==4
def test_12_academic():assert TIER['ACADEMIC_SECONDARY']==3
