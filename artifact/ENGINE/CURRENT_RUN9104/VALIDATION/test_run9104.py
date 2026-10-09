import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from contrast_gate import *
def test_01_identity(): assert not identity_from_similarity()
def test_02_ambig(): assert not normalize_ambiguous_cell('AMBIGUOUS_RENDER')
def test_03_clear(): assert normalize_ambiguous_cell('CLEAR_PRIMARY_TABLE')
def test_04_agg(): assert aggregate_consistent(5,3)
def test_05_badagg(): assert not aggregate_consistent(3,5)
def test_06_nguyen_total(): assert reported_tayson_nguyen()[0]==5
def test_07_nguyen_leap(): assert reported_tayson_nguyen()[1]==3
def test_08_qing_total(): assert reported_tayson_qing()[0]==3
def test_09_qing_kind(): assert reported_tayson_qing()[1]=='NEW_MOON_DAY'
def test_10_1794(): assert year1794_new_year_difference()
def test_11_zeroagg(): assert aggregate_consistent(0,0)
def test_12_next(): assert next_pointer(9104)==9105
