import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from c8_closure import *
def test_01_state(): assert valid_state('CLOSED_CANDIDATE_WITH_PRESERVED_EXTRACTION_GAPS')
def test_02_block(): assert valid_state('BLOCKED_ON_TABLE_EXTRACTION')
def test_03_bad(): assert not valid_state('DONE')
def test_04_conv0(): assert not conversion_enabled(0)
def test_05_conv1(): assert conversion_enabled(1)
def test_06_closed(): assert cycle_closed('CLOSED_CANDIDATE_WITH_PRESERVED_EXTRACTION_GAPS',0)
def test_07_notclosed(): assert not cycle_closed('CLOSED_CANDIDATE_WITH_PRESERVED_EXTRACTION_GAPS',1)
def test_08_gap1(): assert preserve_gap('TABLE_EXTRACTION_REQUIRED')
def test_09_gap2(): assert preserve_gap('PROFILE_IDENTITY_NOT_ESTABLISHED')
def test_10_gap3(): assert preserve_gap('ANNUAL_WITNESS_IDENTIFIED_NOT_TRANSCRIBED')
def test_11_nogap(): assert not preserve_gap('EXECUTABLE')
def test_12_next(): assert next_cycle(9254)==9255
