import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7754'/'ADAPTERS'))
from multimethod_closure import *
def test_01_status():assert close({})['status']=='C3_CLOSED_CANDIDATE'
def test_02_emit():assert close({'A':'PARTIAL'})['emittable']==('A',)
def test_03_block():assert close({'A':'SOURCE_LEADS'})['blocked']==('A',)
def test_04_sort():assert close({'B':'PARTIAL','A':'PARTIAL'})['emittable']==('A','B')
def test_05_independence():assert close({})['naive_independence_claim'] is False
def test_06_predict():assert close({})['predictive_claim'] is False
def test_07_modern():assert 'A' in close({'A':'RESOLVED_MODERN_PROFILE'})['emittable']
def test_08_research():assert 'A' in close({'A':'RESOLVED_RESEARCH_PROJECTION'})['emittable']
def test_09_profile():assert 'A' in close({'A':'RESOLVED_PROFILE_SPECIFIC'})['emittable']
def test_10_unknown():assert 'A' in close({'A':'UNKNOWN'})['blocked']
def test_11_ready():assert len(READY)==4
def test_12_mix():
 x=close({'A':'PARTIAL','B':'SOURCE_LEADS'});assert x['emittable']==('A',) and x['blocked']==('B',)
