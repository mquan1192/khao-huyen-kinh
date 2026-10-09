import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from coverage_gate import *
def test_01_span(): assert span_implies_coverage() is False
def test_02_12(): assert full_year_ready(12,1,1,1)
def test_03_13(): assert full_year_ready(13,1,1,1)
def test_04_11(): assert not full_year_ready(11,1,1,1)
def test_05_leap(): assert not full_year_ready(13,0,1,1)
def test_06_ny(): assert not full_year_ready(12,1,0,1)
def test_07_prov(): assert not full_year_ready(12,1,1,0)
def test_08_zero(): assert not can_convert(0)
def test_09_one(): assert can_convert(1)
def test_10_reason(): assert missing_reason(0)=='BLOCKED_ON_TABLE_EXTRACTION'
def test_11_reason_none(): assert missing_reason(2) is None
def test_12_next(): assert next_pointer(9054)==9055
