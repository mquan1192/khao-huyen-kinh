import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from witness_grade import *
def test_01_status(): assert valid_status('WITNESS_ONLY')
def test_02_bad(): assert not valid_status('READY')
def test_03_similarity(): assert output_similarity_proves_identity() is False
def test_04_retrospective(): assert not contemporaneous_for_all_years('RETROSPECTIVE_PRINT')
def test_05_annual(): assert contemporaneous_for_all_years('CONTEMPORANEOUS_ANNUAL')
def test_06_transition(): assert series_start_from_transition(1812,12)==1813
def test_07_exec_false(): assert not executable('TABLE_EXTRACTION_REQUIRED')
def test_08_exec_true(): assert executable('EXECUTABLE')
def test_09_status2(): assert valid_status('TABLE_EXTRACTION_REQUIRED')
def test_10_status3(): assert valid_status('EXECUTABLE')
def test_11_transition_error():
    try: series_start_from_transition(1812,11)
    except ValueError: assert True
    else: assert False
def test_12_next(): assert next_pointer(9004)==9005
