import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7254'/'ZIWEI'))
from stemma import *
def test_01_allowed():assert len(ALLOWED)==5
def test_02_overlap():assert edge('a','b','TEXTUAL_OVERLAP','x').relation=='TEXTUAL_OVERLAP'
def test_03_no_descent():assert not implies_descent(edge('a','b','TEXTUAL_OVERLAP','x'))
def test_04_reprint():assert implies_descent(edge('a','b','EXPLICIT_REPRINT_OF','colophon','HIGH'))
def test_05_strong_evidence():
 try:edge('a','b','EXPLICIT_REPRINT_OF','')
 except ValueError:pass
 else:raise AssertionError
def test_06_bad():
 try:edge('a','b','BAD','x')
 except ValueError:pass
 else:raise AssertionError
def test_07_possible():assert edge('a','b','POSSIBLE_RELATION','lead').confidence=='LOW'
def test_08_same():assert edge('a','b','SAME_WORK_INSTANCE','id').relation.startswith('SAME')
def test_09_noassert():assert edge('a','b','NO_ASSERTION','').relation=='NO_ASSERTION'
def test_10_a():assert edge('a','b','TEXTUAL_OVERLAP','x').a=='a'
def test_11_b():assert edge('a','b','TEXTUAL_OVERLAP','x').b=='b'
def test_12_evidence():assert edge('a','b','TEXTUAL_OVERLAP','x').evidence=='x'
