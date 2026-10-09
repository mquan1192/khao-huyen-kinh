import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5204'/'SEQUENCE'));from ablation_eval import *
def test_01_inc(): assert paired_increment([1,1],[2,2])['mean_increment']==1
def test_02_same(): assert paired_increment([1],[1])['mean_increment']==0
def test_03_len():
 try:paired_increment([1],[])
 except ValueError:pass
 else:assert False
def test_04_empty(): assert paired_increment([],[])['mean_increment'] is None
def test_05_improved(): assert decision(paired_increment([1],[2]))=='IMPROVED'
def test_06_degraded(): assert decision(paired_increment([2],[1]))=='DEGRADED'
def test_07_no(): assert decision(paired_increment([1],[1]))=='NO_INCREMENT'
def test_08_inconclusive(): assert decision(paired_increment([],[]))=='INCONCLUSIVE'
def test_09_eps(): assert decision({'mean_increment':.01},.1)=='NO_INCREMENT'
def test_10_folds(): assert paired_increment([1,2],[1,2])['folds']==2
def test_11_diffs(): assert paired_increment([1,2],[2,1])['diffs']==(1,-1)
def test_12_symbolic_question(): assert decision(paired_increment([.5,.5],[.6,.6]))=='IMPROVED'
