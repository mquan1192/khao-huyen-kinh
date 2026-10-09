import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6354'/'ZIWEI'))
from sihua_hardened import *

def test_01_no_default(): assert universal_default() is None
def test_02_explicit_signature():
    try: profile_row('庚')
    except TypeError: pass
    else: raise AssertionError('profile must be explicit')
def test_03_wiki_geng(): assert profile_row('庚',profile='QUANSHU_WIKISOURCE_TRANSCRIPTION_V2').value=={'化祿':'太陽','化權':'武曲','化科':'太陰','化忌':'天同'}
def test_04_conflict_tag(): assert profile_row('庚',profile='QUANSHU_WIKISOURCE_TRANSCRIPTION_V2').conflicts==(CONFLICT_ID,)
def test_05_wenguang_blocked():
    try: profile_row('庚',profile='WENGUANGTANG_FACSIMILE_PUBLISHER_CLAIM_V1')
    except RuntimeError: pass
    else: raise AssertionError('blocked profile must require override')
def test_06_wenguang_row(): assert profile_row('庚',profile='WENGUANGTANG_FACSIMILE_PUBLISHER_CLAIM_V1',allow_blocked=True).value['化科']=='天同'
def test_07_wenguang_ji(): assert profile_row('庚',profile='WENGUANGTANG_FACSIMILE_PUBLISHER_CLAIM_V1',allow_blocked=True).value['化忌']=='太陰'
def test_08_shidian_row(): assert profile_row('庚',profile='SHIDIAN_DIGITAL_SUSPECT_V1',allow_blocked=True).value['化忌']=='天相'
def test_09_no_partial_inherit():
    try: profile_row('甲',profile='WENGUANGTANG_FACSIMILE_PUBLISHER_CLAIM_V1',allow_blocked=True)
    except RuntimeError: pass
    else: raise AssertionError('partial profiles must not inherit missing rows')
def test_10_three_geng_readings(): assert len(set(compare_geng().values()))==3
def test_11_no_scan_verified(): assert not profile_row('甲',profile='QUANSHU_WIKISOURCE_TRANSCRIPTION_V2').scan_verified
def test_12_epistemic_class(): assert profile_row('甲',profile='QUANSHU_WIKISOURCE_TRANSCRIPTION_V2').epistemic_class=='TRADITIONAL_RULE'
