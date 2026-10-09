import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7854'/'SEQUENCE'))
from pattern_miner_v2 import *
def test_01_diff():assert features([1,3,6])['differences']==(2,3)
def test_02_sum():assert features([1,3])['sum']==4
def test_03_parity():assert features([1,2])['parity']==(1,0)
def test_04_res():assert features([3,4])['residue3']==(0,1)
def test_05_range():assert features([2,8])['range']==6
def test_06_empty():assert features([])['range']==0
def test_07_pair():assert pair_counts([[1,2],[1,2]])[(1,2)]==2
def test_08_dedup():assert pair_counts([[1,1,2]])[(1,2)]==1
def test_09_discover():assert discover([[1,2],[1,2]])['pair_patterns']==(((1,2),2),)
def test_10_support():assert discover([[1,2]],2)['pair_patterns']==()
def test_11_discovery():assert discover([])['discovery_only']
def test_12_notvalid():assert discover([])['validated'] is False
