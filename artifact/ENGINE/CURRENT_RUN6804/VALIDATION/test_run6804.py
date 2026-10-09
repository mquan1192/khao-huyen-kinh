import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6804'/'ZIWEI'))
from cross_witness_signature import *
def s(op='A',inputs=('x',),direction='F',start='S',offs=(1,),loc='L',wit='W'): return Signature(op,inputs,direction,start,offs,loc,wit)
def test_01_norm(): assert normalized(s())[0]=='A'
def test_02_match(): assert compare(s(),s(wit='W2',loc='L2'))=='SIGNATURE_MATCH'
def test_03_intra_direction(): assert compare(s(),s(direction='R'))=='INTRA_PASSAGE_SIGNATURE_CONFLICT'
def test_04_intra_start(): assert compare(s(),s(start='T'))=='INTRA_PASSAGE_SIGNATURE_CONFLICT'
def test_05_intra_offset(): assert compare(s(),s(offs=(2,)))=='INTRA_PASSAGE_SIGNATURE_CONFLICT'
def test_06_cross_conflict(): assert compare(s(),s(direction='R',wit='W2'))=='CROSS_WITNESS_SIGNATURE_CONFLICT'
def test_07_diffop(): assert compare(s(),s(op='B',wit='W2'))=='DIFFERENT_OPERATOR'
def test_08_inputs(): assert compare(s(),s(inputs=('y',)))=='INTRA_PASSAGE_SIGNATURE_CONFLICT'
def test_09_locator_not_semantic(): assert compare(s(loc='L1'),s(loc='L2'))=='SIGNATURE_MATCH'
def test_10_witness_not_semantic(): assert normalized(s(wit='A'))==normalized(s(wit='B'))
def test_11_samepass(): assert compare(s(loc='P',wit='W'),s(direction='R',loc='P',wit='W')).startswith('INTRA')
def test_12_cross(): assert compare(s(loc='P1',wit='W1'),s(direction='R',loc='P2',wit='W2')).startswith('CROSS')
