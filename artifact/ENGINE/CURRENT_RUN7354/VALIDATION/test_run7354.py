import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7354'/'ZIWEI'))
from operator_collation import *
def o(label='A',inputs=('h',),start='午',direction='F',offs=(0,),w='W',loc='L'):return Op(label,inputs,start,direction,offs,w,loc)
def test_01_sig():assert signature(o())[0]=='A'
def test_02_match():assert compare(o(),o(w='X',loc='Y'))=='MATCH'
def test_03_dir():assert compare(o(),o(direction='R'))=='CONFLICT'
def test_04_start():assert compare(o(),o(start='寅'))=='CONFLICT'
def test_05_input():assert compare(o(),o(inputs=('m',)))=='CONFLICT'
def test_06_off():assert compare(o(),o(offs=(1,)))=='CONFLICT'
def test_07_label():assert compare(o(),o(label='B'))=='DIFFERENT_LABEL'
def test_08_matrix():assert 'A' in matrix([o()])
def test_09_two():assert len(matrix([o(),o(direction='R')])['A'])==2
def test_10_witness_not_sig():assert signature(o(w='A'))==signature(o(w='B'))
def test_11_locator_not_sig():assert signature(o(loc='A'))==signature(o(loc='B'))
def test_12_fields():assert o().direction=='F'
