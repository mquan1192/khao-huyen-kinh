import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from dynamic_boundary_gate import *
def test_01_eval_not_rule():assert not rule_eligible('EVALUATION_MENTION')
def test_02_modern_doc_rule():assert rule_eligible('MODERN_DOCUMENTATION')
def test_03_toc_not_history():assert not historical_rule_eligible('TABLE_OF_CONTENTS_HEADING',True)
def test_04_primary_history():assert historical_rule_eligible('PRIMARY_FACSIMILE_RULE',True)
def test_05_parent_heading_block():assert child_layer_from_parent_heading(True)=='BLOCKED'
def test_06_boundary_same():assert same_boundary_profile(boundary_profile('MIDMONTH_TO_NEXT','NEXT_DAY'),boundary_profile('MIDMONTH_TO_NEXT','NEXT_DAY'))
def test_07_boundary_split():assert not same_boundary_profile(boundary_profile('AS_ORIGINAL_MONTH','NEXT_DAY'),boundary_profile('MIDMONTH_TO_NEXT','NEXT_DAY'))
def test_08_liuri_day1():assert liuri(4,1)==4
def test_09_liuri_wrap():assert liuri(10,5)==2
def test_10_liushi_zi():assert liushi(7,0)==7
def test_11_liushi_wrap():assert liushi(7,8)==3
def test_12_bad_day():
 try:liuri(1,0);assert False
 except ValueError:assert True
