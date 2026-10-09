import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from witness_promotion_gate import *
def rec(cls='PASSAGE_TRANSCRIPTION',reading='R'):
 return {'witness':'W','source':'S','locator':'L','evidence_class':cls,'operator_family':'OP','reading':reading}
def test_01_passage():assert assess(rec()).operator_eligible
def test_02_facsimile():assert assess(rec('FACSIMILE_PAGE')).operator_eligible
def test_03_biblio_block():assert not assess(rec('REPOSITORY_BIBLIOGRAPHIC')).operator_eligible
def test_04_toc_block():assert assess(rec('TABLE_OF_CONTENTS_HEADING')).status=='BLOCKED_NONTECHNICAL_EVIDENCE'
def test_05_modern_block():assert not assess(rec('MODERN_IMPLEMENTATION')).operator_eligible
def test_06_missing():assert assess({}).status=='BLOCKED_INCOMPLETE_EVIDENCE'
def test_07_unknown():assert assess(rec('ALIEN')).status=='BLOCKED_UNKNOWN_EVIDENCE_CLASS'
def test_08_none():assert merge_status([rec('TABLE_OF_CONTENTS_HEADING')])=='BLOCKED_PRIMARY_PASSAGE'
def test_09_resolved():assert merge_status([rec(),rec('FACSIMILE_PAGE')])=='RESOLVED'
def test_10_split():assert merge_status([rec(reading='A'),rec('FACSIMILE_PAGE','B')])=='PROFILE_SPLIT'
def test_11_noauto():assert canonical_promote() is False
def test_12_required():assert len(REQUIRED)==6
