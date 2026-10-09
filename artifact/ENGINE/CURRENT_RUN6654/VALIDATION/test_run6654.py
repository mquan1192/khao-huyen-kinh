import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6654'/'ZIWEI'))
from operator_overlap import *
def e(w='A',label='X',sig=None,loc='L'): return OperatorEvidence(w,label,loc,sig,'TIER')
def test_01_sig_match(): assert compare(e(sig='a'),e('B',sig='a')).relation=='SIGNATURE_MATCH'
def test_02_sig_identity(): assert compare(e(sig='a'),e('B',sig='a')).executable_identity
def test_03_conflict(): assert compare(e(sig='a'),e('B',sig='b')).relation=='SIGNATURE_CONFLICT'
def test_04_conflict_false(): assert not compare(e(sig='a'),e('B',sig='b')).executable_identity
def test_05_label_only(): assert compare(e(label='安身命'),e('B',label='安身命')).relation=='TITLE_OR_LABEL_OVERLAP_ONLY'
def test_06_label_false(): assert not compare(e(label='安身命'),e('B',label='安身命')).executable_identity
def test_07_no_overlap(): assert compare(e(label='A'),e('B',label='B')).relation=='NO_ASSERTED_OVERLAP'
def test_08_reason(): assert 'identity' in compare(e(label='A'),e('B',label='B')).reason
def test_09_loc_not_enough(): assert not compare(e(label='X',loc='SAME'),e('B',label='X',loc='SAME')).executable_identity
def test_10_signature_over_label(): assert compare(e(label='X',sig='1'),e('B',label='Y',sig='1')).executable_identity
def test_11_dataclass(): assert e().evidence_tier=='TIER'
def test_12_conflict_reason(): assert 'signatures' in compare(e(sig='1'),e('B',sig='2')).reason
