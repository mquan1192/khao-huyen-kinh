import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from witness_section import *
def test_01_hist(): assert section_kind(1849)=='HISTORICAL_OR_RETROSPECTIVE'
def test_02_proj(): assert section_kind(1850)=='PROJECTED_OR_PRECOMPUTED'
def test_03_id_notready(): assert not annual_identified_is_ready('IDENTIFIED')
def test_04_partial(): assert not annual_identified_is_ready('PARTIAL')
def test_05_ready(): assert annual_identified_is_ready('FULL_YEAR_READY')
def test_06_boundary_uncertain(): assert not boundary_exactly_established()
def test_07_convert_false(): assert not can_use_for_conversion(False)
def test_08_convert_true(): assert can_use_for_conversion(True)
def test_09_custom_boundary(): assert section_kind(1849,1849)=='PROJECTED_OR_PRECOMPUTED'
def test_10_hist1544(): assert section_kind(1544)=='HISTORICAL_OR_RETROSPECTIVE'
def test_11_proj1903(): assert section_kind(1903)=='PROJECTED_OR_PRECOMPUTED'
def test_12_next(): assert next_pointer(9204)==9205
