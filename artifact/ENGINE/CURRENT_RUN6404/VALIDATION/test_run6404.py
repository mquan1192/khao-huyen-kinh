import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6404'/'ZIWEI'))
from auxiliary_hardened import *

def test_01_tianku_tianxu_zi(): assert tianku_tianxu('子').value=={'天哭':'午','天虛':'午'}
def test_02_tianku_tianxu_chou(): assert tianku_tianxu('丑').value=={'天哭':'巳','天虛':'未'}
def test_03_tianku_tianxu_status(): assert tianku_tianxu('辰').status=='EXECUTABLE_TRANSCRIPTION_CANDIDATE'
def test_04_kuiyue_pair(): assert tiankui_tianyue_pair('甲').value['unordered_pair']==('丑','未')
def test_05_kuiyue_partial(): assert tiankui_tianyue_pair('庚').status=='PARTIAL_PAIR_ONLY_PRIMARY'
def test_06_kuiyue_secondary_block():
    try: tiankui_tianyue_ordered('甲')
    except RuntimeError: pass
    else: raise AssertionError('ordered secondary profile must be explicit')
def test_07_kuiyue_ordered_secondary(): assert tiankui_tianyue_ordered('甲',allow_secondary=True).value=={'天魁':'丑','天鉞':'未'}
def test_08_huoling_start(): assert huoling_start_pair('寅').value['unordered_start_pair']==('丑','卯')
def test_09_huoling_partial(): assert huoling_start_pair('子').status=='PARTIAL_START_PAIR_PRIMARY'
def test_10_huoling_secondary_block():
    try: huoling_hour_advanced('寅','子')
    except RuntimeError: pass
    else: raise AssertionError('hour-advanced secondary profile must be explicit')
def test_11_huoling_secondary_zi(): assert huoling_hour_advanced('寅','子',allow_secondary=True).value=={'火星':'丑','鈴星':'卯'}
def test_12_huoling_secondary_chou(): assert huoling_hour_advanced('寅','丑',allow_secondary=True).value=={'火星':'寅','鈴星':'辰'}
