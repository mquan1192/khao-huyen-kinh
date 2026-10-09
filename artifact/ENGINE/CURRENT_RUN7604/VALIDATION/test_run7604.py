import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7604'/'ADAPTERS'))
from jiugong_lineage import *
def test_01_rawlen():assert len(RAW_SEQUENCE)==9
def test_02_flat():assert flatten()==(4,9,2,3,5,7,8,1,6)
def test_03_proj():assert project_mod9([1,9,10])==(1,9,1)
def test_04_raw():assert envelope([1])['status']=='RAW_ONLY'
def test_05_rawid():assert envelope([1])['historical_identity_claim'] is False
def test_06_research():assert envelope([10],'RESEARCH_MOD9_V1')['projection']==(1,)
def test_07_researchstatus():assert envelope([10],'RESEARCH_MOD9_V1')['status'].startswith('RESOLVED')
def test_08_bad():assert envelope([1],'BAD')['status']=='BLOCKED_UNKNOWN_PROJECTION'
def test_09_nopredict():assert envelope([1],'RESEARCH_MOD9_V1')['predictive_claim'] is False
def test_10_center():assert GRID[1][1]==5
def test_11_sumrow():assert sum(GRID[0])==15
def test_12_sums():assert all(sum(r)==15 for r in GRID)
