import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'QIMEN'))
from qimen_regime_router import *
def test_01_chao(): assert route('CHAOOJIE_ZHIRUN')['status'].startswith('BLOCKED')
def test_02_chai(): assert route('CHAIBU')['status'].startswith('BLOCKED')
def test_03_fixed(): assert route('FIXED_5DAY')['status']=='PROFILE_SELECTED'
def test_04_fixed_prov(): assert route('FIXED_5DAY')['provenance'].startswith('COMPUTATIONAL_BASELINE')
def test_05_times(): assert route('CHAIBU',1,2)['status']=='PROFILE_SELECTED'
def test_06_unknown(): assert route('X')['status']=='BLOCKED_UNKNOWN_PROFILE'
def test_07_notid(): assert not same_tradition_identity('CHAIBU','CHAOOJIE_ZHIRUN')
def test_08_count(): assert len(PROFILES)==3
def test_09_label(): assert PROFILES['CHAIBU']['label']=='拆局補局'
def test_10_label2(): assert PROFILES['CHAOOJIE_ZHIRUN']['label']=='超接置閏'
def test_11_chao_time(): assert route('CHAOOJIE_ZHIRUN',1,2)['status']=='PROFILE_SELECTED'
def test_12_nohist(): assert 'NOT_HISTORICAL_IDENTITY' in route('FIXED_5DAY')['provenance']
