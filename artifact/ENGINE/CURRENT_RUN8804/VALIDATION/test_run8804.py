import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from source_layer_gate import *
def test_01_zero():assert received_tiancai(5,'子')==5
def test_02_forward():assert received_tiancai(5,'卯')==8
def test_03_wrap():assert received_tianshou(10,'辰')==2
def test_04_equiv0():assert equivalent_all_year_branches(0)
def test_05_equiv7():assert equivalent_all_year_branches(7)
def test_06_bad():
 try: place(1,'A');assert False
 except ValueError: assert True
def test_07_toc_no_promote():assert not historical_promotion('TABLE_OF_CONTENTS_HEADING',True)
def test_08_modern_no_promote():assert not historical_promotion('MODERN_IMPLEMENTATION',True)
def test_09_passage_without_prov():assert not historical_promotion('PASSAGE_TRANSCRIPTION_WITH_PROVENANCE',False)
def test_10_facsimile_promote():assert historical_promotion('FACSIMILE_PAGE',True)
def test_11_blocked_identity():assert classify_identity(False,True)=='BLOCKED'
def test_12_comparable():assert classify_identity(True,True)=='COMPARABLE'
