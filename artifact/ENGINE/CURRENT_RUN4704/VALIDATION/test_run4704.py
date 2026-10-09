import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2]; sys.path.insert(0,str(R/'CURRENT_RUN4704'/'ADAPTERS'))
from jiugong_adapter import *
def test_01_raw_len(): assert len(RAW_DADAILI)==9
def test_02_grid_1_9(): assert set(flatten())==set(range(1,10))
def test_03_rows15(): assert all(sum(r)==15 for r in LOSHU_GRID)
def test_04_cols15(): assert all(sum(LOSHU_GRID[r][c] for r in range(3))==15 for c in range(3))
def test_05_diag15(): assert LOSHU_GRID[0][0]+5+LOSHU_GRID[2][2]==15
def test_06_mirror(): assert mirror_horizontal()[0]==(2,9,4)
def test_07_mod9_1(): assert project_mod9(1)==1
def test_08_mod9_9(): assert project_mod9(9)==9
def test_09_mod9_10(): assert project_mod9(10)==1
def test_10_projection_blocked(): assert jiugong_features([1])['status'].startswith('BLOCKED')
def test_11_projection_resolves(): assert jiugong_features([10],projection_profile='RESEARCH_MOD9_V1')['palaces']==(1,)
def test_12_no_identity_claim(): assert jiugong_features([1],projection_profile='RESEARCH_MOD9_V1')['traditional_identity_claim'] is False
