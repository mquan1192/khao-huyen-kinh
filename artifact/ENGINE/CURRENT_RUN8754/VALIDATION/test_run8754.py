import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from operator_profile_drift import *
def p(direction='FORWARD',project='iztro',ev='MODERN_IMPLEMENTATION'):
 return {'operator':'FENGGAO','input':'birth_hour','start':'寅','direction':direction,'offset_basis':'子=0','project':project,'evidence_class':ev}
def test_01_sig():assert signature(p())[0]=='FENGGAO'
def test_02_same():assert same_semantics(p(),p())
def test_03_diff():assert not same_semantics(p(),p('REVERSE'))
def test_04_drift():assert drift(p(),p('REVERSE'))
def test_05_notproject():assert not drift(p(project='a'),p('REVERSE',project='b'))
def test_06_forward():assert place('寅','FORWARD',1)=='卯'
def test_07_reverse():assert place('寅','REVERSE',1)=='丑'
def test_08_collisions():assert set(range(12))-set(differing_offsets())=={0,6}
def test_09_diffcount():assert len(differing_offsets())==10
def test_10_blocked():assert adjudicate([p()])=='BLOCKED'
def test_11_resolved():assert adjudicate([p(ev='PASSAGE_TRANSCRIPTION')])=='RESOLVED'
def test_12_split():assert adjudicate([p(ev='PASSAGE_TRANSCRIPTION'),p('REVERSE',ev='FACSIMILE_PAGE')])=='PROFILE_SPLIT'
