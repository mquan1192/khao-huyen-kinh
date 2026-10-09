import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'DLR'))
from c9_capability import *
def test_01_open(): assert classify('SHEHAI_DEPTH')=='OPEN_C9'
def test_02_mat(): assert classify('FOUR_LESSONS')=='MATERIALIZED'
def test_03_unknown(): assert classify('X')=='UNKNOWN'
def test_04_jingyou(): assert source_tier('JINGYOU')=='EARLY_TRANSMITTED_PRIMARY_TEXT'
def test_05_daq(): assert source_tier('LIUREN_DAQUAN')=='LATER_TRANSMITTED_COMPILATION'
def test_06_cui(): assert source_tier('LIUREN_CUIYAN')=='LATER_TRANSMITTED_WITNESS'
def test_07_unv(): assert source_tier('x')=='UNVERIFIED'
def test_08_noheur1(): assert not may_fill_with_heuristic('SHEHAI_DEPTH')
def test_09_noheur2(): assert not may_fill_with_heuristic('BAIFA')
def test_10_open_count(): assert len(OPEN)==7
def test_11_mat_count(): assert len(MATERIALIZED)>=7
def test_12_next(): assert next_pointer(9304)==9305
