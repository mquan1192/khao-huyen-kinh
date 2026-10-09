import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'QIZHENG'))
from qizheng_contract import *
def test_01_req(): assert len(REQUIRED)==10
def test_02_empty(): assert gate({})['status'].startswith('BLOCKED')
def test_03_full(): assert gate({k:1 for k in REQUIRED})['status']=='INPUT_PROFILE_COMPLETE'
def test_04_no_pred(): assert not gate({k:1 for k in REQUIRED})['predictive_claim']
def test_05_epoch(): assert 'epoch' in gate({})['missing']
def test_06_loc(): assert 'location' in gate({})['missing']
def test_07_zodiac(): assert 'zodiac_frame' in gate({})['missing']
def test_08_mansion(): assert 'mansion_frame' in gate({})['missing']
def test_09_id(): assert frame_identity('A','A')
def test_10_notid(): assert not frame_identity('A','B')
def test_11_partial(): assert gate({'epoch':1})['status'].startswith('BLOCKED')
def test_12_missing(): assert gate({k:1 for k in REQUIRED})['missing']==[]
