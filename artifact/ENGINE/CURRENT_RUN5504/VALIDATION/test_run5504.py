import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5504'/'FORECAST'));from evidence_gate import *
def test_01_pass(): assert evidence_gate([2,2,2],[1,1,1])['status'].startswith('EVIDENCE')
def test_02_fail(): assert evidence_gate([1,1,1],[1,1,1])['status']=='NO_RELIABLE_BASIS'
def test_03_empty(): assert evidence_gate([],[])['status']=='NO_RELIABLE_BASIS'
def test_04_unpaired(): assert evidence_gate([1],[])['status']=='NO_RELIABLE_BASIS'
def test_05_margin(): assert evidence_gate([1.1]*3,[1]*3,min_margin=.2)['status']=='NO_RELIABLE_BASIS'
def test_06_winfrac(): assert evidence_gate([2,2,0],[1,1,1],min_win_fraction=.8)['status']=='NO_RELIABLE_BASIS'
def test_07_mean(): assert evidence_gate([2,2],[1,1])['mean_margin']==1
def test_08_wins(): assert evidence_gate([2,2],[1,1])['win_fraction']==1
def test_09_negative(): assert evidence_gate([0,0],[1,1])['status']=='NO_RELIABLE_BASIS'
def test_10_mixed(): assert evidence_gate([2,0],[1,1],min_win_fraction=.5)['status']=='NO_RELIABLE_BASIS'
def test_11_reason(): assert 'reason' in evidence_gate([],[])
def test_12_not_forced(): assert evidence_gate([1],[1])['status']=='NO_RELIABLE_BASIS'
