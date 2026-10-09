import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6754'/'ZIWEI'))
from lead_registry import *
def test_01_allowed(): assert len(ALLOWED)==5
def test_02_locator(): assert register('A','W','LOCATOR_ONLY').state=='LOCATOR_ONLY'
def test_03_lead(): assert register('A','W','TRANSCRIPTION_LEAD').state=='TRANSCRIPTION_LEAD'
def test_04_notexec(): assert not executable(register('A','W','TRANSCRIPTION_LEAD'))
def test_05_exec(): assert executable(register('A','W','EXECUTABLE','p','sig'))
def test_06_badstate():
 try: register('A','W','BAD')
 except ValueError: pass
 else: raise AssertionError
def test_07_collated_loc():
 try: register('A','W','PASSAGE_COLLATED')
 except ValueError: pass
 else: raise AssertionError
def test_08_partial_loc(): assert register('A','W','PROFILED_PARTIAL','p').locator=='p'
def test_09_exec_sig():
 try: register('A','W','EXECUTABLE','p')
 except ValueError: pass
 else: raise AssertionError
def test_10_sig_kept(): assert register('A','W','EXECUTABLE','p','s').signature=='s'
def test_11_witness(): assert register('A','W','LOCATOR_ONLY').witness=='W'
def test_12_operator(): assert register('A','W','LOCATOR_ONLY').operator=='A'
