import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from tayson_profile import *
def test_01_span(): assert tayson_state()['span']=='1789-1801'
def test_02_noid(): assert tayson_state()['qing_identity']=='NOT_ESTABLISHED'
def test_03_false(): assert can_claim_exact_shixian() is False
def test_04_sim(): assert compare_identity(True,False)=='OUTPUT_SIMILARITY_ONLY'
def test_05_both(): assert compare_identity(True,True)=='IDENTITY_NOT_PROVEN'
def test_06_div1(): assert compare_identity(False,True)=='DIVERGENCE_PRESENT'
def test_07_div2(): assert compare_identity(False,False)=='DIVERGENCE_PRESENT'
def test_08_source(): assert tayson_state()['source'].startswith('A1237')
def test_09_rel(): assert 'DIFFERENCES' in tayson_state()['relationship']
def test_10_not_exact(): assert 'IDENTITY' in compare_identity(True,True)
def test_11_keys(): assert len(tayson_state())==4
def test_12_guard(): assert compare_identity(True,False)!='EXACT_SHIXIAN'
