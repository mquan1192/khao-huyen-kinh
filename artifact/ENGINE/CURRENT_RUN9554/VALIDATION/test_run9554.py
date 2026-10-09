import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'DLR'))
from c9_closure import *
def test_01_b1(): assert baifa_locator(1)['volume']==11
def test_02_b50(): assert baifa_locator(50)['volume']==11
def test_03_b51(): assert baifa_locator(51)['volume']==12
def test_04_b100(): assert baifa_locator(100)['volume']==12
def test_05_bad_bounds():
 for n in (0,101):
  try: baifa_locator(n); assert False
  except ValueError: pass
def test_06_cap7(): assert len(capability())==7
def test_07_yin(): assert capability()['yin八專'].startswith('EXECUTABLE')
def test_08_bieze_split(): assert 'JINGYOU_YIN_PROFILE_SPLIT' in capability()['別責']
def test_09_64partial(): assert capability()['64課'].endswith('PARTIAL')
def test_10_100partial(): assert capability()['100畢法'].endswith('PARTIAL')
def test_11_state(): assert cycle_state().startswith('CLOSED_CANDIDATE')
def test_12_next(): assert next_pointer(9554)==9555
