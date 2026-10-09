import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7304'/'ZIWEI'))
from sihua_collation import *
def r(w,s='庚',q='陽武陰同'):return Reading(w,s,q,'T')
def test_01_one():assert collate([r('A')],'庚')['陽武陰同']==('A',)
def test_02_group():assert collate([r('A'),r('B')],'庚')['陽武陰同']==('A','B')
def test_03_conflict():assert len(collate([r('A'),r('B',q='陽武同陰')],'庚'))==2
def test_04_consensus():assert consensus([r('A'),r('B')],'庚')=='陽武陰同'
def test_05_none():assert consensus([r('A'),r('B',q='陽武同陰')],'庚') is None
def test_06_filter():assert collate([r('A','庚'),r('B','壬','梁紫左武')],'壬')=={'梁紫左武':('B',)}
def test_07_empty():assert collate([],'庚')=={}
def test_08_empty_cons():assert consensus([],'庚') is None
def test_09_witness():assert r('A').witness=='A'
def test_10_stem():assert r('A').stem=='庚'
def test_11_seq():assert r('A').sequence=='陽武陰同'
def test_12_tier():assert r('A').tier=='T'
