import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7404'/'ZIWEI'))
from transmission_errors import *
def test_01_cats():assert len(CATS)==8
def test_02_same():assert classify('ab','ab') is None
def test_03_swap():assert classify('ab','ba')=='ORDER_SWAP'
def test_04_omit():assert classify('ab','abc')=='OMISSION'
def test_05_drift():assert classify('ab','cd',{'table_neighbor_shift':True})=='TABLE_COLUMN_DRIFT'
def test_06_editor():assert classify('ab','cd',{'editor_note':True})=='EDITORIAL_CORRECTION'
def test_07_unknown():assert classify('ab','cd')=='UNKNOWN'
def test_08_noauto():assert auto_correct('a','b') is False
def test_09_graphic_cat():assert 'GRAPHIC_SIMILARITY' in CATS
def test_10_interp():assert 'INTERPOLATION' in CATS
def test_11_copyist():assert 'COPYIST_NORMALIZATION' in CATS
def test_12_unknowncat():assert CATS[-1]=='UNKNOWN'
